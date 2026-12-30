# Rule (c): the stack of exceptions, simplified

Branch `claude/foop-37-rulec-1346c51b`. Rule (c) is in `FVMStorage::revive_at` (`foolish-ubca2/src/fvm_storage.rs`).

## The rule, final

A resetting copy of a search to value whose carried result reaches a valueless label by reference discards
the result and scans again, **unless** the result counts by position **and** mentions no enclosing statement:

```
holds_valueless_reference(r) && ( !counts_by_position(r) || mentions_an_enclosing_statement(r) )
```

- `counts_by_position`: the result holds an unanchored `#-N` outside nested branes/concatenations. A rescan
  from where the copy stands would count that statement's neighbours (nested-call fix, `e89213b6`).
- `mentions_an_enclosing_statement`: among the result's own operands (same region) a plain unanchored name
  search names a statement enclosing the search (`f = {@c, <f>, 'eq}$; h = f`). Carrying it takes another copy
  of `f` per step, forever; a rescan stops it (self-mention fix).

**Removed:** `carried_result_misses_an_explicit_reference` (the "`@`-miss" test, patches 2 and 3). The doubt it
answered, "does an operand sit beneath `@` and miss", is not what makes `f` loop; the self-mention alone is
(patch 4's finding). `carried_result_own_operands` keeps the patch-3 boundary (no nested brane), because
`mentions_an_enclosing_statement` needs it for the same reason.

## What each piece protects (minimal programs)

| Piece | Program | Without it |
|---|---|---|
| base rescan (`!counts_by_position`) | `a = 77; outer = {big = {a = fancy; s = @a}; t = big.s}; fancy = 10; again = outer; w = again.t` | `w` takes the wrong `a` (77 or waits forever) |
| `counts_by_position` carries | `{ a = 77; big = {a = 14; one = 1; s = @a + #-1}; again = big; w = again.s }` ; einmo w01, w02 | `#-1` counts the copy holder's neighbours: silent wrong value (15 vs wrong) |
| `mentions_an_enclosing_statement` rescans | `{ f = {@c, <f>, 'eq}$; h = f; }` , `{ f = {@c, f, 'eq}$; h = f; }` | loops (budget alarm) |
| the "mentions" requirement on the rescan | `{ q = 1; ch = {k = 'True}; z = ch~k=({@a, 1, 'gt}$); }` (case z01) | rescan counts `q`, `ch` as `#-2`, `#-1`: NK |

## Variants tested (differential)

Switch `RULEC` (temporary, commit `cc02cb62`, removed). `default` = the old stack. `h1` = the final rule.
`h2` = the literal hypothesis: rescan only when mentions an enclosing statement. `h4` was `h1`'s equivalent and
was not run separately.

| Corpus | programs | default vs h1 | default vs h2 |
|---|---|---|---|
| 9 pinned programs (F2 x2, nested-call, key-NK, self-mention, §19 examples, F5 `{ f = {c, <f>, 'eq}$; h = f; }`) | 9 | 0 differ | 0 differ |
| einmo inputs `foop/37` and `misc` + every `.foo` under `docs/todo/*` | 299 | 0 differ (only PIDs in panic text of 2 probes) | 2 differ |
| generated, seed 20261229 | 100 | 0 differ | 0 differ |
| generated, seed 777 | 200 | 0 differ | not run |
| `cargo test -p foolish-ubca2 --lib` | 312 | all pass but `einmo_gate_verified` | `einmo_gate_checked` FAILS |

Generator and runner: `/yolo/tmp/rulec/` (not committed). Of the generated programs, 43 of 200 (seed 777) end in
the step-budget alarm under both builds, and the rest print values or waiting statements.

**h2 is not safe.** `docs/todo/lookup-ergonomics/programs/depth_fib_snip_ref.foo`: `w = 21` becomes a step-budget ALARM
(the base rescan is needed when the result holds a valueless reference and does not count by position);
`docs/todo/problems2/defects/d3_mod_in_loop_body_cliff.foo` stops concluding; and `einmo_gate_checked` fails. The base rescan therefore
cannot be dropped.

## Triage

(a) old rule wrong: none found. (b) new rule wrong: none found. (c) cost: none measured, since no program took
a different branch. The only difference between `default` and `h1` in theory is a result that counts by
position, mentions an enclosing statement and has no missed `@` search; the one such program known,
F5 (`{ f = {c, <f>, 'eq}$; h = f; }`), alarms under both. No generated program reached that region with a different
outcome, so this region is not independently pinned; a doubt, not blocking.

Step counts for count-down and fibonacci are unchanged: no program in the corpus (these included) takes a
different rule branch.

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: New. The final rule, what was removed, differential results.
