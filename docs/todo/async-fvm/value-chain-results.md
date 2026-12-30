# Value chain unwind and the path-depth alarm: measurements

Branch `claude/foop-37-unwind-1346c51b`, from `22dd3efd`. Release `foolish-cli`, `ulimit -s unlimited` (except
where stated), `run --max-steps 100000000000`, `FOOLISH_STATS=1`. The argument for the cache is
[value-chain-proof.md](value-chain-proof.md). "Before" is the build of `22dd3efd`, "after" this branch.

## Before and after (identical printed text, steps and slots in every row)

| Program | Steps | Slots | Before | After |
|---|---|---|---|---|
| `value_chain_unwind_quadratic.foo` (count-down 20 000) | 1 840 300 | 1 180 139 | 23.91 s | 1.32 s |
| count-down 4096 | 377 132 | 241 803 | 1.18 s | 0.25 s |
| Euler 7 at n = 1000 | 8 970 629 | 6 086 394 | 243.93 s | 8.62 s |
| Euler 7 n = 1000, cut at 1 M steps | 1 000 000 | 716 546 | 0.82 s | 0.85 s |
| cut at 4 M steps | 4 000 000 | 2 878 028 | 3.49 s | 3.55 s |
| cut at 8 M steps | 8 000 000 | 5 764 356 | 7.53 s | 7.58 s |
| Euler 1 | 217 188 | 141 072 | 0.19 s | 0.19 s |
| Euler 3 | 315 714 | 215 226 | 0.63 s | 0.41 s |
| Euler 19 | 680 727 | 356 280 | 5.97 s | 6.09 s |

Per step at the cuts: 0.82, 0.87, 0.94 us before and 0.85, 0.89, 0.95 us after (process start included), so
the early phase is unchanged (the cache costs about 3 percent there) and the unwinding, which cost 213 s for
the last 0.97 M steps before, now costs the same per step as the rest. Peak memory rose about 3 percent
(three cells per slot). Writes to a frozen slot (`chain_bumps` in the `STATS` line): 0 in every run above, so
no shortcut was ever retired.

## Native stack

Count-down 80 000 at the DEFAULT 8 MB stack finishes (`got = 0`, 7 360 300 steps). The recursion overflowed
at about 52 000 (`docs/todo/deep/README.md` d2). `FirCursor::as_i64` is iterative too.

## Differential against the build before (oracle, oracle2, deep generators)

37 612 programs, `timeout 20`, default budget: oracle seed 5001 (10 800, 600 per family), oracle2 seed 5001
(10 112), oracle seed 7001 (7 200), oracle2 seed 7001 (6 742), deep seed 7001 (2 758). Compared per program:
exit code, whole printed text, stderr apart from the stats lines, steps and slots. **0 differences, 0
timeouts.** (`docs/todo/oracle/gen.py SEED COUNT DIR`, `oracle2/gen.py`, `deep/gen.py SEED DIR`; the
comparison script was a scratch file.)

## The path-depth alarm

`path_depth_cap_stall.foo` (count-down 250 000): before, the run spun at 100 percent CPU after the cap until
the budget; after, it ends in 11.55 s at step 16 000 019 with the banner `!! This Foolish program did not
complete stepping: it nests too deeply !!` above the printed brane and `ALARM: evaluation nested too deeply`
on stderr. (The cap is reached at 16 M steps here, not 24 or 34 M: those figures were estimates.) No number is
printed, as for the step budget.

## `found_by_reference_sift_grows` (not touched)

Not run here. From the profile of the third Euler measurement, and unchanged by this work: the time goes to
`found_by_reference`'s two walks (`settle_a_read_of_itself_memo` and `sift_holds_unresolved_relative_index`)
which touch everything a found statement's body holds, shared nodes included, so a statement that has grown
through `best = nbest` costs more on every find.

## Last Updated

**Date**: 2026-12-31
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: before/after table, stack check, differential result and the nesting alarm run.
