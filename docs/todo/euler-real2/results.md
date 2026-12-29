# Project Euler at the real bounds, second measurement: after the climb, search-cost and self-mention fixes

Measured 2026-12-24 to 2026-12-29 on branch `claude/foop-37-perf-1346c51b` (head given at the foot of section I),
release build of `foolish-cli`, `ulimit -s unlimited`, `run --max-steps 100000000000`, `FOOLISH_STATS=1`, 48 cores,
slot memory cap 40 GiB (cgroup `memory.max` = 42949672960). Box 20 minutes per real-bound run, at most two long runs
at once. The runner is `run.sh` (it samples the child's peak RSS every 2 s, enforces the box, and kills at a 34 GB
guard so the slot's OOM killer is never reached). Programs `p*.foo`, the Python reference `reference.py` (`ref.txt`),
and every raw output (`*.out`, `*.err`, `*.sum`) are in this directory. The earlier measurement is
`foop-37-cost-merged/docs/todo/euler-real/results.md` (a tree WITHOUT the climb, nested-call and self-mention fixes).

## A. Read this first: two findings that change how to read the numbers

**A1. The nested-call fix is NOT in this branch.** The brief said it was integrated. It is not: `git merge-base
--is-ancestor` says commits `cfe2f8ae` (fix) and `a27c8890` (case promoted) are absent from HEAD; only the README and the
pin `docs/todo/nested-call/` arrived (with the cleanup merge). On this binary the pin gives `want_db = 1` etc. (all five
wrong, as in the earlier run). The NK-loop fix (`568043fe`) and the self-mention fix (`215cb79e`) ARE in. Consequence: the
"original, unrestructured" Euler 21 (`p21_orig.foo`) cannot be judged against the fixed engine here; on this binary it is
**wrong** (see D). Merge `claude/foop-37-nestedcall-1346c51b` and re-run `p21_orig.foo` (one command, section K) to get that
number; I did not merge, because the task forbade touching Rust source and other worktrees.

**A2. Everything that timed out before still times out, but each step is 1.3 to 9.5 times cheaper.** What stops the six is now memory (Euler 14, 21) or the step count
combined with nesting depth (4, 7, 10, 12). Section G.

## B. Table, real bounds (box 20 min)

Time is wall clock; for a finished run "steps" and "peak RSS" are the run's own (`STATS`, `/usr/bin/time`); for a
timed-out run the RSS is the last sample of the watcher and "steps reached" is ESTIMATED as 2,000,000 x (peak RSS of
the run / peak RSS of the same program cut at 2,000,000 steps), i.e. it assumes constant bytes per step (see G).
"Earlier" is the earlier measurement's time (and answer) for the same program.

| Euler | Real bound | Answer | Correct? | Time | Steps | Peak RSS | Earlier |
|---|---|---|---|---|---|---|---|
| 1 | below 1000 | 233168 | yes | 0.68 s | 217,188 | 143 MB | 1.28 s, 233168 |
| 2 | 4000000 | 4613732 | yes | 0.02 s | 8,286 | 6 MB | 0.02 s |
| 3 | 600851475143 | 6857 | yes | 3.85 s | 315,714 | 172 MB | 4.82 s |
| 4 | 100..999 | not reached | n/a | TIMEOUT 20 min | about 5.8 M (est.) | 2.2 GB | timeout |
| 5 | 1..20 | 232792560 | yes | 0.04 s | 13,430 | 8 MB | 0.04 s |
| 6 | 100 | 25164150 | yes | 0.07 s | 21,718 | 11 MB | 0.07 s |
| 7 | 10001st prime | not reached | n/a | TIMEOUT 20 min | about 8.0 M (est.) | 4.6 GB | timeout |
| 9 | 1000 | 31875000 | yes | 0.20 s | 53,273 | 52 MB | 0.21 s |
| 10 | below 2000000 | not reached | n/a | TIMEOUT 20 min | about 8.9 M (est.) | 4.2 GB | timeout |
| 12 | more than 500 divisors | not reached | n/a | TIMEOUT 20 min | about 8.6 M (est.) | 4.7 GB | timeout |
| 14 | below 1000000 | not reached | n/a | TIMEOUT 20 min | about 76 M (est.) | 28.9 GB | timeout, 20.8 GB |
| 15 | 20 by 20 | 137846528820 | yes | 0.00 s | 4,095 | 5 MB | 0.00 s |
| 19 | 1901-2000 | 171 | yes | 35.33 s | 680,727 | 327 MB | 28.9 s (see note) |
| 21 | below 10000 | not reached | n/a | MEMORY GUARD at 34 GB, 714 s | about 71 M (est.) | 34.8 GB | timeout, 31.4 GB at 20 min |
| 21 original form (`p21_orig.foo`) | below 10000 | **wrong at small rungs** (A1, D) | no | TIMEOUT 20 min | about 60 M (est.) | 30.3 GB | not run |

All eight solved answers equal `ref.txt` (233168, 4613732, 6857, 232792560, 25164150, 31875000, 137846528820, 171).
Peak RSS in MB/GB here is KiB x 1024. The 34 GB guard is mine, below the slot's 40 GiB cap; Euler 21 was still
growing (+1.3 GB per minute at the end) and would have been OOM-killed by the cap within about 4 more minutes.

Note on Euler 19 (slower than before: 35.3 s against 28.9 s, 327 MB against 232 MB, and 680,727 steps against 693,931).
One run each; this one shared the machine with two long runs (memory bandwidth), the earlier one with ladders. The step
count differs because the self-mention and climb changes are in; I did not isolate which change moved the time and
do not claim it is a regression or noise.

Also unchanged from before and not re-run (no engine change touches them, the brief did not ask): Euler 16, 20, 25.

## C. Same ladders as before, with all fixes (each rung one run; `scaling/ladder.tsv`, `ladders2.log`)

Time and speedup against the earlier measurement (same program, same bound):

| Rung | Earlier | Now | Speedup | Steps now | Peak RSS now |
|---|---|---|---|---|---|
| 4, bound 45 | 7.14 s | 6.76 s | 1.1x | 376,220 | 141 MB |
| 4, bound 75 | 114.1 s | 69.7 s | 1.6x | 829,383 | 289 MB |
| 4, bound 99 | 499.1 s | 294.6 s | 1.7x | 1,408,267 | 475 MB |
| 7, n = 300 | 37.3 s | 16.7 s | 2.2x | 1,378,461 | 731 MB |
| 7, n = 500 | 334.0 s | 80.1 s | 4.2x | 3,050,157 | 1.62 GB |
| 7, n = 700 | timeout (10 min) | 368.2 s, 5279 correct | new | 5,165,549 | 2.74 GB |
| 10, below 1000 | 7.58 s | 3.52 s | 2.2x | 643,255 | 278 MB |
| 10, below 3000 | 414.9 s | 63.6 s | 6.5x | 2,839,740 | 1.23 GB |
| 10, below 10000 | timeout (10 min) | timeout (15 min box) | none | | |
| 12, k = 40 | 15.15 s | 7.41 s | 2.0x | 941,014 | 472 MB |
| 12, k = 60 | timeout (10 min) | 158.0 s, 25200 correct | new | 4,117,723 | 2.11 GB |
| 14, below 300 | 28.25 s | 20.3 s | 1.4x | 6,396,273 | 2.37 GB |
| 14, below 1000 | 304.1 s | 201.7 s | 1.5x | 26,259,802 | 9.72 GB |
| 21, a below 1000 | 108.7 s | 68.2 s | 1.6x | 13,098,045 | 6.51 GB |

Steps are identical (up to the self-mention change) and memory per step is the same or 5 to 10 % higher (the climb
links, five `u32` per slot): the speedups are all in the cost of a step. Every ladder answer matched `reference.py`.

## D. Euler 21 and 14: original forms

**Euler 14** has no nested call: `p14.foo` already is the natural form (a loop `outer` that calls the chain loop `go`
once per start through the statement `len_s`; no `d(d(a))` shape). There is no "original unrestructured" version to
compare; nothing to keep.

**Euler 21** `p21_orig.foo` writes the natural form: `da = ({n = a; ...} d)$;` and `dda = ({n = ({n = a; ...} d)$; ...} d)$;`
as top-level statements, and the loop row reads `da` and `dda`. It is 1429 characters against 1487 and 32 lines against
31: not shorter in text, but each statement is separately named and readable, which is the point (the workaround has two
copies of the d call, nested, inside one long row expression). On THIS binary (A1: no nested-call fix) it is **wrong**:

| Rung | `p21.foo` (workaround) | `p21_orig.foo` | Reference |
|---|---|---|---|
| a below 300 | 504, 5.3 s, 1.06 GB | **-34**, 2.7 s, 419 MB | 504 |
| a below 1000 | 504, 67.2 s, 6.5 GB | **-530**, 29.2 s, 2.49 GB | 504 |

Negative totals mean `da == a` fired (subtract a) while `dda == a` did not (add a): `dda` read 1 where it should read
`a`. This is the known defect (`docs/todo/nested-call`) showing again, in the exact program that found it; no new
defect. Outputs in `small/`. The text and the cost of the original form after the nested-call fix are NOT measured. The
speed is informative anyway: the original form took 2.2 to 2.3 times less time per rung because it computes the wrong
(shorter) thing, so do not read it as a gain. 2M-step cut: 7.8 s against 4.6 s for the workaround, 16.0 M pattern
matches against 8.2 M (the extra statements per iteration).

## E. What each remaining failure is, at 2,000,000 steps (`cut/`)

Taken from the same program at the real bound with `--max-steps 2000000`, so every row is the same number of steps.
Depth = `max_path_depth`; climb and matches are per step. "Earlier" is the earlier time to the same 2M steps.

| Problem | Time to 2M | Earlier | us/step | Depth | Slots | climb_branes/step | pattern_matches/step | RSS | B/step |
|---|---|---|---|---|---|---|---|---|---|
| 4 | 155.5 s | 298 s | 77.8 | 6,364 | 1,738,950 | 5.3 | 31.3 | 751 MB | 375 |
| 7 | 30.7 s | 237 s | 15.3 | 59,222 | 2,700,752 | 26.2 | 63.3 | 1128 MB | 564 |
| 10 | 23.4 s | 223 s | 11.7 | 58,103 | 2,147,938 | 17.7 | 43.2 | 914 MB | 457 |
| 12 | 26.9 s | 213 s | 13.4 | 54,980 | 2,573,941 | 24.3 | 59.5 | 1075 MB | 538 |
| 14 | 4.3 s | 5.6 s | 2.1 | 1,254 | 1,719,238 | 0.6 | 3.0 | 745 MB | 373 |
| 21 | 4.6 s | 7.1 s | 2.3 | 1,537 | 2,309,273 | 1.1 | 4.1 | 963 MB | 482 |
| 21 original | 7.8 s | n/a | 3.9 | 2,820 | 2,353,776 | 2.1 | 8.0 | 983 MB | 492 |

Per-step cost is down 7.7 to 9.5 times for the flat loops (7, 10, 12: the climb now takes the direct path) and 1.3 to
1.9 times for the others. Slots are the same as before (the arena is unchanged).

## F. What dominates each remaining failure

| Problem | Dominant limit | Evidence |
|---|---|---|
| 7, 10, 12 | Per-step cost growing with depth (climb class b), and, behind it, raw step count and memory. | 11.7 to 15.3 us/step at depth 55 to 59 thousand against 2.1 us/step at depth 1.3 thousand (14); 18 to 26 climb levels and 43 to 63 pattern matches per step; these loops nest one level per iteration, so depth is proportional to the iteration count and never unwinds. Even at 8 to 9 million steps in 20 min the RSS is only 4 to 5 GB: memory does not bind yet, but the estimated real-bound step counts (3.3e8, 1.9e10, 3.1e9) times 460 to 560 B/step are 170 GB, 8.6 TB and 1.6 TB. |
| 4 | Per-step cost not explained by the counters; then raw step count. | 77.8 us/step with only 5.3 climbs and 31 matches per step (7 does 63 matches at 15 us). Depth is 6.4 thousand (low). Still the open item of the earlier report: the counter that accounts for it is not in the stats. The fit puts the real bound at about 7.7e7 steps, which at 375 to 475 B/step is 29 to 37 GB (marginal for the cap) and, at 80 to 200+ us/step, 2 to 5 hours or far more as depth grows: a guess. |
| 14 | Arena memory (bytes per step against the 40 GiB cap), then raw step count. | 28.9 GB held at 20 min, growing 1.4 GB/min; depth low (1.3 k) and 2.1 us/step: the stepper is not the limit. Needs about 1.4e11 steps (fit, a guess) which at 63 thousand steps/s is about 27 days even with free memory, and 52 TB at 373 B/step. |
| 21 | Arena memory. | 34 GB at 714 s, at about 100 thousand steps/s (2.3 us/step); the cap is hit 7 minutes before the box ends. Needs about 4e8 steps (fit from 2 rungs: a guess), i.e. about 190 GB at 480 B/step, but only about 1 to 4 hours of stepping at the observed rate (a guess: the per-step cost grows from 2.3 us at 2M steps to 5.2 us at 13M). So with the arena bounded, 21 would be within reach; nothing else is. |
| 21 original | Same, plus the nested-call defect (A1, D). | |

## G. Extrapolation to the real bound (honest version)

Method: for each problem a log-log least-squares line through its last three ladder rungs (two for 10 and 21), for steps,
time and RSS against the bound, evaluated at the real bound. Caveats. (1) Two or three points per line; (2) the bound
is not the loop count: 4 steps on pairs, 12 on the triangle index that reaches 500 divisors (the fit exponent is above 3 because the index needed jumps with k); 14 on the Collatz chain lengths, 21 on a full divisor scan per `a`; (3) time per
step grows with depth for the flat loops, so a power law through small rungs under-predicts; (4) memory per step is
the one stable quantity (370 to 565 B/step per program), so memory is the best-founded number here; (5) nothing in these
numbers allows for any engine change. Treat times as order of magnitude at best.

| Problem | Real-bound steps (fit) | Fit exponents (steps, time, bound) | Memory at measured B/step | Time (fit) |
|---|---|---|---|---|
| 4 | 7.7e7 | 1.74, 5.1 | 29 to 37 GB | days or more: guess; the fit's 4e7 s is not to be believed (exponent 5.1 from 3 rungs) |
| 7 | 3.3e8 | 1.56, 3.6 | 170 GB | 55 days by the fit; 10 to 1000 times that if depth keeps scaling per-step cost: guess |
| 10 | 1.9e10 | 1.35 (2 rungs) | 8.6 TB | far beyond any box |
| 12 | 3.1e9 | 3.16, 5.7 (3 rungs, k = 20, 40, 60) | about 1.6 TB | years by the fit (2e7 s): guess |
| 14 | 1.4e11 | 1.24, 1.8 | 52 TB | 27 days at the rate of today, no growth |
| 21 | 4.0e8 | 1.48, 2.1 (2 rungs) | 190 GB | 1 to 4 hours: guess (see F) |

Where I am guessing: every time except the 14 row and the memory column; the step-count column to within perhaps a
factor of 3 for 7 and 21 (the ladders reach 5.2 M and 13 M steps), a factor of 10 or worse for 4, 10, 12, 14. The
conclusion does not depend on the guess: in every row the memory alone exceeds the 40 GiB cap by 4 to 1000 times,
except Euler 4, which is marginal.

## H. Ranking of the next engine work, by problems unblocked at the real bound

Counting the six timed-out programs (4, 7, 10, 12, 14, 21) plus 16, 20, 25. A judgment from the measurements above;
none of the changes was tried, and every "unblocks" assumes the arena stops growing with the step count.

1. **Skipping call-stack frames for late-bound names (Q2, `async-fvm/design-iteration-1.md` D7), together with releasing
   the frames the skip no longer reaches: up to three problems (7, 12 at hours, and 10 at about 11 hours), all guesses.** The climb (class b)
   is the whole gap between 12 to 15 us/step (flat loops, depth 55 to 59 thousand) and 2 us/step (14, 21, depth 1.3
   thousand). At 2 us/step the estimated step counts are 3.3e8 x 2 us = about 11 minutes (7), 3.1e9 x 2 us = about 1.7
   hours (12; its step count is the least certain), 1.9e10 x 2 us = about 11 hours (10). Alone it does not unblock any of them:
   it leaves 530 B/step (170 GB for Euler 7). The three loops nest one frame per iteration and none of the frames has
   concluded, so freeing concluded frames (item 2) does not touch them; they need the skip to be able to say a frame
   is no longer reachable and may be dropped (a tail-call-like release).
2. **Freeing memory (garbage collection of concluded frames): unblocks Euler 21, may unblock 4, helps 14 without unblocking it.**
   14 and 21 are the programs whose inner loop finishes and unwinds (depth 1.3 to 1.5 thousand); their memory is
   almost all concluded frames, so freeing them turns the 190 GB of Euler 21 into something proportional to the live depth. 21 is
   then a one to few hours run (F: a guess). 14 still needs about 1e11 steps (27 days at the present rate). 4's memory
   (29 to 37 GB) would fit, but its per-step cost is unchanged (I2). It is the first limit that every faster
   stepper meets: Euler 14 and 21 reached the cap at 2.3 us/step.
3. **Bignums: unblocks 16, 20 and 25 (three problems), and nothing else.** The only item that unblocks problems the other
   items cannot, with certainty about what it unblocks and none about what it costs (the digit arithmetic is not
   measured here). Independent of the rest.
4. **Computed index: unblocks none.** Euler 19 is solved at 35 s; its 29 million pattern matches for table lookups are a
   cost. In 14 and 21 the lookups are 3 to 8 matches per step, not the limit.

## I. Defects and pins

**I1.** The nested-call defect (`docs/todo/nested-call/top_statement_with_nested_call_in_loop.foo`, five `want_*` read 1)
still shows on this branch, because its fix (`cfe2f8ae`, `a27c8890`) is not merged here (A1). The new evidence is
`small/p21_orig_300.foo` (gives -34, expected 504) and `small/p21_orig_1000.foo` (-530, expected 504): the whole
Euler 21 in natural form is the same defect.

**I2.** Not a defect but a statement of the open item: Euler 4 runs 77.8 us/step at depth 6.4 thousand and 31 matches
and 5.3 climbs per step, which the counters do not explain (7 is 15 us at 63 matches and 26 climbs). The counter that
accounts for it is missing; it is the likeliest place to find a cheap factor on the one problem that is close to the
cap.

**I3.** The memory guard: the runner's watcher is mine; the slot's cap is a real wall. No program was killed by the
cgroup.

## J. Test state of this tree

`cargo test --workspace --no-fail-fast`: foolish-ubca2 lib 310 passed, 1 failed:
`einmo_gates::einmo_tests::einmo_gate_verified` (red for the cases awaiting the human, as before); the other test binaries
(133, 4, 84, 77 tests) pass. No Rust source or `checked/`/`verified/` file was changed by this work.

## K. How to re-run

```
cd docs/todo/euler-real2
bash run.sh p21_orig.foo            # 20-minute box, 34 GB guard; writes p21_orig.{out,err,sum,time,watch}
bash run.sh p14.foo 2000000 900     # a 2,000,000-step cut (run it in a copy directory to keep the real outputs)
python3 -I ladder.py p07=100,300    # ladder rungs into scaling/ (set LADDER_TIMEOUT)
```

Interrupted once: a machine reboot killed the first runs of Euler 4 and 14 at about 17 minutes (peaks 2.0 GB and 25.5 GB,
`interrupted/`); both were rerun from scratch and are the numbers above.



## L. Raw ladder rows (this binary)

problem, bound, expected, got, seconds, peak KB, steps, slots, climb_branes, pattern_matches (TIMEOUT rows: box in seconds)

| problem | bound | expected | got | seconds | peak KB | steps | slots | climb_branes | pattern_matches |
|---|---|---|---|---|---|---|---|---|---|
| p07 | 100 | 541 | 541 | 0.79 | 129096 | 242586 | 303183 | 732761 | 2030576 |
| p07 | 300 | 1987 | 1987 | 16.69 | 731188 | 1378461 | 1743973 | 21967445 | 54322873 |
| p07 | 500 | 3571 | 3571 | 80.07 | 1617468 | 3050157 | 3872333 | 105757669 | 251446447 |
| p10 | 1000 | 76127 | 76127 | 3.52 | 278108 | 643255 | 646351 | 3299710 | 8610431 |
| p10 | 3000 | 593823 | 593823 | 63.56 | 1225808 | 2839740 | 2873945 | 62663408 | 150536408 |
| p14 | 100 | 97 | 97 | 3.08 | 559160 | 1500839 | 1289366 | 767679 | 3903167 |
| p14 | 300 | 231 | 231 | 20.28 | 2370116 | 6396273 | 5486445 | 6812540 | 37599597 |
| p14 | 1000 | 871 | 871 | 201.72 | 9721352 | 26259802 | 22513759 | 75541470 | 438802297 |
| p21 | 300 | 504 | 504 | 5.67 | 1059900 | 2197709 | 2539489 | 2546059 | 9483367 |
| p21 | 1000 | 504 | 504 | 68.20 | 6511256 | 13098045 | 15656231 | 44145482 | 168591905 |
| p04 | 45 | 1221 | 1221 | 6.76 | 141372 | 376220 | 320822 | 1461464 | 8670307 |
| p04 | 60 | 2552 | 2552 | 22.78 | 211996 | 592102 | 483520 | 5421021 | 32362471 |
| p04 | 75 | 4884 | 4884 | 69.67 | 288516 | 829383 | 650832 | 14775744 | 88413879 |
| p12 | 20 | 630 | 630 | 0.26 | 61484 | 124015 | 138571 | 177446 | 572234 |
| p12 | 40 | 5460 | 5460 | 7.41 | 471660 | 941014 | 1121876 | 9572213 | 24927828 |
| p04 | 99 | 9009 | 9009 | 294.60 | 475384 | 1408267 | 1079896 | 50462041 | 302352995 |
| p07 | 700 | 5279 | 5279 | 368.19 | 2743384 | 5165549 | 6569978 | 300693065 | 699120378 |
| p10 | 10000 | 5736396 | None | TIMEOUT>900 |  |  |  |  |  |
| p12 | 60 | 25200 | 25200 | 158.03 | 2112060 | 4117723 | 5054333 | 182152755 | 427402205 |
| p04 | 99 | 9009 | 9009 | 294.60 | 475384 | 1408267 | 1079896 | 50462041 | 302352995 |
| p07 | 700 | 5279 | 5279 | 368.19 | 2743384 | 5165549 | 6569978 | 300693065 | 699120378 |
| p10 | 10000 | 5736396 | None | TIMEOUT>900 |  |  |  |  |  |
| p12 | 60 | 25200 | 25200 | 158.03 | 2112060 | 4117723 | 5054333 | 182152755 | 427402205 |

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: second real-bound Euler measurement with the climb, search-cost and self-mention fixes; finding that the nested-call fix is not in this branch; ranking of next engine work.
