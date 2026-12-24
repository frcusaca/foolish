# Climb study: before and after (2026-12-24)

Release builds (LTO) of `foolish-cli`, `ulimit -s unlimited`, `run --max-steps 100000000000`, wall clock and
peak RSS from `/usr/bin/time`, 48 cores, one run each; Euler 7 and 10 ran together, the rest one at a time.
Before = commit `764dbb5a` (counters only, behaviour of the branch head `568043fe`); after = the direct path
(commit "step 2b"), same binary family (`FOOLISH_CLIMB=reference` gives the walk again). Programs:
`docs/todo/async-fvm/probes/{down,fib}.tpl`, `future_exercise_inputs/project_euler/1.foop37.foo` with
`{n = 999}`, `docs/todo/euler-real/p03.foo` (600851475143), `p07.foo` with `n = 500`, `p10.foo` with the
bound 3000.

| Program | Steps / slots (both) | Output md5 (both) | Time before | Time after | RSS before | RSS after | Climb iterations before | after |
|---|---|---|---|---|---|---|---|---|
| count-down 1024 | 94,508 / 90,285 | 67c27525... | 0.40 s | 0.28 s | 40.0 MB | 41.6 MB | 1,056,803 | 528,914 |
| fibonacci 16 | 303,578 / 287,466 | 3e48e10e... | 0.29 s | 0.25 s | 119.8 MB | 127.5 MB | 86,802 | 45,001 |
| Euler 1 below 1000 | 459,497 / 424,103 | 93d17d9c... | 2.96 s | 1.78 s | 173.7 MB | 184.4 MB | 2,687,722 | 510,864 |
| Euler 3 | 315,714 / 405,250 | 5e6ae8da... | 4.40 s | 3.86 s | 161.4 MB | 172.1 MB | 6,272,843 | 4,095,721 |
| Euler 7, n = 500 | 3,050,157 / 3,872,333 | 7c0e2f97... | 197.1 s | 95.5 s | 1.53 GB | 1.62 GB | 304,497,197 | 105,757,669 |
| Euler 10 below 3000 | 2,839,740 / 2,873,945 | a70c1460... | 159.1 s | 61.9 s | 1.16 GB | 1.23 GB | 246,249,465 | 62,663,408 |

Nothing timed out (the 10-minute box was not reached). Answers: Euler 1 233168, Euler 3 6857, Euler 7 3571,
Euler 10 593823, count-down 0, fibonacci 987 (the same as the Python reference in `euler-real/ref.txt`).
Steps, slots and output are identical before and after on every program; every null-characterized search
(100 %: 1,035; 3,203; 4,346; 2,962; 28,206; 32,936) took the direct path.

Memory: +16 to 20 bytes per slot for the climb links (five `u32`), about +5 to 6 % peak RSS.

Tests: `cargo test --workspace --no-fail-fast`: 300 passed, 1 failed: `einmo_gate_verified` (red for cases awaiting
the human, as before). `einmo_gate_checked` passes with the debug shadow check live (every direct answer
compared with the walk): no checked case changed, nothing promoted, `verified/` untouched. `cargo fmt --check`
clean; `cargo clippy --no-deps -D warnings -p foolish-ubca2 --all-targets` clean.

## What remains the dominant cost

Class (b), a name found far up the stack (a late-bound `n`, `rows`, `down`): Euler 7, 105.8 M climb
iterations for 224,024 searches (472 levels each); Euler 10, 62.7 M for 197,519; Euler 3, 4.1 M; count-down
1024, 0.53 M. The walk visits every ancestral brane and scans each for the name (`pattern_matches`
dominates). A memo of misses would skip 68 to 99 % of those scans (see README §C) but none of the visits,
and none of the skipped scans lie in a constanic brane. Skipping the visits needs the language ruling Q2.
Beyond the climb: the `Index` acts (`&#1`), copying (4.8 M nodes in Euler 7) and memory (nothing is freed).

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: before and after table of the direct climb path, test status, what remains.
