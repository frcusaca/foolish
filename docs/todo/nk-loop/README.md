# The NK loop: an NK computed by the last iteration of a recursive loop never finished

Status: **repaired** on `claude/foop-37-nkloop-1346c51b`. Reproducer: `nk_loop_hangs.foo` (this directory).

## Smallest reproducer

The recursive loop of `nk_loop_hangs.foo` with `e = 1` (one recursive call, whose result is NK). Division by zero
(`nacc = acc / 0`) and a failed anchored search (`acc = {z = 1}?q`, no arithmetic) hang the same way, so the cause is
not the integer-overflow repair. Without the trailing `$` the call settled NK; with it, never.

## New or old

Pre-existing, in the work branch (`foop-37-deferral-by-use-case` binary) as well: the division by zero and the failed
anchored search ran to the step budget there too (that binary has no `--max-steps`; it stopped at its 9999-step limit).
The reference stepper (`FOOLISH_STEPPER=reference`) hangs identically, so it is not the resumable stepper either.
The overflow case could not be compared on that binary (it predates the overflow repair).

## Cause

`FVMStorage::is_shared_by_a_copy` (`foolish-ubca2/src/fvm_storage.rs`) shared only CONCLUSIVE (CONSTANT/INDEPENDENT)
nodes, so an NK node was REBUILT by a copy. The `$` that reads `want` takes a copy of the statement `r`, whose body is
an NK by-reference index. The rebuilt copy hit the FOOP-37 §19 rule "a resetting copy of a search whose carried result
reaches a label by reference that has no value yet": the result held `@rows`, whose brane is WOCONSTANIC, so the rule
discarded the NK and copied the search AS WRITTEN. That copy is RESET (PREMBRIONIC) and runs again: it selects the
`'False` row, copies `({e = 0; acc = acc} power)$` into the new place, where `acc = acc` finds nothing (ECONSTANIC), and
its `r` is again an NK by-reference index that the next `$` copies, as written, forever. Observed by stepping: a chain
of `Search ^acc$` nodes one level deeper per step (path depth 129 at 600 steps), and the arena doubling after it.

The rule's own guard (`!self.is_shared_by_a_copy(root)`, "a search that concluded is shared like any concluded node")
was meant to keep a concluded search out of it; NK is terminal and was not counted as concluded.

## Repair

`is_shared_by_a_copy` shares any non-brane node that is constantew (CONSTANT, INDEPENDENT, NK). A copy of an NK node is
that node: NK is terminal, nothing in it will be stepped again. A brane is still rebuilt (its statements are copied).
Measured: `nk_loop_hangs.foo` settles NK ("integer overflow") in 473 steps and 291 slots, on both steppers.

## Tests

- `an_nk_computed_by_the_last_iteration_of_a_recursive_loop_settles_nk` (overflow, division by zero, failed anchored
  search; bounded at 1000 steps and 1000 slots), `the_same_loop_without_an_nk_still_settles_to_its_value`,
  `a_copy_of_an_nk_node_is_the_node_itself` (`foolish-ubca2/src/fvm_storage/tests.rs`).
- einmo case `arith/overflow_in_a_loop` (checked; not verified).

## Not changed, noticed

`carried_result_holds_a_valueless_reference` still counts a by-reference search holding an NK body as valueless
(`is_conclusive`, not `is_constantew`), which disagrees with `revive_at`'s "target outside and NK: carried by the
ordinary path". It was not needed for this repair and no test exercises it; a human or a follow-on may rule on it.

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Wrote up the NK-loop cause, the repair and the tests.
