# Sibling functions (d1) and `@` over a relocatable snippet (d2)

Branch `claude/foop-37-sibling-1346c51b`, from `bc9fdbc5`. Pins: `docs/todo/problems3/defects/d1_*.foo`, `d2_*.foo`.

## d1 — not a hang, not a sibling interaction: a cost that doubles with each level of nesting

The brief's hypotheses ((a) `is_a_copy_made_for_a_read_of`, (b) the nested-call exemption) are both **wrong**:
switching either off changes nothing (no `@` is written, so `has_references` is false and the §19 rules
never run). The program does settle; it needs about 10 240 steps and the limit is 9 999.

**Cost per function, measured** (steps to settle, `step` calls on the program root; `min2` of `'cond` rows):

| Body of `f` (names `w`, `h` NOT defined) | steps | slots before fix | slots after fix |
|---|---|---|---|
| one call, literal arguments | 346 | 163 | 161 |
| one call, free `b` | 559 | 381 | 264 |
| nested, literals | 503 | 255 | 251 |
| nested, inner `b` free | 3 616 | 16 172 | 3 605 |
| nested, outer `b` free | 716 | 473 | 354 |
| nested, both free (the d1 body) | 5 215 | 27 252 | 5 630 |
| nested, both free, names defined BEFORE `f` | 541 | 269 | 265 |
| 3 deep, both free | 65 770 | 2 076 264 | 132 099 |

`f` alone is 5 215 steps, `f g` 10 236, `f g k` 15 257: additive per sibling. Calling `f` or not changes
nothing (the body is stepped in place where it is written). The earlier "contrasts that work" are all
threshold effects: `g` with one free name is about 3 600 steps, and two of those fit.

Same on the earlier work-branch commit `c77b213b` (before the review repairs): d1 alarms there too. So this is
neither a regression of the self-mention nor of the nested-call repairs.

### Cause

1. **Cost (not fixed; by the design of §7/§19).** The inner call waits (WOCONSTANIC) on the free `w`. The
   outer join copies the argument brane, and the outer body reads `a` twice (`key = {a, b, 'lt}$` and
   `value = a`). Each read of the statement `a` takes a copy of a waiting body; a waiting call rescans when
   copied (§7: "a copy that resets a concatenation does not carry its join"), so it evaluates the whole inner
   call again. Per level that is two or three fresh evaluations of what is below: exponential in the depth
   while the argument waits. With the names defined first the inner call concludes, a concluded value is
   shared, and the cost is flat (541 steps). Removing it needs a memo of a waiting call's evaluation, a
   design change beyond this defect.
2. **Memory (a real defect, fixed).** `revive_at` (`foolish-ubca2/src/fvm_storage.rs`) copied a waiting
   search's result twice. A search keeps the copy it took in BOTH its written children and its result
   children (one node, listed twice); the copy walked the two lists independently and made two distinct
   nodes, each of which doubled again when it was next copied. Steps are unchanged, but the arena is
   2 to 15 times smaller (table above): 3 deep went from 2 million slots to 132 thousand.

### Fix

`revive_at` remembers what each written child became and, when a result child is that same node, pushes the
copy it already made instead of copying again. The copy then has the shape of the original. Unit test
`a_waiting_search_is_copied_with_its_result_once` (81 852 slots without the fix, under 12 000 with it).

### What the pinned d1 needs

Define the names before the functions (y01), or accept the cost: each function with undefined free names in
a nested call costs about 5 200 steps. `d1_*.foo` stays as written (it still alarms: 10 236 steps against
9 999); it is a cost pin now, not a hang. Case `foop/37/y01_sibling_functions_with_nested_calls` (names
defined before, plus one function whose names the call supplies) pins the working shape; unit test
`sibling_functions_with_nested_calls_settle_when_their_names_are_defined`.

## d2 — by design under §18/§19; whether it should say so is for the owner (code unchanged)

Observed by experiment (quoted bodies, `f = {r = <<...>>}`, call `({x = 1} f)$`; the rows are
`{{key = {x, 1, 'le}$; value = 10; key = 'True; value = 0}, 'cond}$`):

| `@` placed on | result |
|---|---|
| nothing | 10 |
| `x` | 10 |
| `'le` | **0** (wrong-looking: the first row's key does not conclude, so the `'True` row is taken) |
| `'cond` | waits for good |
| the whole group (`@{...}$`, d2 as written; `@<<...>>` is the same program) | waits for good |

### Spec reading

* §18 item 1: the compiler sets the by-reference flag on EVERY unanchored search beneath an `@`, at any depth.
  So `@{...,'cond}$` reads `'cond` and `'le` by reference, not only `x`.
* §18 mechanism and item 4: a search with the flag takes no copy; it holds the found statement's own body.
  `'cond`'s body counts `#-1` from `'cond`'s own line; shared, it never relocates to the call.
* §19 table, last row: a copy keeps the statement it was bound to and "waits on what the original was bound
  to". §18a: the relocatable snippet is read by COPY (that is what the unmarked form does).
  The wait is therefore specified, and silent because a waiting node is not an alarm.

Pinned by `an_at_over_a_relocatable_snippet_reads_it_by_reference_and_waits` (asserts only "not concluded",
and the quoted form's 10).

### Two readings, for the owner (nothing changed)

1. **By design, document it.** `@` is for names that are looked up; do not put it over `'le`, `'cond` or any
   `<<#-N ...>>` snippet. The fix is documentation (this file; FOOP-37 §26 could say so).
2. **A by-reference read of a statement that is only a positional snippet should settle NK** with a reason,
   as §19b settles a statement that reads itself: "the same statement stands in the same place in every copy,
   so no recoordination can give it a value". Not cheap or safe to do here: the same wait is correct for
   `@a` with `a = fancy` defined later (§19 example), and telling a positional snippet from that needs a new
   rule in `reads_by_reference`, which can move checked cases. Needs a ruling before code.

Related, not touched: the `'le` row (`@'le` gives 0) is the order-dependence question
(`docs/todo/async-fvm`): a row whose key still waits is skipped by `~key=('True)`. And a function with NO
quotes (`f = {r = {{key = {x, 1, 'le}$ ...}, 'cond}$}`) gives 0 silently, because its body is stepped at the
definition with `x` free; that is the §2 use-case for `<<...>>`, not this defect.

## Tests run

`cargo test --workspace --no-fail-fast`: all green except `einmo_gate_verified` (and `einmo_gate_checked` for
the one new, not yet promoted case, which is promoted now; re-run: green). The named regression tests
(`a_read_of_a_statement_that_mentions_its_own_name_waits`, `a_read_of_a_ring_of_statements_that_mention_each_other_waits`,
`a_read_of_a_comparison_that_holds_a_missed_explicit_reference_waits`,
`a_call_in_an_argument_of_a_recoordinated_call_reads_its_argument_there`,
`a_comparison_that_reads_a_call_with_a_missed_table_search_is_carried_not_rescanned`) and every existing
`checked/` case are unchanged. Step counts of all eight programs above are identical before and after.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: New: d1 reduced and explained as a doubling cost (not a hang), the duplicate-copy memory fix,
d2 spec reading and the two readings for the owner.
