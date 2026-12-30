# A call-supplied name in a nested key search settled NK (problems4 defect d1)

**Repaired.** A comparison that waits for the call no longer settles NK. d1
(`docs/todo/problems4/defects/d1_call_supplied_name_in_nested_key_search_is_nk.foo`) now gives `want_1 = 1`.
d2 is a different matter and is unchanged (see the end).

## Reduced program

The smallest program that shows it (no call, no `row`, no `@` on the outer search):

```foolish
{ q = 1; ch = {k = 'True}; z = ch~k=({@a, 1, 'gt}$); }
```

`z` settled `NK: anchored search found no match`; it must wait (`a` is not defined; nothing has been looked for).

Which ingredient matters, found by removing them one at a time:

| Removed or changed | Result |
|---|---|
| `ch`, the row, the `key`/`value` pairs, `aa`, `@` on the OUTER search, the call, `b` | still NK (none matters) |
| the comparison: `ch~k=(@a)`, `ch~k=({@a}$)`, `ch~k=({@a, 1}$)` | waits (no NK) |
| `@a` written as `a` (`{a, 1, 'gt}$`) | waits |
| `@` on the INNER search (`{@a, ...}`) | **needed** |
| a statement before `z` in its brane (`q = 1;`) | **needed**: with `z` first in its brane it waits |
| the comparison written in a function body | works (the body is stepped where the call joined it) |

So: a comparison (`'gt`, `'eq`, ...) over a missed `@` search, in the PATTERN of a value search, on any line
but the first of its brane. `try inside <<...>>` was not needed: the quote defers the copy.

## Cause

`FVMStorage::revive_at` (`foolish-ubca2/src/fvm_storage.rs`), the §19 (c) rule for a resetting copy of a search
that carries a result holding a valueless reference. Stepping, with a temporary `eprintln!` in that branch:
`{@a, 1, 'gt}$` takes the tail of its brane; the tail is the search `'gt`, which carries `#-2 > #-1`. Copying
it for the value search's pattern reached the branch with `counts_by_position = true` (so the positional
exception should carry the result) and `misses_explicit = true` (the F2 limit, `@a` missed), so the result was
discarded and `'gt` was scanned again FROM WHERE THE COPY STANDS, in the statement `z`. There `#-2 > #-1`
counted `z`'s neighbours, `q = 1` and the brane `ch`, and read `False`; `ch~k='False` has no match: NK.
With `z` on line 1 there is no `#-2`, which is why it waited.

The F2 limit (`carried_result_misses_an_explicit_reference`, self-mention fix 2) is the same position-dependent
rescan that already undid the nested-call fix once (`docs/todo/nested-call/README.md` §"Regression"); it was
narrowed then to the comparison's own operands, which still includes this case. It was written for
`{ f = {@c, <f>, 'eq}$; h = f; }`, which loops when the carried result is kept: the result mentions `f`, the
statement it lives in, so each copy takes another copy of `f`. Where the rescan stops that loop it does so by
accident of position (`f` is on line 0, `h` has no `#-2`), and on a later line it miscounts.

## Fix

The F2 limit applies only when the missed `@` search AND a plain name search in the same operands name a
statement that encloses the carried result: `carried_result_mentions_an_enclosing_statement`. That is the
self-mention that makes keeping the result loop; a comparison that mentions no enclosing statement has no
regress, so the positional exception (carry it; the operands that wait are copied and scan again one by one)
holds, as FOOP-37 §8 and §19 (c) say. `carried_result_misses_an_explicit_reference` and the new function share
one walk, `carried_result_own_operands` (same boundary: no nested brane or concatenation).

Doubts, none blocking: the match is on the NAME (the pattern text, `^f$`), so a result that mentions an
enclosing statement's name for another reason still keeps the old behaviour (rescan); and the carried result of
a loop through TWO statements (`f` mentions `g`, `g` mentions `f`) is not covered by the F2 programs either way
(F5, open in `docs/todo/self-mention/README.md`).

## Tests

Unit: `a_comparison_over_a_missed_reference_in_a_key_argument_waits_on_any_line`,
`a_call_supplied_name_in_a_nested_key_search_is_read_from_the_call` (both failed before). Einmo case
`foop/37/z01_call_supplied_name_in_a_nested_key_search` (default limits; three calls, 1, 0, 100). Unchanged and
green: `x01`, `x02`, `w01`, `w02`, `y01` and their unit tests; no existing `checked/` case moved.

## d2 (not changed)

`d2_outer_name_beats_call_supplied_name_in_nested_key_search.foo` gives 0 before and after. It is not the same
cause: there `a` IS defined outside, the search `@a~key=(1)` finds it where `row` is written (the rule of
`docs/todo/sibling/README.md`: free names bind where written), so no `@` search misses, the F2 limit is never
involved, and nothing is rescanned. This fix does not explain or change it; whether a call's name should beat
an outer one there is the owner's to rule.

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Superseded in part: the `@`-miss test (F2 limit) was removed and rule (c) simplified; see `docs/todo/rule-c/README.md`. New. d1 reduced, cause (`revive_at`, the F2 limit rescanning a positional comparison), fix, d2 relation.
