# The chain memo of the ancestral climb: results (2026-12-30)

Branch `claude/foop-37-memo-1346c51b`. Proof: [memo-proof.md](memo-proof.md) (all five soundness items hold; none
fails). Tests: `foolish-ubca2/src/fvm_storage/memo_tests.rs`. Code: `climb.rs` (`ClimbMemo`,
`ab_climb_memoized`), `search_dispatch.rs` (`climb_level`, `ab_search_by_pattern`).

## A. Correctness: no difference anywhere

* `cargo test --workspace --no-fail-fast`: 357 passed, 1 failed, and the one failure is `einmo_gate_verified`
  (excepted). `einmo_gate_checked` passes: no checked case moved. In test builds (debug assertions) EVERY
  memoized answer is compared with the plain walk (`ab_climb`, which never reads the memo), so the whole suite,
  einmo corpus included, ran under the shadow check with no divergence.
* Differential, memo ON against `FOOLISH_CLIMB=reference` (release binary, `timeout 20`, `ulimit -s unlimited`,
  `FOOLISH_STATS=1`): compared the exit code, the printed text, and `steps` and `slots` of the STATS line.

| Set (generator, seed) | Programs | Differences |
|---|---|---|
| `oracle/gen.py` 5001 (700 per family) | 12,600 | 0 |
| `oracle/gen.py` 7001 | 12,600 | 0 |
| `oracle2/gen.py` 5001 (round-2 families) | 11,009 | 0 |
| `oracle2/gen.py` 7001 | 10,983 | 0 |
| `deep/gen.py` 5001 | 2,757 | 0 |
| `deep/gen.py` 7001 | 2,758 | 0 |
| **Total** | **52,707** | **0** (no timeouts, no panics) |

* The same comparison on a debug-assertions binary (shadow check live inside the memo) over 369 programs sampled
  from `o5001`, `p7001`, `d5001`: 0 differences, no panic.
* Unit tests (7, `memo_tests`): the climb equals the walk from every brane-like node for every statement name
  and `^name$`, in three asking orders, for eleven programs, at every fifth step of a run; the decisive case (a
  nearer statement appended to a frame that already answered is not seen from before it, and is seen from a
  frame written after it); a name that missed and is defined later in an outer frame; a definition appended in
  a middle frame; and the cost test (second climb: 0 levels; one frame deeper: 1 level).
* `cargo fmt --check` clean; `cargo clippy --no-deps -D warnings -p foolish-ubca2 -p foolish-parser
  --all-targets` exits 0 (`/home/agent/diskreport/memo-clippy.txt`).

## B. Before and after (release build, one run each, `--max-steps 100000000000`, `ulimit -s unlimited`)

"Before" is `FOOLISH_CLIMB=reference`, which turns off BOTH the null-name direct path and the memo (the brief's
definition). "Direct only" is `FOOLISH_CLIMB=nomemo` (added: the direct path on, the memo off), i.e. the
integrated branch as it was; measured for the five programs where it matters. Climb iterations are the
`climb_branes` counter (ancestral branes visited). Two runs shared the machine (a ref lane and a memo lane at
once), so wall times carry some noise; steps and slots are exact.

| Program | Mode | Wall | Steps | Slots | Peak RSS | Climb iterations | Memo entries |
|---|---|---|---|---|---|---|---|
| count-down 1024 | before | 0.42 s | 94,508 | 60,555 | 30.7 MB | 1,056,803 | |
| | after | 0.13 s | 94,508 | 60,555 | 30.8 MB | 4,106 | 4,106 |
| count-down 4096 | before | 5.74 s | 377,132 | 241,803 | 113.8 MB | 16,810,019 | |
| | direct only | 3.74 s | same | same | 113.8 MB | 8,407,058 | |
| | after | 1.16 s | 377,132 | 241,803 | 115.2 MB | 16,394 | 16,394 |
| fibonacci 16 | before | 0.20 s | 303,578 | 194,864 | 90.7 MB | 86,802 | |
| | after | 0.20 s | 303,578 | 194,864 | 92.3 MB | 11,184 | 11,184 |
| Euler 1 below 1000 | before | 0.75 s | 217,188 | 141,072 | 67.6 MB | 1,848,932 | |
| | after | 0.20 s | 217,188 | 141,072 | 67.6 MB | 5,679 | 5,679 |
| Euler 3 | before | 2.94 s | 315,714 | 215,226 | 98.3 MB | 6,272,843 | |
| | direct only | 2.40 s | same | same | 98.3 MB | 4,095,721 | |
| | after | 0.61 s | 315,714 | 215,226 | 99.9 MB | 11,802 | 11,802 |
| Euler 7, n = 500 | before | 146.97 s | 3,050,157 | 2,065,006 | 924.7 MB | 304,497,197 | |
| | direct only | 85.47 s | same | same | 924.7 MB | 105,757,669 | |
| | after | 20.87 s | 3,050,157 | 2,065,006 | 932.4 MB | 139,191 | 139,191 |
| Euler 7, n = 700 | before | 440.11 s | 5,165,549 | 3,501,174 | 1,568.3 MB | 872,405,097 | |
| | after | 72.79 s | 5,165,549 | 3,501,174 | 1,582.1 MB | 236,467 | 236,467 |
| Euler 10 below 3000 | before | 114.35 s | 2,839,740 | 1,726,427 | 788.0 MB | 246,249,465 | |
| | direct only | 73.76 s | same | same | 788.1 MB | 62,663,408 | |
| | after | 17.09 s | 2,839,740 | 1,726,427 | 792.6 MB | 108,831 | 108,831 |
| Euler 12 at k = 60 | before | 245.59 s | 4,117,723 | 2,738,935 | 1,227.3 MB | 534,490,999 | |
| | direct only | 143.97 s | same | same | 1,230.4 MB | 182,152,755 | |
| | after | 35.96 s | 4,117,723 | 2,738,935 | 1,239.6 MB | 201,076 | 201,076 |

Reading it:

* Steps and slots are identical in every row. The printed output (`*.out`) of memo and reference is
  byte-identical for all nine programs (and nomemo for the five measured).
* Climb iterations fall by three to four orders of magnitude (Euler 7 n = 500: 304 M to 139 k; against direct
  only, 105.8 M to 139 k). Each iteration count is now about the number of memo entries, as the design expected:
  one fill per (frame, name), plus a few levels per new frame.
* Wall time against "before": 3.2x (count-down 1024), 5.0x (4096), 3.7x (Euler 1), 4.8x (Euler 3), 7.0x
  (Euler 7 n = 500), 6.0x (n = 700), 6.7x (Euler 10), 6.8x (Euler 12 k = 60); fibonacci 16 is unchanged (0.20 s:
  its cost is not the climb). Against direct only the memo alone gives 4.1x (Euler 7), 4.3x (Euler 10), 4.0x
  (Euler 12), 3.2x (count-down 4096), 3.9x (Euler 3). The brief's guess of 5 to 7 times per step is borne out
  against `reference`.
* Memory grows by the memo only: +1.4 MB (count-down 4096, 16,394 entries), +7.7 MB (Euler 7 n = 500, 139,191),
  +13.9 MB (n = 700, 236,467), +4.6 MB (Euler 10, 108,831), +12.3 MB (Euler 12, 201,076): about 55 to 60 bytes
  per entry (a `HashMap` slot of `u32 -> Option<FirPointer>`), 0.5 to 1 percent of peak RSS. Not yet under GC:
  entries live in a side table keyed by slot index, so a collector must drop a frame's entries when it frees
  the slot (design-iteration-2 §4.3 proposed storing them in the slot; the side table was the smaller change).

## C. What this does and does not show

* It shows the memo returns, from every frame and name tried, what the walk returns, and does not change what
  runs (steps, slots, text). It is the same function reused, not a skipped parent (memo-proof.md).
* It does not remove the ceiling of the long Euler runs (memory and step count, `euler-real2/results.md` F): the
  steps are the same. The per-step climb cost is now flat in depth, so those runs are limited by steps and
  arena memory, not by the climb.
* Regular-expression patterns, and any level whose statement is not in a `Brane`/`ConcatHelper` list, still use
  the walk (none occurred: every memo entry stored was for a plain name; the shadow check never fired).
* One run per cell; two lanes shared the machine.

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: results of the chain memo (52,707-program differential, suite, before/after table).
