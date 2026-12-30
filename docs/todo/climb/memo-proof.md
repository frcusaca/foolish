# The chain memo of the ancestral climb: proof that it equals the walk (2026-12-29)

Branch `claude/foop-37-memo-1346c51b`. Design: `docs/todo/async-fvm/design-iteration-2.md` §4.3. Tests:
`foolish-ubca2/src/fvm_storage/memo_tests.rs`. The owner's ruling (design-iteration-1.md Q2): a descendent
brane always searches its IB and AB in order, skipping no parent. The memo skips none: it is the SAME
function, `query(c, N)`, evaluated once per (frame `c`, pattern `N`) and reused. This file proves that the
reuse returns what a fresh evaluation would, by reading the code.

**Verdict: all five items hold. Nothing fails.** Two defensive policies are added anyway (below, "Policy").

## The function

`ab_climb` (`search_dispatch.rs`) from brane `c`:

```
query(c, N):  st = get_my_statement(c); if st == c: None
              pb = home_brane(st)?                 (None if st is the root)
              idx = find_stmt_index(pb, st)
              if idx is Some and idx > 0 and scan(pb, positions 0..idx-1, N) hits S: Some(S)
              else if pb == c: None  else query(pb, N)
```

`scan` runs `contextful_search_scan_no_body_check` with `SearchPredicate::Name`, walking backward from
`idx-1`, so the hit is the NEAREST matching statement of the prefix. The returned NYES is `get_nyes(S)`,
read at return time (the memo stores only `S` and reads NYES live).

`query(c, N)` depends on exactly: (i) the parent links and node kinds on the chain from `c`; (ii) for each
level, `idx` = the first position of `st` in the list of `pb`, and the names of the statements at positions
`0..idx`; (iii) `matches_pattern`. The memo is valid iff (i)-(iii) never change after a query that stored.

## Item 1: `get_my_statement`, `home_brane` are fixed

* `get_my_statement` (`fvm_storage.rs` ~769) and `home_brane` (~745) read only `storage.parent(..)` and
  `is_statement` / `is_brane_like` (a `FirSpec` variant test).
* `parent` is written in exactly one place: `FVMStorage::allocate` (the `Slot { parent, .. }` literal,
  `fvm_storage.rs` ~673). `grep -n "slot.parent\|\.parent = "` finds no other write; the only other
  mention (`fvm_storage.rs` ~2738) reads it.
* A slot's `FirSpec` variant never changes: the only `&mut self.spec` accessors are `set_concat_rendering_aid`
  (inside `Concatenation`), `set_contexted` and `set_by_reference` (fields of `Search`/`Index`)
  (`fvm_storage.rs` 143-175). `is_brane_like` is `stmt_count().is_some()`, decided by the variant alone
  (`Brane | ConcatHelper | Concatenation`).
* There is no slot reuse (`generation` is always 0; `slots` is only ever `push`ed: `grep "slots\.\(push\|pop\|
  truncate\|swap\|clear\)"` finds the one `push` in `allocate`). `FVMStorage` is not `Clone`; nothing rolls
  back. So a (frame index) key never changes meaning.

HOLDS.

## Item 2: the scanned prefix `0..idx` of a frame never changes after a query that used it

`find_stmt_index` for `Brane | ConcatHelper` is `foolish_children(pb).iter().position(|&s| s == st)`: the
FIRST occurrence. The scan reads `foolish_children(pb)[0..idx]` (`BraneNavigator::new`, borrowed list for
those two kinds; `set_range(0, idx-1)`).

EVERY writer of a statement list (`Slot::foolish_children`, a field of `Slot`, not of `ProtoBrane`, so it
is reachable only through `self.slots[..]` in `fvm_storage.rs`; `grep -n "foolish_children" fvm_storage.rs
fvm_storage/*.rs`, filtered for mutation):

| # | Writer (file, function) | Operation | Effect on positions below a served `idx` |
|---|---|---|---|
| W1 | `fvm_storage.rs` `make_my_child` (and `create_child`, which calls it) | `push` | append: positions `< len` unchanged. |
| W2 | `fvm_storage.rs` `attach_shared_foolish_child` | `push` | append, same. Callers: `revive_at` (share-not-clone), `revive_as_written`; the tests' ladder. |
| W3 | `fvm_storage.rs` `revive_unstaying` | `truncate(written)` on `ufm`'s list | `ufm` is an `UnstayFoolish` node: not `Brane`/`ConcatHelper`/`Concatenation`, so it is never a `pb` and its list is never scanned (`home_brane` returns the first BRANE-LIKE parent; `find_stmt_index` and `BraneNavigator` read lists of those three kinds only). Also removes only what the same call appended. |
| W4 | `fvm_storage.rs` `revive_at`, the `ubc_children` loop | `pop` of the entry `create_child`/`attach_shared` appended a few lines earlier, on `new_ptr`'s list | `new_ptr` is the node `revive_at` allocated itself a few lines above (fresh; no query has ever started in it), and the append and the pop lie inside one `revive_at` call. No climb runs inside `revive_at` or its callees: the only callers of `ab_search_by_pattern` are `check_null_const_conflict` (a step), the search step (`search_dispatch.rs` ~1034) and the comparison step (`fvm_storage.rs` ~1433), and `revive_*` calls none of them (it uses `reference_of`, `carried_result_*`, which are sifts). So no memo entry can have read the transient entry. |
| W5 | construction: `Slot { foolish_children: Vec::new() }` in `allocate` | empty list at birth | a fresh slot has no served query. |

No other site writes a list: `grep` for `.truncate(`, `.pop()`, `.remove(`, `.insert(`, `.drain(`,
`.clear()`, `.retain(`, `mem::take`, `mem::replace`, `.swap` over `fvm_storage.rs` and `fvm_storage/*.rs`
(tests excluded) finds, on lists: only W3 and W4 (`stepper.rs` touches `step_path.entries`, `cause_log`,
which are not lists of statements; `compiler.rs:609` removes from a Rust `Vec` of AST nodes before any slot
exists). Concatenation joins write only through W1/W2: `populate_concat_helpers` (`search_dispatch.rs` ~567)
makes the helper with `make_orphan_child` (no list entry in `ptr`), appends clones into the helper's list
with `revive_constanic(.., helper, ..)` (W1/W2 on the helper's list, which is fresh), and pushes the helper
to `ptr`'s `ubc_children` (not a statement list).

Hence every list only ever grows at its tail between (and within) acts, and the single two removals (W3, W4)
undo an append made inside the same call, with no query in between. Therefore: for a list `L` and a position
`p`, once `L[p]` exists it is the same pointer forever. `idx` (the first occurrence of `st`) is therefore
also fixed once `st` is in the list: a later append cannot precede it. The scanned prefix `L[0..idx]` is
fixed from the moment `st` is first at `idx`.

One case where `st` is not yet in `pb`'s list when asked: none arises (a `Statement` is made only by
`create_child`, which lists it at once; `make_orphan_child` makes only `Nk`, `IndepInt`, `ConcatHelper`
and test operators). Defensive policy anyway: a level where `find_stmt_index` is `None` is never memoized
(nor any frame beneath it).

A nearer statement of the asked name appended later to `pb` lies at a position `>= len >= idx+1`
(since `st` was in the list when asked), outside the scanned range `0..idx`: a brane cannot see forward.
It is seen only by frames whose own statement sits after it, which are other slots with other keys. This is
the case `memo_tests::a_statement_appended_to_a_frame_that_already_answered_is_not_seen_from_before_it`
and its two siblings pin.

HOLDS.

## Item 3: names are fixed; the scan does not read NYES

* `FirSpec::Statement { identifier, .. }`: no setter touches `identifier` (the list of `&mut self.spec`
  accessors in item 1 is complete: `grep "&mut self.spec"` yields three). A copy makes a NEW slot.
* The scan is `contextful_search_scan_no_body_check` with `SearchPredicate::Name`; its
  `matches_no_body_check` reads only `as_stmt_identifier()` and `matches_pattern`; it never reads NYES, a
  body, or a halt. (`NkStop`/`Pending` come only from other predicates; for `Name` the outcome is
  `Approve` or `Reject`.) The caller reads `get_nyes(found)` live, as the walk does; the memo stores the
  pointer only.

HOLDS.

## Item 4: `matches_pattern` is pure

`matches_pattern(stmt_name, pattern)` (`search_engine.rs` ~69) is equality, then (if the pattern holds a
regex metacharacter) a regex whose compiled form is cached; the cache is speed only (it only increments
a counter and memoizes `Regex::new`). The memo is keyed by the exact PATTERN STRING, not by
`plain_name`, so `n` and `^n$` have separate entries and a statement literally named `^n$` (the equality
shortcut) cannot conflate them. Only patterns for which `plain_name` is `Some` use the memo (regex
patterns use the walk, as asked).

HOLDS.

## Item 5: can `pb` be a `Concatenation` or a `ConcatHelper` mid-join?

* `pb = home_brane(st)` is the PARENT of the statement `st` (the nearest brane-like ancestor, and the parent
  of a statement is set at allocation). Statements are allocated by `compiler.rs` (parent: the brane being
  built) and by `revive_at`/`revive_as_written` (parent: `new_ptr`, a clone of a `Brane`, or the `helper`
  of a join). No code allocates a `Statement` under a `Concatenation` (its `foolish_children` are its
  operands, branes or marks). So `pb` is a `Brane` or a `ConcatHelper`. A statement SHARED into another
  list (W2) keeps its old parent: its `pb` is still its first home (and `find_stmt_index` reads that list).
* A `ConcatHelper` is filled in `populate_concat_helpers` before it is pushed as a task; a climb that
  starts inside a clone's body runs only when the helper is stepped, after population. During population
  no climb runs (`apply_null_const_rule_to_merged_stmt` scans the explicit `already_merged` slice and calls
  `statement_value_for_comparison`; neither climbs). And even if one ran mid-join, the list is append-only
  (item 2), the clone `st` is listed before its body exists, and `idx` and the prefix would already be
  final.
* Policy, to make the claim robust rather than assumed: the memo records a level only if `pb` is a `Brane`
  or a `ConcatHelper` AND `idx` is `Some`. If any level of a climb fails that test, no frame at or beneath
  that level is stored (an answer for `c_i` depends on every level from `i` upward). A `Concatenation` as
  `pb` therefore falls back to the walk for the frames it affects. The debug shadow check would also catch
  it.

HOLDS (and the policy makes it not load-bearing).

## What the memo stores, and when an entry is valid

Entry `(c, N) -> Option<FirPointer>` is `query(c, N)`. A climb visits frames `c_0 .. c_k` and ends with an
answer `R` (a hit at some level, a structural end, or a memo hit at `c_k`). For every `c_i`, `query(c_i, N)`
is `R`, because each frame continues to its parent until the first hit. Entries are stored for the maximal
suffix `c_j .. c_k` whose levels all passed the policy. A hit at `c_j` returns `query(c_j, N)` exactly, by
items 1-4 at the time of storing and at the time of reading (they do not change in between).

## Defences

* `FOOLISH_CLIMB=reference` disables the memo (and the direct path), in any build.
* Debug builds (`cargo test`): every memoized answer is compared with the plain walk (`ab_climb`, which
  never reads a memo); a mismatch panics. The whole `cargo test` suite, einmo corpus included, runs under it.
* `memo_tests.rs`: every (brane-like start, name) pair of eleven programs, in three orders, at every fifth
  step of a run, and after appends to answered frames.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: verification of the five soundness items of the chain memo against the code.
