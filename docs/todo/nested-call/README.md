# Nested call in a recoordinated statement (silent wrong value) — repaired

## Defect

`({n = ({n = a; i = 2; s = 1} d)$; i = 2; s = 1} d)$` — a call whose argument is a call — gave `1`
(the row `d` takes when `n` is not a number) instead of 220, once the statement holding it was
recoordinated by `a` (`{a = 220} holder`, or a looping brane). No alarm. Pin: 
`top_statement_with_nested_call_in_loop.foo` (now all `want_*` = 284 / 220).

## Smallest reproducer (no loop, no table of rows beyond `d`'s own)

```foolish
{
	rows = {key = 'True; value = s; key = 'False; value = n};
	d = {r = @rows~key=({i, n, 'gt}$)&#1};
	t = ({n = a; i = 2; s = 1} d)$;          !! waits: `a` unknown
	viat = ({n = t; i = 2; s = 1} d)$;       !! was 1, concluded; now waits
	holder = {x = ({n = ({n = a; i = 2; s = 1} d)$; i = 2; s = 1} d)$};
	y = ({a = 220} holder)$;                 !! was 1; now 220
}
```

Needed: `s` below `i` (the wrong comparison read `i > s`); a table row that reads `s`; the argument
waiting on another call. `d = {r = n + 1}` (no comparison) and a `d` without `s` do not show it.

## New versus old

Predates the stepper and cost changes: the plain work-branch binary
(`foop-37-deferral-by-use-case/debug`) gives `1`, as does `FOOLISH_STEPPER=reference` on this tree.
Spellings of the inner call: bare, `@(...)`, `<<...>>`, `<<<...>>>` and `<...>` all gave `1` before the fix.
The same shape with the inner call written inline in the argument brane of an inline call
(`({a = 220} {x = (...)$})$`) was right (that brane is not stepped before the join).

## Cause (observed by stepping; `foolish-ubca2/src/fvm_storage.rs`, `revive_at`, rule (c))

In `viat`, the pattern brane `{i, n, 'gt}` waits in place (`n = t`, and `t` waits). Its tail `'gt` is
extracted by `$`; that copy carries a WAITING comparison whose operand `n` holds the pending call `t`,
which reaches `@rows` (a brane with no value yet). §19 (c) ("a search to value whose carried result
reaches a valueless label by reference") discarded the result and scanned `'gt` again from where the
copy stands: the statement `r` of the joined brane `[n, i, s, r]`. The system comparison is
`#-2 > #-1`; counted from `r` those are `i` and `s` — `2 > 1`, the row `s`, `1`, CONCLUDED, and a
concluded `1` is what every later copy carries. Trace: `index #1454 stmt #371 brane #368 idx 3` (the
joined brane's `r`) instead of the pattern brane's `'gt` statement.

## Spec reading

FOOP-37 §7: the inner call "arrives in the joined brane as written … and runs there", so its `a` is
the caller's `a` and the outer pattern compares `i` and `n`. §18a: an unanchored `#-N` counts from the
line it is written on. No reading of the specification gives `1`: this is an implementation defect,
not a question for the owner.

## Fix

`FVMStorage::carried_result_counts_by_position`: rule (c) no longer fires for (1) an unanchored
`Index` (a positional read) and (2) an unanchored `Search` whose carried result, in its written
structure and not entering nested branes, holds an unanchored `Index` (`'gt`, `'eq`, ... find
`#-2 op #-1`). Such a result is carried like one that holds no reference; what it carries that still
waits is copied and scans again, one node at a time. Both halves were needed (each alone left `1`).
Result: `viat` and the nested `nest` now WAIT (WOCONSTANIC) when `a` is unknown, instead of concluding
`1`; recoordination then rebuilds them and gives 220.

## Tests

Unit: `a_call_in_an_argument_of_a_recoordinated_call_reads_its_argument_there`,
`a_call_whose_argument_waits_on_another_call_waits` (both fail without the fix). Einmo case
`foop/37/w01_call_in_an_argument_in_a_loop` (fails on the old build: nested / holder statements 1, not 3;
passes now; default limits).

## Regression: the self-mention limit undid this fix (2026-12-29)

Commit 3ef70d21 (self-mention, F2) added `carried_result_misses_an_explicit_reference`: the exemption above
does not apply when the carried result holds a missed `@` search (to stop `{ f = {@c, <f>, 'eq}$; h = f; }`
from copying `f` without end). It searched the whole carried result, so it also found a miss deep inside
the call that an operand carries: in `d(d(a))` the comparison `{i * i, n, 'gt}$` carries `n`, the inner call,
whose result still holds the table `rows` with the `@tab` one row reads. Rule (c) then discarded the
comparison and counted `#-2`, `#-1` again from the wrong line: `2 > 1`, the row `s`, `1`, silently. The pin
above (five statements) gave 1 again; the unit tests and `w01` did not notice, because their `d` reads no
`@` table in a row. Nothing caught it: a test gap.

Reduced program (6 lines; `1` on the merged tree, 6 on the fix-only build):

```foolish
{ tab = 5;
  rows = {key = 'True; value = s; key = 'False; value = ({s = s + @tab; i = 3} d)$};
  d = {r = @rows~key=({i * i, n, 'gt}$)&#1};
  db = ({n = ({n = a; i = 2; s = 1} d)$; i = 2; s = 1} d)$;
  want_db = ({a = 6} {r = db})$; }
```

**The distinguishing property.** In the F2 programs the missed `@c` is an OPERAND of the comparison itself:
the path from the carried `'eq` result is `Comparison -> #-2 -> @c`, no brane between. In the pin the miss
is `Comparison -> #-1 -> n -> ... -> rows (a brane) -> value statement -> s + @tab`: it lies inside a brane
the operand brought along, which is the call's own business. (The first hypothesis, that the F2 miss names
the statement being copied, is wrong: `@c` is not `f`; the self-mention in F2 is the plain `<f>`.)

**The rule.** The limit looks only at the carried result's own operands, with the boundary that
`carried_result_counts_by_position` already uses: it does not enter a nested brane or concatenation. The
two walks now cover the same region, so "counts by position" and "holds a missed explicit search" are read
from one structure. FOOP-37 §19 (c) states it.

**Satisfies:** the reduced program, the five pin statements (220) and `want_b` (284), `w01`, `x01`, `x02`,
the four named unit tests, and the F2 programs `{ f = {@c, <f>, 'eq}$; h = f; }`, `{ f = {@c, f, 'eq}$; h = f; }`
(plus `{@c + 1, <f>, ...}`, `{x, <f>, 'eq}` with `x = @c`, `{1 + @c, f, ...}`, all of which still settle).
No existing `checked/` case moved. Euler 21 (original form, `docs/todo/euler-real2/p21_orig.foo`) at the
rung 300: 504, as `reference.py`'s `p21(300)`.

**Tests.** Unit `a_comparison_that_reads_a_call_with_a_missed_table_search_is_carried_not_rescanned`
(the reduced program; fails without the fix); `the_nested_call_pin_from_euler_21_gives_220` (the pin whole,
bounded; needs the resumable stepper, and is replaced on the work branch by the einmo case);
einmo `foop/37/w02_call_in_an_argument_through_a_lookup_table` (default limits).

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Superseded in part: the `@`-miss test (F2 limit) was removed and rule (c) simplified; see `docs/todo/rule-c/README.md`. Added the regression of the self-mention limit (3ef70d21) over this fix: reduced program, the
distinguishing property, the rule and the tests.
