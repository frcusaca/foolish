# Order dependence of today's evaluator: outputs, readings, pins

Not a specification and not in force. Written 2026-12-29 on branch `claude/foop-37-pins-1346c51b`
(from `11737bd1`). It changes no behaviour: it records what the interpreter does today for the programs
of [design-iteration-1.md](design-iteration-1.md) §D1.4 and §D1.5, what a dependency reading would say,
and where each is pinned by a test.

## The owner's ruling

On 2026-12-29 the owner ruled (design-iteration-1.md, Q1) that the language rule is not "everything before
me is settled, everything after me is not yet run". It is: "is what I need (my dependencies) ready, and are
my dependents waiting for me?" In a brane it can also mean before-me / after-me. This document calls that
the **dependency reading**. What it says about each program is my inference, not a ruling; where I am
unsure I say so. A panic is never acceptable behaviour; the panics below are defects.

## The programs, run on the work-branch build

Command: `/yolo/target/foolish/foop-37-pins/debug/foolish-cli run docs/todo/async-fvm/probes/<name>.foo`.
Pins are in `foolish-ubca2/src/fvm_storage/tests.rs`, tests named `awaiting_ruling_*`.

| Probe | Program | Today | Dependency reading | Panic? | Pin (test name after `awaiting_ruling_`) |
|---|---|---|---|---|---|
| p1 | `{x = 1; a = 0; b = a&#3; x = 2; c = x;}` | `b = 1`, `c = 2` | `b` depends on `c`, so waits: `b = 2`. Fairly sure. | no | `forward_index_read_copies_an_unstepped_body` |
| p1b | `{x = 1; a = 0; x = 2; c = x; b = a&#2;}` | `c = 2`, `b = 2` | same; control for p1 | no | `forward_index_read_after_the_target_ran_sees_its_value` |
| p2 | `{a = 0; b = a&~=5&#1; c = 2 + 3; d = 5; e = 99;}` | `b = 99` | the value scan should wait for `c` (it is `5`), match it, and `&#1` gives `d`: `b = 5`. Fairly sure. | no | `forward_value_scan_rejects_an_unstepped_candidate` |
| p2b | `{a = 0; c = 2 + 3; d = 5; e = 99; b = a&~=5&#1;}` | `b = 5` | same; control for p2 | no | `forward_value_scan_after_the_candidates_ran_matches_the_computed_value` |
| o3 | `{a = 0; b = a&~c; c = 2 + 3;}` | **PANIC** `internal error: entered unreachable code: pre-constanic body in search candidate` (`search_engine.rs:290`) | `b` waits (WOCONSTANIC) on `c`, then `b = 5`. | **yes** | `forward_name_search_over_an_unstepped_statement_panics` (`should_panic`); the older `known_defect_forward_contexted_name_search_over_an_unstepped_statement_panics` pins the same program and is named in FOOP-37.plan.md |
| o4 | `{x = 1; a = 0; b = a&~c; x = 2; c = x + 10;}` | **PANIC**, same message | `b` waits on `c`; `c`'s `x` is the later `x = 2`, so `b = 12`. Unsure only about which `x` (I take the one in force at `c`). | **yes** | `forward_name_search_over_an_unstepped_sum_panics` (`should_panic`) |
| o4, `c = 3` | `{a = 0; b = a&~c; c = 3;}` | `b = 3` (literal born INDEPENDENT) | same value | no | `forward_name_search_over_a_literal_works` |
| o5 | `{'K = 1; 'K = 2; z = 1 / 0; w = 3 + 4;}` | `'K = 2` is unsteppable; brane halts; `z` and `w` render as written, `w` is not stepped (marked "the rest of this brane was not stepped") | Unsure. `w` depends on nothing the halt touched, so a pure dependency reading would run it (`w = 7`); but FOOP-86 §6.3 deliberately halts the brane. The owner's call. | no | `statements_after_an_unsteppable_one_are_not_stepped` |
| o6 | `{a = {p = 1; q = p + 1}; b = a.q; c = a$;}` | `a = {p = 1; q = 2}`, `b = 2`, `c = 2` | same; control (reads of a finished brane) | no | `reads_of_a_finished_brane_are_unaffected` |
| p3 | `{a = 0; b = a&#1; c = 7;}` | confirmed repaired on the work branch: `b = a&#1;  !! NK: a statement cannot read itself`, `c = 7` (on `jia` it overflowed the native stack) | agrees: a statement that needs itself can never be ready, so NK | no | `a_statement_reading_itself_by_index_settles_nk` |
| p4 | `{a = {u = 1; v = w; w = 3}; b = a.v;}` | `a = {u = 1; v = w; w = 3}`, `b = a?v` (unresolved, WOCONSTANIC) | not an order matter: Foolish has no unanchored forward search, so `v` misses whatever runs first. Unchanged. Unsure how `b` should render. | no | `an_unanchored_read_of_a_later_name_misses` |
| p5 | `{a = {u = 1; v = u&~w; w = 3}; }` | `v = 3` (literal `w`, INDEPENDENT) | same; the working neighbour of o3 | no | `forward_name_search_in_a_nested_brane_over_a_literal` |
| p6 | `{f = {f}; stuck = f;}` | `ALARM: Iteration exceeded 9999`, `stuck = f  !! BRANING` | Unsure. A cycle of needs can never become ready, so possibly NK instead of running to the step cap; not asked of the owner. | no (an alarm, not an abort) | `a_self_referring_statement_runs_until_the_step_cap` |
| q1 | `{f = {r = z}; g = {z = 5; t = ({k = 1} f)$}; w = g.t;}` | `t = 5`, `w = 5` | not an order matter (a binding rule: a name that missed where written is looked up again at the place of use). Unchanged, unsure. | no | `a_free_name_that_found_its_target_stays_bound` |
| q2 | `{z = 1; f = {r = z}; g = {z = 5; t = ({k = 1} f)$}; w = g.t; v = ({k = 1} f)$;}` | `f = {r = 1}`, `t = 1`, `w = 1`, `v = 1` | same: `z` found its target where written, so it stays bound | no | same test |

Reading the table: the four rows that a dependency reading would CHANGE are p1, p2, o3 and o4. The two
panics (o3, o4) are defects regardless. o5 and p6 are open. Everything else is a control that must keep its
value.

## A safe repair for the panic, described and NOT built

The panic is `unreachable!` where the scan's body check meets a candidate whose body is still pre-constanic.
Today a contexted INDEX read copies such a body (p1) and a contexted VALUE scan rejects such a candidate
(p2). A repair that changes no non-panicking result would be: on reaching a pre-constanic candidate in a
contexted forward NAME search, make the search wait, i.e. settle the search WOCONSTANIC on that candidate and
try again after the candidate has been stepped. Every program that works today never reaches that branch
(it is the branch that panics), so no non-panicking result can change. I have not built it because the
waiting needs the stepper to be re-entered on the candidate, which is the very mechanism the owner's ruling
is about, and a repair written before the ruling might fix o3 in a way p1 and p2 then disagree with.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: today's output for the fourteen order-dependence probes, the dependency reading of
each, and the pinning tests.
