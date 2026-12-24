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

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Written: reduced program, new-versus-old, cause, spec reading and fix for the nested-call
silent wrong value.
