# The ancestral name climb: study, proof, and the one result-preserving change (2026-12-24)

Branch `claude/foop-37-climb-1346c51b` (the FOOP-37 work branch with the resumable stepper, the S2 search-cost
fixes and the NK-loop fix). Numbers are in [results.md](results.md). Code: `foolish-ubca2/src/fvm_storage/climb.rs`
(new), `search_dispatch.rs` (`ab_search_by_pattern`, `ab_climb`), tests `fvm_storage/climb_tests.rs`.

## A. What is measured (shares of climb iterations)

`FOOLISH_STATS=1` prints a `CLIMB` line: searches and climb iterations (one iteration = one ancestral brane
visited) for (a) null-characterized names, (b) other names found in an ancestor, (c) names that miss everywhere.
A written search stores its pattern anchored (`^'True$`); the class reads the name through
`search_engine::plain_name`. Shares by iterations, before the change:

| Program | (a) null | (b) found | (c) miss |
|---|---|---|---|
| count-down 256 | 49.9 % | 50.1 % | 0.04 % |
| count-down 1024 | 49.9 % | 50.0 % | 0.00 % |
| fibonacci 16 | 48.2 % | 51.8 % | 0.03 % |
| Euler 1 below 1000 | 80.1 % | 18.8 % | 0.00 % |
| Euler 3 (600851475143) | 34.7 % | 65.3 % | 0.00 % |
| Euler 7 n = 500 | 65.2 % | 34.8 % | 0.00 % |
| Euler 10 below 3000 | 74.6 % | 25.4 % | 0.00 % |

Misses (c) are negligible everywhere: the climb cost is hits that are far away. A null-characterized search
climbs, on average, to the system brane: 510 levels in count-down 1024.

## B. Must a null-characterized name resolve to the system statement? No, and what is true instead

The brief's premise: "null-characterized names cannot be shadowed (FOOP-33 §4), so a search for one must
resolve to the system brane's statement (or be NK/unsteppable)". Read against the code and tested
(`climb_tests.rs`), the premise is **false as stated, true in a weaker form**:

1. `check_null_const_conflict` (route 1) refuses a later same-name statement only when its value is not
   `Equal` to the earlier one's. A statement that restates the name with an equal value (`'True = 'True`) is
   permitted, and the climb then finds the NEAREST statement of that name, the restatement
   (`a_restatement_of_a_system_name_is_found_before_the_system_statement`). A conflicting redefinition
   halts its brane, but the statement stays where it was written, so a climb from beneath it also finds that
   statement and not the system's (`a_conflicting_redefinition_is_still_the_nearest_statement_of_its_name`).
   What FOOP-33 §4 fixes is the VALUE a name has in a context, not WHICH statement holds it.
2. A user may introduce any null name (`'K = 3`), in any brane, and a called function's joined brane holds
   copies; each copy is a separate `Statement` node.
3. `True` without the apostrophe is a different name: it neither shadows nor is found
   (`a_user_name_without_the_apostrophe_is_a_different_name`).

So "skip every frame, return the system statement" is NOT result-preserving in general. What is preserved is
this: **a name with exactly one `Statement` node in the arena is found, if at all, at that node.** The
climb's answer for such a name is a function of the climb chain and of the brane lists, not of what the
intermediate frames contain. Programs that never write an apostrophe name (every Euler and probe program)
have exactly one node for each of `'True`, `'False`, `'lt`, `'gt`, `'le`, `'ge`, `'eq`: the system's.

### Proof sketch (the direct path, `FVMStorage::climb_direct`)

Let `P` be a pattern whose plain name `n` (`search_engine::plain_name`: `n` or `^n$`, `n` free of regex
metacharacters) starts with an apostrophe. Facts, each read from the code:

* **F1 (matching).** The scan's predicate `SearchPredicate::Name` accepts a candidate iff it is a `Statement`
  and `matches_pattern(searchable_name, P)`. For plain `n` that is `searchable_name == n`, except that
  `matches_pattern` first tests `stmt_name == pattern`, which could match a statement literally named `^n$`.
  No identifier holds `^` or `$`; the registry still records whether one was ever allocated and the direct path
  stands down if so (`odd_names`).
* **F2 (names are fixed).** A node's `FirSpec` variant never changes after allocation (the only `&mut spec`
  setters touch fields inside `Concatenation`, `Search`, `Index`), and a `Statement`'s identifier is never
  written. Every `Statement` is made by `allocate`, which records its name (`NullDefs::note_allocated`). If the
  registry has no entry for `n`, no node ever matched: the climb misses.
* **F3 (one node).** If the registry says exactly one `Statement` carries `n` (count 1; copies and clones count),
  then the climb can only return that node `s`, or nothing.
* **F4 (where `s` can be seen).** A level scans the statement list of `parent_brane` (`BraneNavigator`: for
  `Brane`/`ConcatHelper` exactly `foolish_children`). Pointers enter a `foolish_children` list only through
  `make_my_child` and `attach_shared_foolish_child`; both record `parent` as a holder of `s`
  (`note_listed`). Lists lose entries only by `truncate` (copies, `revive_unstaying`) and `pop` (a clone just
  pushed): the holder set is a superset of the lists that hold `s` now. If any holder is not a `Brane` or
  `ConcatHelper` (a `Concatenation` gathers its helpers' lists), the direct path declines.
* **F5 (the chain).** `ab_climb`'s step from `c` is: `st = get_my_statement(c)`; if `st == c` or `st` is the
  root, stop; else `parent_brane = home_brane(st)`. It reads only parent links and node kinds, both fixed at
  allocation. So the step is recorded per slot (`ClimbLinks`), the chains form a forest, and a level
  ancestor query (skew-binary jump pointers, as `is_at_or_beneath`) answers "is holder `B` a level of the
  climb from `start`, and from which node `c` is it entered". The loop's `parent_brane == current_brane` exit
  cannot fire (`home_brane(st)` is strictly above `st`, which is at or above `current`), and `stmt == current`
  and `home_brane(st)?` are exactly the chain's ends.
* **F6 (the scan at a level).** At the level entered from `c` (`B = climb_parent(c)`, entry statement
  `st = stmt_up(c)`), the loop scans positions `0 ..= idx-1` of `B` where `idx = find_stmt_index(B, st)`,
  and only if that is `Some` and `idx > 0`. It finds `s` iff `s`'s first position in `B` is below `idx`. The
  direct path evaluates exactly this, with the same `find_stmt_index`, on the live lists.

So the climb returns `(s, nyes(s))` iff some holder passes the F6 test, and nothing otherwise; the direct path
returns the same pair (the NYES read at query time, as the loop reads it), with no side effect to reproduce:
the climb mutates nothing (the contexted-search position and the result pair are made by the caller from the
returned statement, unchanged). Beneath SF/SFF/UFM, in a called function's joined brane, with `@`, with a user
brane that defines `True`/`eq` without the apostrophe, and for restatements (count 2: the path declines and the
walk runs) the tests in `climb_tests.rs` pin the walk's answer and assert the direct answer equal over every
(brane-like node, name) pair of twelve programs.

**Shadow check.** In debug builds (`debug-assertions`, so `cargo test`) every direct answer is compared with
the walk's, over the whole suite including `einmo_gate_checked`: no divergence. `FOOLISH_CLIMB=reference`
turns the direct path off in any build, for measuring.

## C. Other names (b, c): a memo of ancestral misses, measured and not built

`FOOLISH_STATS=memo` simulates a memo keyed by (brane, pattern) holding the longest prefix a scan missed on.
It changes no result. With the direct path on (so only classes b and c), the share of scans the memo would
skip: count-down 1024 99.0 %, fibonacci 16 68.1 %, Euler 1 below 1000 97.6 %, Euler 3 99.4 %. In every program
**0** of the skipped levels were in a constanic brane: the frames a late-bound `n` climbs are the live call
stack, which is BRANING. A memo valid only "while the brane is constanic" saves nothing here.

When would a miss memo be sound? A scan of `B`'s positions `0 ..= idx-1` for `P` that missed misses again iff
those positions hold the same statements with the same names. Names are fixed (F2). The positions change only
if the list is truncated or reordered below `idx`: `foolish_children` is pushed to (`make_my_child`,
`attach_shared_foolish_child`), and truncated or popped only on the tail a copy has just appended
(`revive_unstaying`, `revive_at`'s `ubc` pop). Concatenations gather their helpers' lists, and a helper is
filled once (`helpers_populated`) unless a copy resets the join. An unsteppable halt records a cause on the
brane and leaves the list alone. So the sufficient condition, by reading, is: **no push or truncate below
position `idx`**, which holds for every list once the brane is constanic, and holds for a still-stepping brane
only if its prefix before the entry statement is never rewritten, which I did not prove for the truncating
sites. The measurement says that 100 % of the useful hits are in the second case.

Two further limits. The memo saves the SCANS (the `pattern_matches` work), not the walk: the loop still
visits every ancestral brane, so it stays O(depth) per search. And the walk is what Q2 is about.

**Q2 (design-iteration-1.md D7) still decides whether frames may be skipped.** "Is resolving a late-bound
name through the caller's frames a language feature a collector must preserve? If so ... or is the shadowing
rule R3 wanted?" The direct path skips frames only because, for a name with one statement, no frame but its
holders can matter: it never decides which frame wins between several definitions. A late-bound `n` has
thousands of statements (one per call), the nearest wins, and a skip rule for it (resolve only in the
defining or calling frame, R3) changes WHICH statement a search finds in programs that rely on the caller's
frames (`q1`). That is a language ruling, not an optimisation, so (b) is left walking.

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: shares of the ancestral climb by name class, the soundness argument and limits of
the direct path for null-characterized names, and the condition under which a miss memo would be sound.
