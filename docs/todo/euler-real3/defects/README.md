# Defects pinned by the third Euler measurement

Three engine findings, each with a small program. Run each with `ulimit -s unlimited` and the release
`foolish-cli run --max-steps N file.foo`, `FOOLISH_STATS=1`. None is a wrong answer: each is a cost or a limit.
Evidence and the profile samples are in `../results.md` and `../profile/`. No Rust source was changed.

| File | What it shows | Expected | Seen |
|---|---|---|---|
| `value_chain_unwind_quadratic.foo` | A flat loop (count-down, 20,000 calls) pays per statement, while it unwinds, a cost proportional to the number of frames already concluded: `FirPointer::value` follows a chain of settled results recursively, and `check_recoordinated_null_const_conflict` (`search_dispatch.rs:398`) calls it for EVERY concluding statement. | linear in n: about 1.8 M steps at the 2 to 3 us per step of the first phase, about 5 s | 23.7 s (12.9 us/step); n = 40,000 takes 99.9 s (4.2 times for twice n), `got = 0` is right |
| `path_depth_cap_stall.foo` | `stepper::MAX_PATH_DEPTH` = 1,000,000: when the stored path would exceed it, `resolve` returns `None` and EVERY later step does nothing, silently, until the step budget ends. Count-down 250,000 reaches depth 1,000,000 at about step 24 M. | the answer 0, or a loud error naming the depth limit | `--max-steps 60000000`: 13 s, "step budget exhausted", slots stop growing at 11.6 M (every step after the cap is a no-op). Without a budget the run spins until `--max-steps` |
| `found_by_reference_sift_grows.foo` | Euler 4 at bound 99: `found_by_reference` runs `settle_a_read_of_itself_memo` (the ring walk) and `sift_holds_unresolved_relative_index` (a walk of everything the found statement's body holds, shared nodes included) on every find, and what a statement holds grows with the iterations (`best = nbest` through shared bodies). | per-step cost flat: 1.4 M steps at about 3 us, 4 s | 37.6 s (26.7 us/step); bound 60 is 5.7 us/step; the same program at 8 M steps (real bound) averages 46 us/step |

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: three pinned engine findings (value chain, path depth cap, found-by-reference sift).
