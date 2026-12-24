# S2 results: removing the search costs (2026-12-24)

Stage S2 of `design-iteration-1.md` §D5, on branch `claude/foop-37-cost-1346c51b` (from the FOOP-37 head
`c0ab4e5b`). No behaviour change: every checked einmo case is byte-identical (`einmo_gate_checked` passes, nothing
promoted), steps and slots are identical before and after on every acceptance program, outputs are byte-identical
(md5 of the printed result). `einmo_gate_verified` is red exactly as before (cases awaiting the human).

## Causes, and the fix of each

| # | Cost | Where | Fix | Commit |
|---|---|---|---|---|
| 1 | One `Regex::new` per candidate that is not identical to the pattern: 13.4 M compilations, 112 s of 119 s in Euler 1 below 1000 | `matches_pattern`, `search_engine.rs` | A pattern with none of `\ . + * ? ( ) \| [ ] { } ^ $` is a plain name and matches only itself, which the equality test already settles. Any other pattern is compiled once per thread into a cache (at most 512 entries, emptied when full; invalid patterns cached as invalid). The candidate's name is borrowed, no longer copied per candidate. | `7ae1f433` |
| 2 | Euler 2: 4.6 s of 4.8 s in `found_by_reference`, and **not** in `settle_a_read_of_itself`'s ring walk as first diagnosed (the ring ran 32 times): in `reads_by_reference`, which asks `sift_holds_unresolved_relative_index` twice per find. That sift walked the found statement's body with no visited set; nodes a search to reference holds are shared, so it took 726 M visits for 66 K distinct nodes (254 calls). | `search_dispatch.rs` | A visited set: each node is asked once. The question asked of a node does not depend on the path to it, so the answer is the same. | `58b58af9` |
| 3 | Per level of every ancestral climb: a `Vec` copy of the whole parent brane (`BraneNavigator::new`), a name-predicate `String` copy, a linear `find_stmt_index` through `stmt_at` | `search_engine.rs`, `search_dispatch.rs`, `fvm_storage.rs` | `BraneNavigator` borrows the statement list of a `Brane`/`ConcatHelper` (a `Cow`; a `Concatenation` still gathers its own), `find_stmt_index` reads that list directly for the same two kinds, the climb builds its predicate once. | `722cd960` |
| 4 | `settle_a_read_of_itself` first asks `is_at_or_beneath(ptr, stmt)`: a parent walk to the root whenever the answer is no (nearly always). 21 M iterations in count-down 1024, 580 ms of 1.05 s; 92 M iterations, 2.6 s of 6.3 s, in Euler 1 below 1000. | `fvm_storage.rs` | Parents never change after a slot is made, so each slot records its `depth` and a skew-binary jump pointer, set in `allocate`; the question climbs to the ancestor's depth by jumps, O(log depth). Proven the same for every pair of nodes (test below). | `7f28d0ae` |

Not done, with the reason. A per-brane name index: after fixes 1 to 4 the climb is what is left (see "What
remains"), but an index does not by itself stop the climb (it is one step per ancestral brane, a thousand
branes deep in count-down 1024), so it is not "small and provably equivalent"; it needs the design question Q2
(the shadowing rule, or a memo of ancestral misses). The per-link `is_at_or_beneath` of the ring walk is
subsumed by fix 4 (each link is now O(log depth)); the ring itself ran 32 times in Euler 2 and once in count-down
1024, so it was not a cost.

## Tests (written first, each passing on the old code before the change)

- `search_engine::matches_pattern_tests` (16): plain names, prefix/suffix not matching, case and spaces,
  characterized names (`'True`), unicode names including `ˍ` (U+02CD), `-#&~` literal, regex anchoring, the
  `^a|b$` alternation quirk, metacharacters used literally when the name equals the pattern, escaped
  metacharacters, unanchored `^`/`$` patterns, a newline in a name, the empty pattern, invalid regexes, repeated
  and interleaved patterns, 3000 distinct patterns (far past the cache bound).
- `search_dispatch::sift_tests` (5): no unresolved index, one at the foot of shared nodes, an anchored index is
  not relative, a nested brane is not entered, and a 200-rung ladder (2^200 paths) that must finish at once: this
  one hangs on the old code (killed by a 20 s timeout), the other four pass on both.
- `tests::brane_navigator_agrees_with_stmt_at_on_every_brane_like_node`: forward, backward and every
  `set_range` on every brane-like node of four programs, concatenations included. It pins an existing quirk:
  a forward scan honours only `start`, a backward scan only `end`.
- `tests::find_stmt_index_is_the_first_position_stmt_at_yields_the_statement`: every node against every node.
- `tests::is_at_or_beneath_agrees_with_walking_the_parent_chain`: all pairs of nodes of three programs (over
  10,000 pairs) and a 5000-deep chain with side leaves.

## Measurements

Release builds (LTO), one run each, wall clock and peak RSS from `/usr/bin/time -f '%es %MKB'`, 48-core machine.
Programs: `docs/todo/async-fvm/probes/{down,fib}.tpl` with the number substituted (`NNN`);
`future_exercise_inputs/project_euler/1.foop37.foo` with `{n = 9}` replaced by `{n = 99}` / `{n = 999}`;
`e2_small.foo` with `b, 100, 'gt` replaced by `b, 4000000, 'gt`.

Two trees are measured, because this branch still has the old root-descent stepper (quadratic in depth), which
hides most of what S2 saves:

- **A. this branch**, before = `c0ab4e5b`, after = HEAD. The caps were lifted by a local, uncommitted edit
  (`MAX_STEPS` in `stepping.rs` and `MAX_DEPTH` in `fvm_storage.rs` set to 1_000_000_000) and the run used
  `ulimit -s unlimited`; the program is run with `foolish-cli run PROGRAM`. The steps/slots line comes from a
  local, uncommitted `eprintln!` at the end of `step_to_constanic`. None of this is in the commits.
- **B. S2 on top of the stepper branch** (`claude/foop-37-stepper-1346c51b` at `0f1f81e7`), in a scratch
  worktree `foop-37-cost-merged` (branch `claude/foop-37-cost-merged-1346c51b`: the stepper head plus these
  commits cherry-picked, one trivial conflict in `matches_pattern` and one in `allocate`; not a deliverable, and
  this branch does not depend on it). Command: `foolish-cli run --max-steps 100000000 PROGRAM`, default stack.
  This is what the code will cost once both are merged.

Steps and slots (identical before and after, in A and B): count-down 256 23,852 / 22,701; count-down 1024
94,508 / 90,285; fibonacci 16 303,578 / 287,466; Euler 1 below 100 46,337 / 42,563; Euler 1 below 1000 459,497 /
424,103; Euler 2 9,063 / 5,358. Printed results identical by md5 in every case (the big ones also in the runs
that overlapped each other).

| Program | Result | A before | A after | B before (stepper only) | B after (stepper + S2) |
|---|---|---|---|---|---|
| count-down 256 | 0 | 2.01 s | 1.31 s | 0.65 s | **0.03 s** |
| count-down 1024 | 0 | 40.5 s (note 1) | 23.6 s | 9.56 s | **0.42 s** |
| fibonacci 16 | 987 | 2.32 s | 1.13 s | 1.38 s | **0.25 s** |
| Euler 1 below 100 | 2318 | 2.25 s | 1.10 s | 1.19 s | **0.06 s** |
| Euler 1 below 1000 | 233168 | 277.6 s (note 1) | 139.9 s | 137.2 s (note 1) | **2.98 s** |
| Euler 2 (4000000) | 4613732 | 4.82 s | 0.06 s | 6.15 s | **0.01 s** |

Note 1: these runs overlapped other long runs (all measured binaries at once, and the unit-test suite for part of
it), so they are rougher than the others, which ran one at a time; the order of magnitude is what they show.
RSS is unchanged everywhere (count-down 1024 38 to 40 MB, fibonacci 16 117 MB, Euler 1 below 1000 163 to 172 MB);
the depth and jump fields add a few words to a slot of about 385 bytes.

Compilations (counter): count-down 1024 1,066,078 to 6; Euler 1 below 1000 13,409,874 to 9; Euler 2 17,109 to 13.

In B, the steps of the search work after the intermediate commit (before fix 4) were count-down 1024 1.05 s and
Euler 1 below 1000 6.2 s: fix 4 alone took them to 0.42 s and 2.98 s.

## What remains the hot spot

By `FOOLISH_STATS=acts` on tree B after S2 (Euler 1 below 1000, 3.0 s: `Search` 1.36 s, `Index` 0.77 s,
`Comparison` 0.58 s; count-down 1024, 0.42 s: `Comparison` 0.14 s, `Search` 0.18 s): **the ancestral climb
itself.** Every comparison climbs to the system brane for `'True`/`'False` and `'eq`, and a late-bound `n`
climbs the call stack, one step per ancestral brane (1,056,803 climb iterations for count-down 1024, 2.7 M for
Euler 1 below 1000), so recursion is still superlinear: count-down 256 to 1024 is 4x the steps and 14x the time
(0.03 s to 0.42 s). The `Index` acts (`&#1` after `~key=...`) pay `find_stmt_index` and a navigator per act, and are
the next largest. Both want the design question Q2 (a shadowing rule or a memo of ancestral misses, safe because
names in a brane's statements before a position never change), not another constant-factor fix. Memory
(nothing is freed; fibonacci 16 117 MB) is untouched.

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: results of stage S2 (search costs), measured, with the fix of each cost and what remains.
