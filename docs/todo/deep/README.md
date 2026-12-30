# Deep programs: the new stepper past depth 100, against the uncapped reference and a Python oracle

Branch `claude/foop-37-deep-1346c51b`, from the integrated performance branch `claude/foop-37-perf2-1346c51b`
(head `fd9a2386`). Nothing in Rust, `README.md`, `AGENTS.md`, `verified/` or `.claude/` was touched; nothing was
fixed or pushed. This closes the gap named in `docs/todo/async-fvm/integration-report.md`: the debug shadow check
skips every step beyond the old cap (`MAX_DEPTH = 100`), so behaviour past 100 levels was checked only by 76 flat
sums and the Euler answers. Here every program recurses, nests about 5 to 10 path levels per call, and is run
three ways.

* **A** the new stepper, release build, at the DEFAULT 8 MB stack (`ulimit -s 8192`, what a user runs).
* **B** the old root descent with its cap lifted: `FOOLISH_STEPPER=reference FOOLISH_MAX_DEPTH=1000000`, stack
  unlimited. Checked in the code: `stepper::reference_depth_cap()` reads `FOOLISH_MAX_DEPTH`, and `step_inner`
  (`fvm_storage.rs`, `depth > stepper::reference_depth_cap()`) uses it, so the reference path really descends past
  100. Control: `FOOLISH_STEPPER=reference` with the default cap alarms on `down-v0-n20` (depth 116), B does not.
  Every B run reports `descent_visits` > 0 (it really descended) and A reports 0.
* **C** a Python model per program (`gen.py`) that computes the expected value.

A and B must agree on the whole printed text, the step count and the slot count (`FOOLISH_STATS=1`); A must equal C.

## Findings, first

**No equivalence bug.** A and B agree byte for byte, in steps and in slots, on every program where B finished
(6 574 of 6 574, path depths up to 20 076, up to 7.3 million steps, 116 million steps in all), and A equals
the oracle on every one of the 6 574 programs. Not one WRONG, NK, ALARM, hang or equivalence difference. The
off-by-one region was covered exhaustively: every shape at every iteration count 1..26 (the path depth crosses 100
at 9 to 18 iterations, see the table below) and at every count 95..110.

**Two native-stack overflows, found, both reachable from a CLI user, neither crossed by any depth up to 2 000
iterations.** Both are recursion on the native stack with no depth guard, which the uncapped stepper no longer hides.
Stepping itself (`step_inner`, `revive_at`, the path) never overflowed in any run: the stack is used by the two
passes below. Pins in `defects/`.

| # | Pin | Pass (function) | What triggers it | First overflow at 8 MB (release) |
|---|---|---|---|---|
| d1 | `d1_deep_nested_brane_value_overflows_the_renderer.foo` | the renderer: `Renderer::render_brane` -> `render_statement` -> `render_expr` -> `render_process_or_result` -> `process_form` (`sequencer.rs`) | a result VALUE that is a brane nested deep (a recursion that builds `{x = {x = ...}}`), after stepping has finished | **4 325 levels** (4 324 prints). 1.9 KB per level. |
| d2 | `d2_value_chain_recursion_overflows_the_native_stack.foo` | `FirPointer::value` (`fvm_storage.rs:794-795`, recursion on `settled_constanic_result`) called from `step_inner` acts (`check_recoordinated_null_const_conflict`); `FirCursor::as_i64` (`:1998`) called from `combine` | a state-carrying loop: the chain of settled results grows with the iteration count | `down`: no overflow at 50 000 iterations (measured, 250 000 path levels); about 52 000 by extrapolation (6 500 at 1 MB). `gcdsub`/`collatz` (`as_i64`): about 25 000 (extrapolated) |
| d3 | `d3_global_names_are_found_by_climbing_the_whole_call_chain.foo` | search climb (`climb_branes`), not a crash | any recursion that reads a global (`down`, `rows`): time is O(n squared) | not a stack matter: 4 000 iterations 3.8 s, 10 000 about 100 s |
| d4 | `d4_unbounded_recursion_at_a_raised_budget_does_not_finish.foo` | the same cost | no base case, `--max-steps 3000000` | no finish in 600 s (default budget: ALARM in 0.07 s) |

Recommendation for the owner (not done): d1 and d2 are the same class as P1/P2 of oracle round 2: a recursion that
needs a guard or an iterative rewrite. d2 is the more important of the two for users because it is hit by loops, not
by exotic values, but at 50 000 iterations the run takes about 45 minutes (d3), so d3 is what a user meets first.
Where the stack runs out, the process aborts (exit 134, nothing on stdout); the step-budget ALARM never gets the
chance to speak.

**Mid-run equivalence (`midrun.py`).** The budget ALARM prints the unfinished brane, so stopping A and B at the same
`--max-steps` while the nesting is deep compares the PARTIAL state, which a final-value check cannot. 1 962 runs
(all shapes, 17 to 500 iterations, budgets from 1 000 to 150 000 steps): 1 012 of them ended in the ALARM, 1 542 with path depth over 100; **0 differences** in printed text, steps or slots.

## What was run

Generator `gen.py SEED OUTDIR [shapes] [--its n,n,...]` (fixed seeds; the model computes the expected value;
`its` is the iteration count the model counts; one call nests 5 to 10 path levels, the old cap is crossed at 9 to 18
iterations, see the end of this file). Runner `run.py DIR [--workers N] [--timeout S] [--btimeout S] [--noref]`
(A at 8 MB, then A again with an unlimited stack only if A died, B uncapped), classifier `summ.py DIR [CLASS]`,
tables `summall.py DIR...`, mid-run check `midrun.py SEED ITS BUDGETS`.

| Shape (variants) | What it is |
|---|---|
| `down` (6) | count down: table by reference; positional `@p = #-1`; quoted table inside the function; a wrapper function calling it; a same-named function inside `outer`; an alias inside `outer` |
| `sum` (4) | 1..n: `n + call`; accumulate in the argument (ordered updates); the natural (trap) order `n = n - 1; acc = acc + n`; positional `@a = #-2; @k = #-2` |
| `fibtree` (3) | fibonacci n <= 16, two calls per body; named, positional, quoted table inside the function |
| `fibloop` (4) | fibonacci mod M as a loop of k iterations: temporary (idiom 1), snapshot `old` (idiom 2), positional three parameters, one temporary per name |
| `gcdsub` (2), `gcdeuclid` (2) | subtractive gcd with two mutually calling functions and two tables (n up to 2 000 subtractions); Euclid with `'mod` on consecutive Fibonacci numbers, temporary and snapshot idioms |
| `collatz` (1) | Collatz steps for a start with about the requested number of steps (up to 442), `'mod`, two functions, two tables |
| `digits` (1), `binrev` (2), `modpow` (2), `factmod` (2), `josephus` (1) | digit sum in base 2..16; reversed bits (binary or decimal numeral); b^e mod m by repetition and by square-and-multiply (the recursive call sits in an argument); factorial mod M named and positional; Josephus with `'mod`, `j = (j + K) mod i` |
| `hanoi` (2), `twocall` (3) | 2^n - 1 by one call (n <= 62) and by two calls (n <= 11); a sibling helper plus the recursive call (sum of squares); `c(n) = c(n-1) + c(n-2) + 1`; `f(n) = f(n-1) + f(n-1)` |
| `evenodd` (2), `cyc3` (2) | mutual recursion, two functions and a ring of three, named and positional |
| `ack` (3) | Ackermann m = 1, 2, 3: the recursive call is an ARGUMENT of the outer call |
| `tabsum` (2) | recursion that reads a long data table by key at each level (`@data~key=(n)&#1`), directly and through a sibling function |
| `nested2` (2) | recursion through a quoted lookup table inside a function inside a function (`outer`/`inner`), `<<...>>` rows |
| `nest` (3) | recursion that BUILDS a brane nested n deep; a copy of it; a walk down it passing it as an argument (renderer, copy and search code) |
| `marks` (10) | `down` and `sum` called through `alias = <f>`, a UFM around the call, `({..} <f>)$`, `alias = f`, a name redefined after the call |

Shape limits come from the model (fibtree 16, hanoi 62 or 11, digits 19 in base 2..16 ... ); where a count is not
possible the program is not written. Idioms are those of `README.md` "Calls and Marks": `'cond` and `'mod` pasted
as ordinary statements, names defined before the functions (`M`, `N`, `K`).

Two programs I wrote wrongly and fixed (not defects): a function that CALLS itself from an unquoted `r` inside an
`outer` brane runs at the definition, and `down` only inside `outer` with the rows outside it cannot find `down`
from the row (the name resolves where the row is used): both run to the budget by design (`down-v4`, first draft).

## Counts per class

Seeds and sets: `L11 L12 L13` (16 shapes, iteration counts 1..300 as in the ladder, 4 702 programs, B finished
on all), `X41 X42` (ack, cyc3, tabsum, 566), `N51` (nest, 150), `M61 M62` (marks, 1 000), `D21` (16 shapes at 400,
600, 800, 1 000, 1 500, 2 000 iterations, 156; B given up to 4 000 s). Per program: A at 8 MB, B uncapped, the
oracle.


## Native stack: first overflow per shape (release build, default 8 MB, no `ulimit` change)

**No shape overflows at any depth up to 2 000 iterations** (D21, 156 programs, 8 MB, all finished; path depth up
to 20 076). Beyond that, measured directly where it was affordable (the run time is quadratic, d3) and otherwise
bisected on a small stack (`ulimit -s 128`, `256`, `512`, `1024`: the threshold grows linearly with the stack) and
extrapolated. gdb IS available here (`/usr/bin/gdb`); the passes were read from backtraces of the dev build
(`FOOLISH_SHADOW=0`, small `ulimit -s`).

| Shape (variants) | Pass that overflows | n at 128 KB (ok, overflow) | first overflow at 8 MB |
|---|---|---|---|
| `nest` v0, v1 (deep VALUE) | renderer (`render_brane` ... `process_form`) | 57..59 | **4 325, measured** (4 324 ok; v1 the same). 1 MB: 520 ok, 540 aborts |
| `down` (all 6), `sum` v1 v2 v3, `fibloop` (4), `modpow` v0, `evenodd` (2), `factmod` (2), `nested2` (2), `cyc3` (2), `ack` v0, `josephus` | `FirPointer::value` recursion (called from `check_recoordinated_null_const_conflict` in `fir_op_step`) | 675..750 | `down`: 50 000 measured ok; about 52 000 extrapolated (3 250 at 512 KB, 6 500 at 1 MB). The others have the same frame and a threshold within 7 percent of `down` at 128 KB |
| `gcdsub` (2), `collatz` | `FirCursor::as_i64` recursion (called from `combine`) | 337..362 | about 25 000 extrapolated (750 at 256 KB); measured: 20 000 ran fine (the generator's model cap) |
| `sum` v0 (`n + call`), `twocall` v0 | none: no result chain | none up to 3 200 | no overflow found (the nesting is in the value, not a chain) |
| `fibtree`, `gcdeuclid`, `digits`, `hanoi`, `binrev`, `modpow` v1, `twocall` v1 v2, `ack` v1, `tabsum` | not reachable: the model caps the count (16, 86, 19, 62, 62, 62, 14 or 11, 40, 800) | none at the cap | none |

Reading it: per iteration the value chain costs about 190 bytes of stack (`down`) or 375 bytes (`gcdsub`, two
functions per iteration), per level of a deep value the renderer costs 1.9 KB. The stepper itself (`step_inner`,
`revive_at`, the resumable path) overflowed in no run, at any stack size tried (128 KB with 600 iterations: the abort is
always in `value`/`as_i64`). The two aborts that were seen under gdb inside `parse_*` at 128 KB (a dev build on a stack
smaller than any real one) are the known parser recursion, not a finding.

## Other observations (not defects of the stepper)

* **B is O(path depth) per step**: 300 iterations take 2 to 20 s, 1 000 take 45 to 55 s, 2 000 several minutes to
  over an hour. All 156 D21 programs finished in B (longest 1 413 s then 4 000 s allowed); none was left uncompared.
* **A is O(n squared) in total** (d3), which is why no direct 8 MB run past 50 000 iterations was made.
* `ack` v2 and `twocall` v1 give the largest step counts (up to 7.3 million steps in one program).

## Counts

| class | programs |
|---|---|
| MATCH | 6574 |
| EQUIV | 0 |
| WRONG | 0 |
| NK | 0 |
| ALARM | 0 |
| CRASH-A | 0 |
| CRASH-BOTH | 0 |
| HANG | 0 |
| BTIMEOUT | 0 |
| **all** | **6574** |

| shape | programs | MATCH | EQUIV | WRONG | NK | ALARM | CRASH-A | CRASH-BOTH | HANG | BTIMEOUT |
|---|---|---|---|---|---|---|---|---|---|---|
| ack | 166 | 166 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| binrev | 141 | 141 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| collatz | 156 | 156 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| cyc3 | 200 | 200 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| digits | 64 | 64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| down | 936 | 936 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| evenodd | 312 | 312 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| factmod | 312 | 312 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fibloop | 624 | 624 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| fibtree | 135 | 135 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| gcdeuclid | 180 | 180 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| gcdsub | 312 | 312 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| hanoi | 120 | 120 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| josephus | 156 | 156 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| marks | 1000 | 1000 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| modpow | 243 | 243 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nest | 150 | 150 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| nested2 | 312 | 312 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| sum | 624 | 624 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tabsum | 200 | 200 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| twocall | 231 | 231 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

| max path depth (A) | programs | compared with B (A = B) | B timed out |
|---|---|---|---|
| 0..100 | 2158 | 2158 | 0 |
| 101..1000 | 3857 | 3857 | 0 |
| 1001..5000 | 480 | 480 | 0 |
| 5001..more | 79 | 79 | 0 |

max path depth 20076, max steps 7263209, total steps 123845954
first model iteration count with path depth > 100, per shape/variant: ack-v0:14, ack-v1:27, ack-v2:106, binrev-v0:17, binrev-v1:17, collatz-v0:18, cyc3-v0:17, cyc3-v1:18, digits-v0:17, down-v0:17, down-v1:18, down-v2:17, down-v3:17, down-v4:17, down-v5:17, evenodd-v0:17, evenodd-v1:18, factmod-v0:17, factmod-v1:18, fibloop-v0:17, fibloop-v1:17, fibloop-v2:18, fibloop-v3:17, fibtree-v0:16, fibtree-v1:16, gcdeuclid-v0:17, gcdeuclid-v1:17, gcdsub-v0:9, gcdsub-v1:9, hanoi-v0:13, josephus-v0:18, marks-v0:17, marks-v1:15, marks-v2:17, marks-v3:14, marks-v4:17, marks-v5:15, marks-v6:17, marks-v7:15, marks-v8:17, marks-v9:15, modpow-v0:17, modpow-v1:9, nest-v0:13, nest-v1:13, nest-v2:13, nested2-v0:16, nested2-v1:16, sum-v0:15, sum-v1:17, sum-v2:17, sum-v3:18, tabsum-v0:14, tabsum-v1:14, twocall-v0:15, twocall-v1:2438


## How to re-run

```sh
export FOOLISH_CLI=/yolo/target/foolish/<worktree>/release/foolish-cli
python3 gen.py 11 /yolo/tmp/deep/L11 --its 1,2,3,...,300     # all shapes; ITS = the ladder up to 300 (gen.LADDER)
python3 run.py /yolo/tmp/deep/L11 --workers 44 --timeout 60 --btimeout 180   # A at 8 MB, B uncapped, results.jsonl
python3 summ.py /yolo/tmp/deep/L11            # counts by class; `summ.py DIR EQUIV` lists a class
python3 summall.py DIR1 DIR2 ...              # the markdown tables of this file
python3 midrun.py 72 17,60,200,500 1000,3000,7777,20000,60000,150000   # partial states at equal budgets
python3 run.py DIR --noref --maxits 50000     # A only, for the stack study
# stack study: (ulimit -s 128; foolish-cli run --max-steps 100000000 defects/d2_*.foo)
```

Classes (`summ.py`): MATCH (A = B = oracle, same steps and slots), EQUIV (A differs from B), WRONG and NK (A = B but not
the oracle), ALARM, CRASH-A (died at 8 MB, fine with an unlimited stack: a native-stack overflow), CRASH-BOTH, HANG,
BTIMEOUT (B gave up; not compared). Scratch is under `/yolo/tmp/deep` and is deleted when done.

## Not covered

debug-build shadow check on these
programs (the debug build is O(depth) per step on top of the reference; the release shadow `FOOLISH_SHADOW=1` was not
re-run here because B equality plus the mid-run check already compare every printed state); REPL and `step` commands;
programs with several top-level deep calls at once; recursion through strings or IO (none exist); any shape whose
model I could not state exactly (marks that change a value inside a recursion beyond the five call styles).

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: First version: deep-program differential (6 574 programs, no equivalence bug), two native-stack overflows (renderer, value chain) pinned, quadratic lookup cost pinned.
