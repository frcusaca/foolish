# Self-mention: a statement whose body mentions its own name loops when read

Branch `claude/foop-37-selfmention-1346c51b`. Cases: `foop/37/x01_self_mention_waits`,
`foop/37/x02_forwarded_parameter`. Unit tests in `foolish-ubca2/src/fvm_storage/tests.rs`:
`a_read_of_a_statement_that_mentions_its_own_name_waits`, `a_read_of_a_ring_of_statements_that_mention_each_other_waits`,
`a_read_of_a_comparison_that_holds_a_missed_explicit_reference_waits`,
`a_parameter_forwarded_under_its_own_name_reads_the_callers`.

## Reduced programs, and old versus new

"jia" is `/yolo/target/foolish/main`; "c77b" is the build of c77b213b (before the rule (c) exemption of
e89213b6); "head" is 777ab369.

| Program | jia | c77b | head (777ab369) | Family |
|---|---|---|---|---|
| `{ i = i; k = i; }` | loops | loops | loops | F3, old |
| `{ a = a + 1; b = a; }` | loops | loops | loops | F3, old |
| `{ f = c + f; h = f; }` | loops | loops | loops | F3, old |
| `{ i = j; j = i; k = j; }` (a ring) | loops | loops | loops | F3, old |
| `{ i = i; @ { a = {<i> * 5}$; k = i } }` | loops | settles | loops | F3 (found through the enclosing brane): old on `jia`, new on this branch (the c77b build settled it) |
| `{ f = {@c, <f>, 'eq}$; h = f; }` | NK | waits | **loops** | F2, a regression of e89213b6 |
| `{ f = {@c, f, 'eq}$; h = f; }` | NK | waits | **loops** | F2, a regression of e89213b6 |
| `{ f = {c, <f>, 'eq}$; h = f; }` | NK | loops | loops | NOT a regression; see F5 below |
| d1 (`wrap = {r = ({n = 9 * n} id)$}`) | loops | loops | loops | F3 instance, old |

The brief called the `c` variants without `@` a regression; they loop at c77b as well, so they are old on
this branch (on `jia` they end NK, because `jia` has no references).

## Cause

Two defects, one mechanism.

**F3, the copy regress** (`search_dispatch.rs`, `is_a_copy_made_for_a_read_of`). `k = i` finds `i = i` and
copies its body: a search for `i`, reset, hung under `k`'s search. That copy scans from `k`'s position, finds
`i = i` again, copies again: one search, two slots per step, 100 deep until `MAX_DEPTH` stops the descent
and the driver runs out of its 9999 steps. `settle_a_read_of_itself` does not see it: the copy is not beneath
the statement it finds, and no reference is held. Through a ring (`i = j; j = i; k = j`) it goes round.

**F2, the exception grew too wide** (`fvm_storage.rs`, `revive_at`). The §19 (c) exemption skips the rescan
of a carried result that counts by position. In `{@c, <f>, 'eq}$` the carried comparison also holds a search
written beneath `@` that missed, and carrying that result takes another copy of `f` each time (the copy
un-quotes `<f>`), without end. Before the exemption the rescan discarded the result and stopped it.

## Spec reading

FOOP-37 §19b: an unanchored scan never offers a search its own statement; "an unanchored miss settles as an
ordinary miss". A name search written in a statement therefore starts before that statement. `i = i` finds
nothing above it and settles ECONSTANIC, as it does when nothing reads it. A copy of that body finds nothing
above the statement it was copied from either: the same miss. The reader `k = i` copies a statement that has
no value, so it waits. In d1 the free `n` of `{n = 9 * n}` is a miss in the argument, and is then looked up
outward: the joined brane supplies the caller's `n = 3`, and the nested call gives 9 * 3 = 27.
No program here has a second reading, so none was stopped on.

For F2: a plain read waits where it is (the exception), but `@c` is an explicit request to look the label up
where the copy stands, which only a rescan does (§19 (c) first example). The exception stops at it.

## Fix

1. `is_a_copy_made_for_a_read_of(storage, ptr, stmt)`, called in the IB stage and the AB stage of the
   unanchored name search: if some search above `ptr`, with only expressions between (the climb stops at a
   statement or a brane), found `stmt` and took the copy `ptr` belongs to, the find is a miss. IB: go on to the
   AB. AB: ECONSTANIC. A nested brane stops the climb, so recursion (`fib` reading `fib` through its argument) is
   untouched.
2. `carried_result_misses_an_explicit_reference`: the §19 (c) exemption does not apply when the carried
   result holds a missed by-reference search.
   (Narrowed 2026-12-29: only among the carried result's OWN operands, not inside a nested brane. The first
   form searched everything and undid the nested-call fix; see `docs/todo/nested-call/README.md`
   §"Regression".)

## Measured

- `cargo test --workspace --no-fail-fast`: all green except `einmo_gate_verified`.
- No existing `checked/` case moved; two new cases checked (agent tier only).
- Cost: `fib 12` takes 121 356 steps with and without the fix (identical); count-down 64 does not conclude
  within 400 000 steps either way (the known stepper depth limit; same arena size).
- One unit test changed meaning: FOOP-37 Q33 (`({n = 2} <<<down>>>)$` ran to the step limit) now gives `0`, as the plain
  call. Its argument brane `{n = n - 1}` is a self-mention. The test was renamed and asserts `0`.

## Open (F5, not fixed)

`{ f = {x = f}; h = f; }`, `{ f = {c, f, 'eq}$; h = f; }` and `{ f = {c, <f>, 'eq}$; h = f; }` loop on `jia`
or at c77b as well. The read of `f` copies a brane that holds `f`; in the copy `f` is found through the
enclosing brane, from the reader's position (recoordination), and its copy holds `f` again. Unlike F3 a
brane stands between, and that is how recursion reads itself, so the same rule cannot apply. Two readings:
an infinite structure that never settles (eager unfolding, as written), or a miss because the copy is a
copy of `f`. The spec does not say; for a human to rule.

Tried and rejected: letting the climb of `is_a_copy_made_for_a_read_of` cross branes. It settles every F5
program and the F2 programs without the `@` limit, but it moves the existing checked case
`foop/62/infinite_loop` (`{ f1 = { f1 } stuck = f1; }`, checked as the step-limit alarm), and it would
treat a recursive call as a regress wherever no join stands between. Not kept; the case is the human's
standing statement that F5 loops. Cost of keeping the limit: four programs of the reviewer's fuzz set
(`fz/p2_255`, `p3_1`, `p3_283`, `p4_189`) settled on 777ab369 only because the exemption carried a result that
a rescan loops on; they are F5 shapes (`b = {b, 2, 'gt}`, `n = {@n, 'lt}$`) and loop at c77b213b too. Of the
27 fuzz programs, `p2_115`, `p2_252` and `x252` looped on 777ab369 and settle now; twelve still loop here
(`p2_229`, `p2_255`, `p2_290`, `p2_57`, `p2_68`, `p3_161`, `p3_1`, `p3_210`, `p3_249`, `p3_283`, `p4_189`,
`p4_279`), not classified one by one beyond the four above. Most of them settle on `jia`, which has no references
(`@`) and no copy rules; five of the twelve (`p2_229`, `p2_255`, `p3_1`, `p3_283`, `p4_189`) also loop at c77b213b; the other seven are new on this branch and unexamined.

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Superseded in part: the `@`-miss test (F2 limit) was removed and rule (c) simplified; see `docs/todo/rule-c/README.md`. Fix 2 (the F2 limit) now also requires that the carried result mention an enclosing statement; see `docs/todo/key-nk/README.md`. Earlier: narrowed to the carried result's own operands (nested-call regression); reduced programs, cause, spec reading, fix and measurements for the self-mention family (F3, F2, F4, d1) and the open F5.
