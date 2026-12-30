# Project Euler at the real bounds, third measurement: integrated branch (stepper, search costs, direct path, chain memo)

Measured 2026-12-30 on branch `claude/foop-37-euler3-1346c51b` (from `claude/foop-37-perf2-1346c51b`, head `22dd3efd`),
release `foolish-cli`, `ulimit -s unlimited`, `run --max-steps 100000000000`, `FOOLISH_STATS=1`, 48 cores, slot
memory cap 40 GiB (cgroup `memory.max` 42,949,672,960; about 6 GB of it was already in use by the slot). Runner:
`run.sh` (samples peak RSS every 2 s, enforces the 20-minute box, kills at a memory guard; here the guard is 30 GB
per run, 30,000,000 KB). Programs `p*.foo` and `reference.py`/`ref.txt` are copied unchanged from
`docs/todo/euler-real2/` on `claude/foop-37-perf-1346c51b` (the restructured forms; `p21_orig.foo` is the
natural form with `da`/`dda` as separate top-level statements). Raw outputs: `real/` (the seven real-bound
runs), `cut/` (step-cut runs), `rungs.tsv` and `rungs_p04_ladder.tsv` (ladders), `profile/` (gdb samples),
`defects/` (three pinned findings). "Previous" is `euler-real2/results.md`.

## A. Read this first: the picture changed, and none of the six unsolved problems is solved

**A1. The engine is now 3 to 19 times cheaper per step, and that moved the wall from time to three other
things.** For the three flat loops (7, 10, 12) a step costs 0.8 to 0.9 us from step 1 M to step 8 M, flat in the
depth (previous: 11.7 to 15.3 us at 2 M steps). For 14 and 21 it is 0.8 to 0.9 us (previous 2.1 to 2.3). So the
runs now reach in minutes what took the whole box before, and then hit:

* **Memory** for 14, 21, 21 original: killed by my 30 GB guard at 313 s, 146 s, 148 s (about 116 M, 102 M, 97 M
  steps; section B). Previous: 28.9 GB and 34 GB after 20 and 12 minutes.
* **A hard limit in the stepper** for 7, 10, 12: `stepper::MAX_PATH_DEPTH = 1,000,000` (`stepper.rs:46`). When the
  stored path reaches it, `resolve` returns `None` and every later step does nothing. The run keeps
  burning CPU at 100 % with constant RSS and no result until `--max-steps` ends (which is 10^11 here). All three
  hit it at about step 34 M (about 39 s, 10 to 11 GB). This is **defect D2** (section H); the run is silent, there
  is no error. This is the "stepper depth limit" blocker of the standing goal, now measured exactly.
* **A cost that grows with what the program has built** (Euler 4): 6 us per step at 1 M steps, 46 us at 8 M
  (section E). Samples under gdb put it in `found_by_reference` (`settle_a_read_of_itself_memo`, `sift_holds_unresolved_relative_index`):
  **defect D3**.

**A2. The unwinding of a deep flat loop is quadratic, and it is NOT the climb. This is defect D1.** Euler 7 at
n = 1000 does its first 8 M steps in 7.3 s and its last 0.97 M steps in 213 s. `FirPointer::value` follows the chain
of settled results recursively (one level per call already concluded), and `check_recoordinated_null_const_conflict`
(`search_dispatch.rs:398`) calls it for every statement that concludes. The chain grows with the number of frames
unwound, so each concluding statement costs O(frames). gdb samples: 345 of the 420 frames printed (the top 14 of each of 30
samples) were `FirPointer::value`, and six full stacks were 955 to 23,113 frames deep (n = 500); the climb counters are flat
(sections F, H). This is why every ladder rung for 7, 10, 12 beyond a few thousand steps' depth timed out.

**A3. Euler 21 in its original form is now correct.** The nested-call fix is in this tree: `p21_orig.foo` gives 504
at bound 300 and 1000 (reference 504; previous binary: -34 and -530). Its cost is the workaround's plus about 5 %.

## B. Table, real bounds (box 20 minutes; guard 30 GB)

Steps for runs that were killed are ESTIMATED as peak RSS / (bytes per step measured on the same program at a
32 M-step cut, or at the 8 M cut for Euler 4), which assumes constant bytes per step (it is constant to within 3 %
over the cuts, section E). "Previous" is the previous table's row for the same program.

| Euler | Real bound | Answer | Correct? | Time | Steps | Peak RSS | Previous |
|---|---|---|---|---|---|---|---|
| 4 | 100..999 | not reached (answer 906609) | no | TIMEOUT 20 min | about 10.5 M (est.) | 3.53 GB | TIMEOUT, about 5.8 M steps, 2.2 GB |
| 7 | 10001st prime | not reached (104743) | no | STALLED at the depth cap after about 34 M steps (39 s); the run was left to the 20-minute box with no change | 34 M, then no-ops | 10.92 GB, constant from 39 s | TIMEOUT, about 8.0 M steps |
| 10 | below 2,000,000 | not reached (142913828922) | no | STALLED at the depth cap after about 34 M steps (40 s); killed by me at 222 s, RSS constant since about 40 s | 34 M, then no-ops | 10.15 GB | TIMEOUT, about 8.9 M steps |
| 12 | more than 500 divisors | not reached (76576500) | no | STALLED at the depth cap after about 34 M steps (36 s); killed by me at 240 s | 34 M, then no-ops | 11.11 GB | TIMEOUT, about 8.6 M steps |
| 14 | below 1,000,000 | not reached (837799) | no | MEMORY GUARD (30 GB) at 313 s | about 116 M (est.) | 30.06 GB | TIMEOUT, about 76 M steps, 28.9 GB, 1200 s |
| 21 | below 10,000 | not reached (31626) | no | MEMORY GUARD (30 GB) at 146 s | about 102 M (est.) | 30.35 GB | MEMORY GUARD at 34 GB, 714 s, about 71 M steps |
| 21 original form | below 10,000 | not reached (31626) | no | MEMORY GUARD (30 GB) at 148 s | about 97 M (est.) | 30.26 GB | wrong at small rungs, TIMEOUT |

**Newly solved at the real bound: none.** Newly correct: Euler 21 original at the rungs (504, 504), and every
ladder rung that finished matched `reference.py` (section C).

Deviations from the brief, stated plainly: (1) the stalled runs of 10 and 12 were killed by me at 3.7 and 4 minutes,
not run to the 20-minute box: their RSS had been constant for more than 3 minutes at 100 % CPU, and a 40 M-step cut
of each program (`cut/p10_40000000`, `cut/p12_40000000`) shows `max_path_depth=1000000` and slots frozen, so the box
could only have repeated the Euler 7 result, which was run to its full 1200 s (`real/p07.sum`: TIMEOUT, RSS
10,922,036 KB unchanged from 39 s). (2) The guard is mine: no run reached the slot's cap. (3) Euler 4 was run in
parallel with the others, as the brief allows (two long runs at once; some short step-cut runs also overlapped).

## C. Ladders: every rung, with the largest rungs of the previous document extended

Time, steps, peak RSS; "Previous" is the previous document's time for the same rung. All finished rungs gave the
reference answer. `TIMEOUT` rows give the box and the last RSS sample.

| Problem | Rung | Answer | Time | Steps | Peak RSS | Previous |
|---|---|---|---|---|---|---|
| 4 | bound 60 | 2552 | 3.40 s | 592,102 | 172 MB | 22.8 s |
| 4 | bound 99 | 9009 | 37.64 s | 1,408,267 | 353 MB | 294.6 s (7.8 times less) |
| 4 | bound 140 (new) | 15851 | 285.2 s | 3,300,732 | 866 MB | none |
| 4 | bound 170 (new) | see section K | | | | none |
| 4 | bound 200 (new) | 36863 expected | TIMEOUT 20 min | | | none |
| 7 | n = 700 | 5279 | 72.8 s (chain-memo document; not re-run) | 5,165,549 | 1.58 GB | 368.2 s |
| 7 | n = 1000 (new) | 7919 | 220.5 s | 8,970,629 | 2.76 GB | none |
| 7 | n = 1250 (new) | 10177 | 843.9 s | 12,646,148 | 3.90 GB | none |
| 7 | n = 1500 (new) | 12553 expected | TIMEOUT 25 min (300 s box earlier, then 1500 s: both no answer) | | 5.16 GB | none |
| 10 | below 3000 | 593823 | 17.1 s (chain-memo document; not re-run) | 2,839,740 | 793 MB | 63.6 s |
| 10 | below 5000 (new) | 1548136 | 70.2 s | 5,677,752 | 1.59 GB | none |
| 10 | below 10000 | 5736396 expected | TIMEOUT 20 min | | 4.10 GB | TIMEOUT 15 min |
| 12 | k = 60 | 25200 | 36.0 s (chain-memo document; not re-run) | 4,117,723 | 1.24 GB | 158.0 s |
| 12 | k = 80 (same triangle, 25200) | 25200 | 36.6 s | 4,117,723 | 1.24 GB | none |
| 12 | k = 100 (new, 73920) | 73920 expected | TIMEOUT 15 min | | 3.56 GB | none |
| 14 | below 1000 | 871 | 201.7 s (previous; not re-run) | 26,259,802 | 9.72 GB | 201.7 s |
| 14 | below 2000 (new) | 1161 | 117.1 s | 58,659,669 | 15.10 GB | none |
| 14 | below 3000 (new) | 2919 | 233.8 s | 93,916,323 | 24.20 GB | none |
| 21 | a below 1000 | 504 | 68.2 s (previous; not re-run) | 13,098,045 | 6.51 GB | 68.2 s |
| 21 | a below 2000 (new) | 2898 | 45.7 s | 36,586,327 | 10.84 GB | none |
| 21 | a below 3000 (new) | 8442 | 97.1 s | 66,765,460 | 19.83 GB | none |
| 21 original | a below 300 | 504 | 1.88 s | 2,180,585 | 6 MB (RSS sample missed) | wrong (-34) |
| 21 original | a below 1000 | 504 | 13.6 s | 13,038,221 | 4.12 GB | wrong (-530) |

Notes: the 21 and 14 rungs at 1000 took 68 s and 202 s in the previous document and are not repeated; at the
same bound this binary needs a fraction of that (14 below 3000 takes 234 s for 3.6 times the steps). The p07 ladder
is the sharpest evidence for D1: 700, 1000, 1250 take 73, 220, 844 s for 5.2 M, 9.0 M, 12.6 M steps; the forward
steps cost about 1 us each, so the time is almost all the unwind. The exponent of time on steps is about 2 from 700
to 1000 and about 3.9 from 1000 to 1250: steeper than quadratic, which fits a chain walk that falls out of the
cache once the chain's slots (3 to 4 GB of arena) no longer fit (a guess; not measured).

## D. Time to a fixed number of steps, and the depth question (1 M, 2 M, 4 M, 8 M steps)

Same program as the real bound with `--max-steps` at each cut (`cut/`). us/step is wall / steps.

| Problem | Steps | Time | us/step | max path depth | Slots | climb/step | matches/step | RSS | B/step |
|---|---|---|---|---|---|---|---|---|---|
| 4 | 1 M | 6.1 s | 6.14 | 3,207 | 753,806 | 0.03 | 0.17 | 329 MB | 345 |
| 4 | 2 M | 18.9 s | 9.43 | 6,364 | 1,507,502 | 0.03 | 0.17 | 654 MB | 343 |
| 4 | 4 M | 65.8 s | 16.45 | 12,677 | 3,015,230 | 0.03 | 0.17 | 1307 MB | 343 |
| 4 | 8 M | 369.3 s | 46.16 | 34,377 | 5,874,891 | 0.03 | 0.19 | 2550 MB | 334 |
| 7 | 1 M | 0.8 s | 0.85 | 29,528 | 716,546 | 0.05 | 0.21 | 318 MB | 333 |
| 7 | 2 M | 1.7 s | 0.85 | 59,222 | 1,436,425 | 0.05 | 0.21 | 636 MB | 333 |
| 7 | 4 M | 3.6 s | 0.90 | 118,721 | 2,878,028 | 0.05 | 0.21 | 1271 MB | 333 |
| 7 | 8 M | 7.5 s | 0.94 | 237,899 | 5,764,356 | 0.05 | 0.21 | 2541 MB | 333 |
| 10 | 1 M | 0.8 s | 0.81 | 29,006 | 642,637 | 0.04 | 0.20 | 291 MB | 305 |
| 10 | 2 M | 1.6 s | 0.82 | 58,103 | 1,287,613 | 0.04 | 0.20 | 579 MB | 304 |
| 10 | 4 M | 3.5 s | 0.86 | 116,358 | 2,578,824 | 0.04 | 0.20 | 1158 MB | 304 |
| 10 | 8 M | 7.2 s | 0.90 | 232,975 | 5,163,513 | 0.04 | 0.20 | 2314 MB | 303 |
| 12 | 1 M | 0.8 s | 0.81 | 26,918 | 692,682 | 0.05 | 0.22 | 308 MB | 323 |
| 12 | 2 M | 1.6 s | 0.79 | 54,980 | 1,397,770 | 0.05 | 0.22 | 618 MB | 324 |
| 12 | 4 M | 3.3 s | 0.83 | 111,989 | 2,817,114 | 0.05 | 0.22 | 1247 MB | 327 |
| 12 | 8 M | 6.8 s | 0.86 | 227,312 | 5,669,439 | 0.05 | 0.22 | 2504 MB | 328 |
| 14 | 1 M | 0.8 s | 0.77 | 1,081 | 569,898 | 0.03 | 0.16 | 258 MB | 271 |
| 14 | 2 M | 1.6 s | 0.78 | 1,254 | 1,136,110 | 0.03 | 0.16 | 512 MB | 268 |
| 14 | 4 M | 3.3 s | 0.81 | 1,735 | 2,267,329 | 0.03 | 0.16 | 1019 MB | 267 |
| 14 | 8 M | 7.3 s | 0.92 | 2,541 | 4,528,140 | 0.03 | 0.16 | 2031 MB | 266 |
| 21 | 1 M | 0.8 s | 0.78 | 981 | 641,148 | 0.04 | 0.18 | 284 MB | 297 |
| 21 | 2 M | 1.7 s | 0.83 | 1,537 | 1,291,679 | 0.04 | 0.18 | 567 MB | 297 |
| 21 | 4 M | 3.5 s | 0.86 | 2,395 | 2,602,764 | 0.04 | 0.18 | 1140 MB | 299 |
| 21 | 8 M | 7.4 s | 0.93 | 3,773 | 5,237,256 | 0.04 | 0.18 | 2292 MB | 300 |

Against the previous time to 2 M steps: 4: 155.5 s to 18.9 s (8.2 times); 7: 30.7 to 1.7 (18); 10: 23.4 to 1.6 (15);
12: 26.9 to 1.6 (17); 14: 4.3 to 1.6 (2.7); 21: 4.6 to 1.7 (2.7). The memo took the per-step cost out of the depth
for 7, 10, 12 entirely: 0.85 us at depth 237,899 equals 0.85 us at depth 29,528. Larger cuts (32 M steps, 14, 21,
21 original, to read bytes per step): 14: 43.4 s, 8.30 GB (259 B/step); 21: 36.3 s, 9.47 GB (296 B/step);
21 original: 38.9 s, 10.01 GB (313 B/step). 7 at 32 M: 36.7 s, 10.43 GB (326 B/step).

Per-step time grows with arena size (not with depth): 14 from 0.77 us at 1 M steps to 2.7 us averaged over its
116 M, 21 from 0.78 to 1.45 us averaged over 66.8 M (the rung). Cache and TLB misses are the likely reason (a guess).

## E. What each remaining failure is

| Problem | Dominant limit | Evidence |
|---|---|---|
| 7, 10, 12 | (1) The depth cap `MAX_PATH_DEPTH` = 1,000,000 stops the run at about 34 M steps. (2) Behind it, the unwind is quadratic (D1), (3) the memory per step is 305 to 333 B, so the real bound needs 100 GB to terabytes. | Section B (stall); section C (7: 73, 220, 844 s); section H. |
| 4 | Per-step cost growing with the iteration count (6 to 46 us from 1 M to 8 M steps), D3. Then memory: about 54 GB at the real bound. | `profile/p04_samples.txt`: 9 of 14 samples under `found_by_reference`, 8 in `settle_a_read_of_itself_memo` and the sift; counters flat (0.03 climbs and 0.17 matches per step). |
| 14 | Raw step count (about 8 x 10^10) and memory (259 B/step, so 20 TB). 2.7 us per step average. | Section B and G. |
| 21, 21 original | Arena memory only: about 4 x 10^8 steps at 297 B (118 GB) against a 34 GB usable cap. Time is not the problem (about 10 to 20 minutes at 1.5 to 3 us per step). | Sections B, C, G. |

## F. Where the time goes (profile; no Rust source changed)

A second release build with symbols (`CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=1`, into a
scratch target directory) was run under `gdb -batch` with SIGINT sent every 0.5 to 2 s and `bt` after each stop
(`profile/sample.gdb`). A poor man's sampling profiler: 30 and 14 samples, so only the shape is reliable.

* Euler 7 at n = 500, the unwind phase (30 samples, `profile/p07_500_unwind_samples.txt`): every sample is in
  `FVMStorage::validate`, `get_nyes`, `settled_constanic_result`, `Option::copied` or `FirPointer::value`, all leaf
  helpers of `value`'s recursion; 345 of the 420 frames printed (14 per sample) are `FirPointer::value`.
  Six full-stack samples had 955 to 23,113 frames (86,062 `value` frames in all, nearly every frame), above `check_recoordinated_null_const_conflict`
  (`search_dispatch.rs:398`), called from `fir_op_step` (the `Statement` arm, `fvm_storage.rs:1123`).
  By-kind act times at n = 300 (`FOOLISH_STATS=acts`): `Statement` 21 ms at step 1.1 M, 4,127 ms at the end
  (25 k more acts: 165 us each), every other kind within 5 ms to 100 ms. `climb_branes` and `pattern_matches` per
  step are flat in that phase.
* Euler 4 at 1 M to 4 M steps (`FOOLISH_STATS=acts`): `Search` acts 285 k at 4.4 s (15 us each) at 1 M steps,
  1.14 M at 55.3 s (48 us each) at 4 M steps; `Index` 9 to 22 us per act; `Statement` 3 to 11 us per act. The gdb
  samples (14) put 9 under `found_by_reference` (`search_dispatch.rs:227`) and 8 of those under
  `settle_a_read_of_itself_memo` (150) and `sift_holds_unresolved_relative_index` (76), plus 1 in the ring walk
  (`is_at_or_beneath`). Both are walks whose length is the size of what the found statement holds, and what a
  statement holds grows with the iteration (`best = nbest` is read by reference through the previous frames).

These are evidence of where, not of exactly why; no change was tried.

## G. Extrapolation to the real bound (honest version)

Method: log-log least squares through the last three completed rungs of the same ladder (steps against bound; for 12
against the triangle index `i` of the answer, because the bound `k` only moves the answer in jumps: k = 20, 40, 60
need i = 35, 104, 224; 500 needs i = 12,375). Memory is real-bound steps times the measured B/step; time is
steps times the measured forward cost. A guess where marked; two to three points per fit; the fit of steps is the
better-founded one (the same program, the same counter), the time columns are weak.

| Problem | Rung steps used | Exponent | Real-bound steps (fit) | B/step | Memory | Forward time at observed us/step | Verdict |
|---|---|---|---|---|---|---|---|
| 4 | bound 60, 99, 140 | 2.0 on bound (pairs: 1,326, 4,095, 8,646 give 447, 344, 382 steps per pair; the real range has 405,450 pairs: about 1.4 to 1.8 x 10^8) | about 1.6 x 10^8 (guess, factor 2) | 340 | about 54 GB | 1 to 6 us per step, if D3 were gone: 3 to 16 min. With D3 as it is: not computable (the cost grows about as steps^1.4 from the 99 and 140 rungs) | blocked by D3 first, then memory |
| 7 | n = 700, 1000, 1250 | 1.54 | 3.1 x 10^8 | 333 | 105 GB | 0.9 us: about 5 min, plus an unwind that is not a power law (D1) | blocked by D2 (depth 9.3 M at the end against 1 M), D1, memory |
| 10 | below 1000, 3000, 5000 | 1.35 | 1.9 x 10^10 | 304 | 5.7 TB | 0.9 us: about 4.7 hours | memory, step count |
| 12 | i = 35, 104, 224 | 1.89 on i | 7.8 x 10^9 (guess; a direct count c i^2 / 2 with c fit from i = 224 gives 1.3 x 10^10) | 325 | 2.5 to 4 TB | 0.85 us: about 2 to 3 hours | memory, step count |
| 14 | below 1000, 2000, 3000 | 1.16 | 7.9 x 10^10 | 259 | 20 TB | 2.7 us (observed average to 116 M): about 2.5 days | step count (about 520 steps per chain element), memory |
| 21 | below 1000, 2000, 3000 | 1.48 | 4.0 x 10^8 | 297 | 118 GB | 1.5 us (observed average to 66.8 M); more at 4 x 10^8 (guess): 10 to 30 min | memory only |

Where I am guessing: all time columns; the 10, 12, 14 step counts to a factor of 3; the 4 step count to a factor of
2. Where I am not: the bytes per step (stable within 3 to 10 % across cuts and rungs) and the stall and the memory
kills (measured).

Euler 7 in detail, because it is the nearest of the three flat loops: the forward phase is 8.0 M of the 8.97 M steps
at n = 1000, and the path depth is 29.5 per 1000 steps, so the real bound's forward phase (about 2.8 x 10^8 steps) reaches
a path depth of about 8 to 9 M, 8 to 9 times the cap. The unwind cost per concluding statement is about 4 ns per level of chain, taking the chain as about the path depth
(an inference from n = 300: 165 us per act at depth 38 k); with 10^4 frames to conclude and a chain of that order
times several, the unwind alone would take days to years at the real bound (a guess: it also leaves the cache).

## H. Defects pinned (small programs in `defects/`; no Rust changed)

**D1. `FirPointer::value` is a recursive walk of a growing chain, called for every statement conclusion
(`value_chain_unwind_quadratic.foo`).** Count-down 20,000 (the `down.tpl` probe): 1.84 M steps in 23.7 s
(12.9 us per step; the first 8 M steps of the real programs cost 0.85 us); 40,000 takes 99.9 s (4.2 times for 2 times n). The answer
is right (0); the cost is quadratic in the frames. Where: `search_dispatch.rs:398`
(`check_recoordinated_null_const_conflict`, `body.value(storage)`) reached from `fvm_storage.rs:1123`; `value` is
`fvm_storage.rs:796`. Not tried: path compression, a cached value in the settled node, or skipping the call when
the body is not a reference. The recursion also is non-tail and deep (23 k frames at n = 500), which is why the
runs need `ulimit -s unlimited`.

**D2. A silent stall at path depth 1,000,000 (`path_depth_cap_stall.foo`).** Count-down 250,000 with `--max-steps 60000000`:
13 s, "step budget exhausted", `max_path_depth=1000000`, slots frozen at 11.6 M while 60 M steps were counted. Every
step after the cap is a counted no-op. A run that has reached the cap never finishes and never says why. Wanted at
least: an error naming the limit; better: a limit that is not 1,000,000 (the size of a path entry was not looked up; at 16 to 24 bytes a
path of 10^8 entries would be 2 to 3 GB: a guess).

**D3. `found_by_reference` walks everything the found statement holds, per find
(`found_by_reference_sift_grows.foo`, Euler 4 at bound 99).** 26.7 us per step at 1.4 M steps against 5.7 at bound
60 and 46 at the real bound's 8 M steps, with flat search counters. Where: `search_dispatch.rs:76` (the sift) and
`:150` (the ring walk), called from `:227`.

## I. Ranking of the next engine work, by problems unblocked

Everything below is a judgment from the measurements; none was tried. "Unblocks" means the real bound would
complete inside about 40 GB and one working day.

1. **Memory per step and freeing memory: unblocks Euler 21 (and the original form) alone; is half of what 4 and 7
   need.** 21 needs about 4 x 10^8 steps and 118 GB at 297 B/step; the loop unwinds (depth 3.8 k at 8 M steps), so
   freeing concluded frames gives live depth only, a few tens of MB (design-iteration-2 §3.3, a guess). Lean slots
   alone (`Rc<Identifier>` and eight-byte pointers, design §3.2, estimated 3.5 to 4 times) would give about 30 GB:
   marginal. For 4 (54 GB) and 7 (105 GB) lean slots would make them fit (14 and 26 GB) once D3 and D1/D2 are gone;
   freeing does not help them (flat loops: no frame concludes until the end). 10, 12, 14 are not helped:
   5.7 TB, 2.5 to 4 TB and 20 TB divided by 4 is still far too much.
2. **D1 together with D2 (the unwind and the depth cap): unblocks Euler 7 only (with lean slots from item 1)**, and is
   the precondition for any flat loop to finish at all (the ladders for 7, 10, 12 are all bounded by it). D1 alone is
   a few lines in one function and would turn the 7 ladder from 73, 220, 844 s into about 5, 9, 13 s (a guess: steps times the 0.9 us of the forward phase). Alone it unblocks no real bound,
   because of the cap and the memory.
3. **D3 (found-by-reference sift): unblocks Euler 4 with lean slots (item 1).** Without it the run is not computable; with it,
   the per-step cost of the first 1 M steps (6 us, maybe lower: the 7 loop costs 0.9) would put the 1.6 x 10^8 steps at 3
   to 16 minutes.
4. **Fewer steps (program restructuring): the only thing that can unblock 10, 12 and 14.** 14 needs 520 steps per
   chain element (93.9 M steps for 2,919 starts, about 180 thousand chain elements); 10 needs 1.9 x 10^10 steps for
   a sieve that is not a sieve in a language with this step cost. A different algorithm per problem (a prime sieve over a
   fixed table, a divisor count by factors, a Collatz memo table) is a program-level change, not an engine change.
5. **Bignums: unblocks 16, 20, 25 (not measured here, nothing to measure).** Unchanged from the previous ranking.

By problems unblocked: item 1 gives 21 (1 certain), and with items 2 and 3 gives 4 and 7 (3 problems total);
items 2 and 3 alone give none; item 4 is the route for 10, 12, 14 (3 problems, a program-level job).

## J. Test state and what was NOT done

No Rust source and no `checked/`, `verified/` or `.claude` file was changed; no test was run here (this document
measures; the tree is the integrated branch whose results are in `docs/todo/climb/memo-results.md`). Not done:
Euler 16, 20, 25 (bignums; unchanged); 19, 1, 2, 3, 5, 6, 9, 15 (solved earlier; not re-run); any experiment that
changes the engine; the 20-minute box for the already-stalled 10 and 12 (see B); a larger step-cut series for Euler 4
(its 8 M cut already costs 369 s).

## K. Late rungs

(Euler 4, bound 170: filled in below when it finished.)

## L. How to re-run

```
cd docs/todo/euler-real3
bash run.sh p21.foo 100000000000 1200 30000000    # real bound, 20-minute box, 30 GB guard (the runner reads the
                                                  # binary at /yolo/target/foolish/foop-37-euler3/release/)
bash run.sh p14.foo 8000000 900 18000000           # an 8 M-step cut (run in a copy directory)
python3 -I ladder.py p07=1000,1250                 # ladder rungs (no memory guard: use rung.py for 14 and 21)
gdb -batch -x profile/sample.gdb --args foolish-cli run ...   # needs a build with symbols, SIGINT every second
```

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: third real-bound Euler measurement on the integrated branch (stepper, search costs, direct
path, chain memo): table, ladders, cuts, three pinned defects (D1 value-chain unwind, D2 path-depth stall, D3
found-by-reference sift), extrapolations and ranking.
