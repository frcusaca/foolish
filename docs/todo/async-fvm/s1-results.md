# S0 and S1 results (2026-12-24)

Experiment on branch `claude/foop-37-stepper-1346c51b` (not to be merged without the owner's decision). Builds
only stages S0 (counters) and S1 (explicit resumable path) of `design-iteration-1.md` §D5 / §D3 A. No
asynchrony, no parallelism, no garbage collection.

## What was built

- `foolish-ubca2/src/fvm_storage/stepper.rs`: the resumable path (`StepPath`), `StepStats`, `HotCounters`, the
  shadow check. `FirPointer::step` now uses the path; `FirPointer::step_reference` is the original root
  descent, kept verbatim in behaviour (`step_inner`). `FOOLISH_STEPPER=reference` makes `step` call the
  reference, for before/after measurement.
- The new path has no depth cap beyond a runaway guard of 1_000_000 levels (`MAX_PATH_DEPTH`). The old cap
  (`MAX_DEPTH = 100`) now applies only to `step_reference` (and, unchanged, to the climb in
  `search_name_finds_this_creation`).
- Step budget: default **unchanged at 10_000**. `foolish-cli run|step --max-steps N` and the environment
  variable `FOOLISH_MAX_STEPS`. The cut-off banner prints the budget (`within the limit of N-1 steps`), so a
  non-default budget changes the printed banner of a program that exhausts it; no checked case moved.
- Counters (S0): `FOOLISH_STATS=1` prints one `STATS` line on stderr per stepping loop: steps, slots,
  max_path_depth, descent_visits (reference walk + shadow walk), path_pushes, rebuilds, shadow_compared,
  shadow_skipped, and the hot-spot counters pattern_matches, regex_compiles, regex_ms, climb_branes,
  copied_nodes. `FOOLISH_STATS=acts` adds `ACTS <kind> acts= ms=`, the time spent in `fir_op_step` per node kind.
- How the path stays correct: see the module doc of `stepper.rs`. Three repairs: unwind a finished top; a
  halt-cause log (`FVMStorage::set_unsteppable_cause` is the single writer) triggers a top-down re-walk of the
  stored path; an arena write epoch (`touch()` in every slot-writing primitive) forces a rebuild by an
  iterative descent when someone else mutated the arena or the root differs.

## Shadow check coverage

Before every step the reference descent is recomputed read-only and the path's selection (node, action,
scope, depth) is asserted equal. On in debug builds (so in every unit test and every einmo case), or with
`FOOLISH_SHADOW=1` in release. Skipped when the reference would do nothing (depth over its cap), which is the
behaviour S1 exists to change.

Command: `FOOLISH_SHADOW_LOG=<file> cargo test --workspace --no-fail-fast`, per-thread tallies summed
(313+ test threads).

| Tree | Steps compared | Steps skipped (reference depth cap) | Divergences |
|---|---|---|---|
| merged with `c0ab4e5b` (current FOOP-37 head) | **1,115,125** | 97,810 | **0** |

Test results on the merged tree: 261 passed, 1 failed, and the failure is `einmo_gate_verified` only (cases
awaiting the human, identical message to the baseline run before the change). No checked case moved.
`cargo fmt --all --check` clean; `cargo clippy --no-deps -p foolish-ubca2 -p foolish-cli --all-targets -- -D warnings` clean.

New tests (written first): `fvm_storage/stepper_tests.rs`: step-count parity on 8 programs, per-step root NYES
and slot parity, depth beyond the cap, stale-path rebuild after an outside mutation, stepping a non-root node,
budget configuration and default, counters.

## Measurements

Release build (LTO), shadow check off, one run each, 48-core machine, wall clock from `/usr/bin/time -v`.
Programs: `docs/todo/async-fvm/probes/{down,sum,fib}.tpl` with the number substituted;
`future_exercise_inputs/project_euler/1.foop37.foo` with `{n = 99}` / `{n = 999}`; `e2_small.foo` with bound
4000000; `probes/e6_n.foo` with `n = 100`. Command line:

    FOOLISH_STATS=1 FOOLISH_SHADOW=0 foolish-cli run --max-steps 100000000 PROGRAM            (after)
    FOOLISH_STATS=1 FOOLISH_STEPPER=reference FOOLISH_MAX_DEPTH=100000000 ... ulimit -s unlimited   (before, lifted)

"Before, as shipped" is the reference with its cap of 100 and the default budget: every program below except
count-down 16 stops at `Iteration exceeded 9999` (or finishes only for the smallest), as the study found.

| Program | Result | Steps | Slots | Path depth | Before (reference, lifted): wall / RSS | After (path): wall / RSS |
|---|---|---|---|---|---|
| count-down 16 | 0 | 1,772 | 1,581 | 96 | 0.01 s / 3.2 MB | 0.01 s / 3.1 MB |
| count-down 64 | 0 | 6,188 | 5,805 | 336 | 0.15 s / 4.7 MB | 0.06 s / 4.7 MB |
| count-down 256 | 0 | 23,852 | 22,701 | 1,296 | 2.20 s / 12.4 MB | 0.67 s / 12.4 MB |
| count-down 1024 | 0 | 94,508 | 90,285 | 5,136 | 36.5 s / 38.5 MB | 9.9 s / 38.5 MB |
| sum to 128 | 8256 | 12,851 | 11,951 | 784 | 0.60 s / 7.7 MB | 0.19 s / 7.8 MB |
| fibonacci 12 | 144 | 44,418 | 41,946 | 82 | 0.38 s / 20 MB | 0.19 s / 20 MB |
| fibonacci 16 | 987 | 303,578 | 287,466 | 106 | 2.37 s / 117 MB | 1.44 s / 117 MB |
| fibonacci 20 | 6765 | 2,079,888 | 1,970,286 | 130 | 19.3 s / 779 MB | 10.9 s / 780 MB |
| Euler 1 below 100 | 2318 | 46,337 | 42,563 | 616 | 2.22 s / 20 MB | 1.28 s / 20 MB |
| Euler 1 below 1000 | **233168** | 459,497 | 424,103 | 6,016 | 4 min 40 s / 163 MB | 1 min 59 s / 167 MB |
| Euler 2 (4000000) | **4613732** | 9,063 | 5,358 | 173 | 5.14 s / 4.7 MB | 6.59 s / 4.7 MB |
| sum-square difference 100 | **25164150** | 21,718 | 16,952 | 516 | 1.54 s / 9.3 MB | 1.17 s / 9.3 MB |

Steps, slots and path depth are identical before and after for every row (step parity, as designed). Step
counts equal the study's earlier measurements exactly (count-down 16: 1,772; 256: 23,852; visits 79,359 and
15,368,079 reproduced). Root-descent visits (before): 15.4 M at count-down 256, 242 M at 1024, 182 M at
fibonacci 20, 1.38 G at Euler 1 below 1000; after: none.

Default stack (8 MB) was enough for every row above, including count-down 1024 and Euler 1 below 1000, so
the acceptance programs now finish "on the default stack with a budget given on the command line".
Before, as shipped (cap 100, budget 10,000): all rows except count-down 16 end at the step-cap alarm.

## Which still fail, and where

By the acceptance rule (complete, correct) nothing fails now: Euler 2 = 4613732, sum-square difference
= 25164150, Euler 1 below 100 = 2318 (and below 1000 = 233168) all complete under `--max-steps`. They are
**slow**, and S1 removed only one of the costs. The next hot spots, measured by the S0 counters and by
`FOOLISH_STATS=acts`:

1. **Per-candidate regex compilation inside name scans** (`matches_pattern`, `search_engine.rs`). Every
   candidate whose name is not identical to the pattern compiles a `Regex` (about 8 µs). Count-down 1024:
   1,066,078 compiles, 8.6 s of the 9.9 s run (87%). Fibonacci 20: 8.4 s of 10.9 s. Euler 1 below 100:
   1.19 s of 1.28 s; sum-square 100: 1.05 s of 1.17 s. Euler 1 below 1000: 13,409,874 compiles, 111.9 s of the 119 s run (94%). This is the dominant cost in every row except Euler 2.
2. **The ancestral-name climb** (`ab_search_by_pattern`) is what multiplies those scans: 1,056,803 climb
   iterations for count-down 1024, about 10 per step and growing with depth (every comparison `{n, 0, 'eq}`
   climbs to the system brane to find `'True`/`'False`; every late-bound `n` climbs the whole call stack,
   finding 4.6 s of 9.9 s in `Comparison` acts and 4.7 s in `Search` acts, per `ACTS`). It is why count-down is
   still superlinear (256 -> 1024 is 4x the steps and 14x the time) after the descent is gone.
3. **`settle_a_read_of_itself` in search to reference** (`search_dispatch.rs`, called from
   `found_by_reference`) — Euler 2. Only 150 ms of its 6.6 s is regex. Timing the phases of a search step
   put 3.2 s of 4.9 s of search/index time inside `found_by_reference` (1.2 ms per hit): its ring check walks
   the found statement's result chain and calls `is_at_or_beneath` (an O(depth) parent climb) per link.
   Euler 2 is the program with many `@` reads at depth 173; this is why it is not faster than before.
   Diagnosis by timing of phases, not by a sampling profiler (ptrace is blocked here and no `perf`).
4. **Copying** (`revive_at`): 2,988,134 nodes copied for fibonacci 20 (about 1.4 per step); not dominant
   anywhere measured, but it is what Fibonacci's memory (780 MB, 385 bytes a slot, never freed) is made of.
5. **Memory** is unchanged: nothing is freed (garbage collection was out of scope).

## Native-stack recursion, measured

The path itself uses no native recursion. Others remain; measured on count-down (release build, `ulimit -s`):

| Recursion | Evidence |
|---|---|
| `FirPointer::value` (one frame per result link) | First to overflow. Count-down 1024 crashed with SIGSEGV in `value` at a 128 KB stack and completed at 256 KB, so at about 1024 levels it needs between 128 and 256 KB; at 8 MB that extrapolates to roughly 32,000 to 64,000 levels, not measured directly (the run would take about 40 minutes at the present quadratic regex cost). |
| `revive_at` / `revive_as_written`, renderer (`render_expr`, `DetailedRenderer`) | Not reached before `value`: nothing else overflowed first in any run, so their limit is at least that of `value`. Not separately isolated; no case here lets me say more. |
| With `ulimit -s unlimited` | No overflow in any run; memory (RSS) is the only bound. |

With the default 8 MB stack every acceptance program completed, deepest path 6,016 levels (Euler 1 below 1000).

## What blocks the acceptance programs next

Time, not correctness: S2 of the plan (cache compiled patterns with a fast path for plain names; statement
index by position; per-scan allocation) would remove hot spot 1; hot spot 2 needs either a name index per
brane or the shadowing rule (design questions Q2); hot spot 3 is a bounded fix in `settle_a_read_of_itself`
(do the ring check without a parent climb per link). Memory needs the collector, which is out of scope here.

Not done, by instruction: asynchronous or parallel scheduling, garbage collection. Not done by choice: the
S0 and S1 changes were committed together (the counters sit in the same module as the path) rather than as
two separately measured commits.

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: results of stages S0 and S1 of the async-FVM study, measured.
