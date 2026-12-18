# Brief: a stepper that resumes where it left off (draft for a new FOOP)

## Measured need (2026-12-18, work branch 56faa542)

Every loop in Foolish is a recursion. These run correctly at small bounds and stop at the limits:

| Program (scratch `euler/`) | Small bound | Result | Real bound |
|---|---|---|---|
| e2_small.foo (even Fibonacci sum) | <= 100 | 44 | <= 1000 gives 798; <= 100000 hits the iteration alarm |
| e3_small.foo (largest prime factor) | 35 | 7 | 13195 hits the alarm |
| e5_small.foo (lcm of 1..n) | n = 6 | 60 | untested above |
| e6_small.foo (sum-square difference) | n = 10 | 2640 | untested above |
| 1.foop37.foo (Euler 1) | < 10 | 23 | < 16 hits the alarm |

## Cause

`FirPointer::step` calls `step_inner(root, …, depth 0)`, which walks the front-task chain from the ROOT
down to the deepest pre-constanic node on EVERY step, performs one action there, and returns
(`foolish-ubca2/src/fvm_storage.rs`, `step_inner`, `MAX_DEPTH = 100`). Past depth 100 it returns having
done nothing, so `stepping::step_to_constanic` spins to `MAX_STEPS = 10_000`. A recursion nests each
call inside the last, so depth grows with the iteration count; cost per step is O(depth), total
O(depth²), and the descent is on the native stack.

## Proposed change

Keep an explicit path (a `Vec<(FirPointer, ArenaScope)>`) owned by the stepping driver, so a step
resumes at the deepest node instead of re-descending:

- top has a front task that is pre-constanic -> push it with the child scope (same scope rules as today);
- top's front task is constanic -> pop the task (today's "pop" step);
- top has no front task -> `fir_op_step(top)`;
- when the top becomes constanic, pop the path, and perform the parent's "pop task" in the SAME step so
  step counts and ordering stay identical to today's;
- `halt_if_unsteppable` is checked on every level of the descent today; the path must re-check the
  levels whose state the last action could have changed (the node and its home brane at least).

Equivalence guard: in tests/debug builds, when depth <= 100, also compute the old root descent and assert
it selects the same node and action. The whole suite (516 tests, 230+ einmo cases) then checks
equivalence for free. Outputs of existing einmo cases must not move.

Then: remove the depth cap from stepping (keep a generous safety bound), make the step budget
configurable (`foolish-cli run --max-steps N`, a larger default), and deal with the OTHER native
recursions that deep nesting hits — `revive_at`, `value()`, the sequencer's rendering — either
iteratively or by running evaluation on a thread with a large stack. Measure each before changing it.

## Acceptance

Euler 1 below 1000 = 233168, Euler 2 = 4613732, Euler 3 small 13195 -> 29, Euler 5 for n = 20 =
232792560, Euler 6 for n = 100 = 25164150, each within the CLI's default limits and in seconds, with
time and memory recorded. No existing checked case moves.

## Ergonomics noticed while writing the programs (for the lookup/system-brane task, not this one)

- State update needs temporaries: `{na = b; nb = a + b; a = na; b = nb} go`.
- Every loop needs a separate lookup table brane plus a function brane.
- There is no modulo operator: `m - m / f * f`.

## Owner's direction (2026-12-18)

"Asynchronous parallel FIR tree evaluation with garbage collection discarding memories we don't need."

Staging proposed, each stage measured before the next:

1. **A ready-queue stepper.** Replace the root descent with a queue of FIRs that are ready to act; a
   FIR whose children are still stepping is parked and re-queued when a child settles. Sequential and
   deterministic at first (one worker, fixed order), so every existing output stays byte-identical.
   This is the "resumes where it left off" change above, stated as a scheduler; it is also the
   precondition for the next two stages.
2. **Garbage collection of concluded work.** Once a call's result is conclusive, the flat brane the
   concatenation built beneath it is needed only for its value (the sequencer prints the value; a
   `FoolRef`, a search to reference or a contexted `&` search may still point into it). Collect what
   nothing points to. Recursion then keeps memory proportional to what is still pending, not to
   everything ever computed. Needs: a reachability rule, arena slot reuse (generations exist), and a
   switch to keep everything for debugging.
3. **Asynchronous / parallel workers.** Sibling statements whose searches do not depend on each other
   can step concurrently. Needs: the arena partitioned or locked, a rule for what a search may read
   while a sibling is still stepping (today a search over a pre-constanic statement waits), and proof
   that outputs do not depend on scheduling order.

Open design questions to bring back: what exactly may be collected while `&`-context positions and
`@` references can still name a statement; whether determinism under parallel stepping is a language
guarantee; whether the step budget becomes per-task.

## Last Updated

**Date**: 2026-12-18
**Updated By**: Claude Code / claude-fable-5-2
**Changes**: Copied into the repository from session scratch space so it survives; a study document, not a specification. Nothing in it is in force.
