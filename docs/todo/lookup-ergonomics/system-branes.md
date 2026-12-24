# Draft additions to the `system` brane: `'lookup`, `'cond`, `'mod`, and function branes

Branch `claude/foop-37-systemfoo-1346c51b`, 2026-12-24. Nothing here is in force: every line added to
`system/system.foo` is marked `DRAFT` and every decision below is the owner's. This follows
[proposal.md](proposal.md) (candidates A and B) and then measures which further small branes make
Euler-style programs shorter. Every value below is what `foolish-cli run` or the einmo gate printed in
this worktree; "default limits" means `MAX_STEPS` 10 000 and `MAX_DEPTH` 100 in the stepper.

## 1. What was added to `system/system.foo`

Three snippets, in the shape of `'eq` (relocatable one-line statements, used as `{…, 'name}$`):

| Name | Source | Use |
|---|---|---|
| `'lookup` | `<<#-1~key=(#-2)&#1>>` | `{value, table, 'lookup}$` |
| `'cond` | `<<#-1~key=('True)&#1>>` | `{table, 'cond}$` |
| `'mod` | `<<#-2 - #-2 / #-1 * #-1>>` | `{17, 5, 'mod}$` = 2 |

Eight function branes (plain names; see decision H1 for why not `'abs`): `abs`, `min`, `max`, `even`,
`odd`, `divides`, `gcd`, `pow`. A call is the argument brane in front of the function brane, arguments
read positionally: `({0 - 3} abs)$` = 3, `({7, 3} min)$` = 3, `({4} even)$` = `'True`,
`({3, 12} divides)$` = `'True` (d divides m), `({48, 18} gcd)$` = 6, `({2, 5} pow)$` = 32.

**Nothing moved.** `cargo test -p foolish-ubca2 --lib -- einmo_gate_checked` was run before and after
the edit: the only complaints were the new `system/*` cases missing from `checked/`; no existing
`output/` file differed from its `checked/` twin, and no existing input defines or reads `lookup`,
`cond`, `mod`, `abs`, `min`, `max`, `even`, `odd`, `divides`, `gcd` or `pow` (grep over
`einmo_suite/input`). `einmo promote output to checked` re-stamps every file; all existing `checked/`
and `output/` files were restored with `git checkout --` and only the new `system/` cases were kept.
`verified/` was not touched.

Tests first: the einmo inputs were written before the system.foo edit and run against the old file (each
printed its call unresolved, e.g. `want_3 =$ {0 - 3} abs`, or a wrong 0 for the Euler case). Unit tests in
`foolish-ubca2/src/system_foo.rs` were added with the edit: `draft_system_names_are_declared_and_are_not_comparison_operators`,
`lookup_cond_and_mod_evaluate`, `user_redefinition_of_draft_names`, `draft_function_branes_evaluate`.

## 2. Task 1: the new einmo cases, with the justification for each promoted result

All in `foolish-ubca2/einmo_suite/input/system/`; each OUTPUT was read statement by statement.

| Case | What it demonstrates and why the result is right |
|---|---|
| `lookup_top_level_hit_and_miss` | Keys 2 and 1 give 20 and 10 (the row whose `key` equals the value). Key 3 is in no row and an anchored miss settles NK (`anchored index found no match`), as FOOP-23 says; the name `want_nk` agrees. |
| `lookup_in_function_decoy_does_not_bind` | The decoy `n = 100` at the definition is not read: `n = 0` gives the `'True` row `n + 1` = 1, `n = 3` gives `'False` row `n + 2` = 5. A decoy that bound would give 101 / 102. |
| `lookup_unselected_row_not_run` | `'True` gives 0; `'False` gives the row `<<boom>>`, read where the lookup is read, so the later `boom = 1` (not the earlier `9`) is found. The other row's `<<boom>>` never ran for `'True`. |
| `lookup_count_down` | The quoted recursive row runs only when selected; counting 0 and 2 down both end at 0. |
| `lookup_fibonacci_table_by_reference` | Table outside, read by `@`, no quote marks: `fib(5)` = 5 (0 1 1 2 3 5). |
| `lookup_three_way_default_row` | Keys 0 and 1 give 100 and 200; 3 matches neither, reaches the last row `key = n`, recurses to 2, then 1, and ends at 200. |
| `lookup_concatenation_spelling` | `({2} {tbl} {'lookup})$` joins to the same brane as the comma form: 20. |
| `lookup_waiting_scrutinee_and_two_lookups` | `nowhere` is unresolved, so the lookup stays as written (waits, no NK); two lookups in one statement give 10 + 20 = 30. |
| `lookup_user_definition_is_unsteppable` | A program defining its own `'lookup` collides with the system's: the use `{3, 4, 'lookup}$` settles NK `unsteppable — 'lookup already defined in context`, exactly as `'eq` does (proposal `i1`). See doubt D1. |
| `cond_sign_three_way_default` | Keys are conditions; `-5` takes the `'True` of `n < 0` (`-1`), `0` the `eq` row (`0`), `9` falls through to the `'True` default (`1`). |
| `cond_recursive_count_down` | The `'True` default row is quoted, so it runs only when reached; `n = 2` counts down to 0. |
| `cond_user_definition_is_unsteppable` | As for `'lookup`: NK `unsteppable — 'cond already defined in context`. |
| `mod_basic` | 17 mod 5 = 2, 20 mod 5 = 0, 3 mod 5 = 3, 0 mod 7 = 0. |
| `mod_in_function_and_with_names` | Inside a function brane the operands are read from the caller's names: 10 mod 3 = 1, 12 mod 4 = 0. |
| `mod_corners_negative_and_zero_divisor` | Quotient truncates toward zero: -7 mod 3 = -1, 7 mod -3 = 1 (both agree with `a - (a / b) * b`). A zero divisor settles NK with the reason `operator nk` (not `DIV-BY-ZERO`, which `5 / 0` alone shows). Pinned as it is; see doubt D2. |
| `mod_user_definition_is_unsteppable` | As for `'lookup`. |
| `abs_of_negative_zero_positive` | 3, 4, 0. |
| `min_max_both_orders_and_equal` | `min` 3, 3, 5; `max` 7, 7, -2 (the larger of -2 and -9). |
| `even_odd_true_false` | 4 even, 7 not; 7 odd, 4 not: `'True`/`'False`. |
| `divides_true_false_and_caller_names` | 3 divides 12, 5 does not; with caller names `m = 3`, `d = 6`, `v = 9` (the helper's own inner names) the answers are the arithmetic ones: 3 divides 9 true, 6 divides 3 false, 3 divides 6 true. |
| `gcd_euclid` | gcd(48,18) = 6, gcd(17,5) = 1, gcd(7,0) = 7; the same with the caller's own `a = 48; b = 18` (the helper's inner names) = 6 and swapped = 6. |
| `pow_small` | 2^5 = 32, 3^0 = 1, 3^2 = 9. |
| `euler_even_fibonacci_below_40` | 1 2 3 5 8 13 21 34: even terms 2 + 8 + 34 = 44, using `even` and `'cond`. |
| `user_name_shadows_system_function` | A plain name is simply shadowed (user `max` gives 99) and the system `min` is still found (3). |

`checked/` for these 24 was signed by the agent (checked tier only). **Every one still needs the human's
`verified` signature**; `einmo_gate_verified` is red for them, as for the rest of the suite.

**Doubts (non-blocking).**
- D1. In the unsteppable cases the NK annotation sits on the use statement (`a =$ {3; 4; 'lookup}`), not on
  the brane opener as in `foop/33/boolean/null_char_constant` where the redefining statement is in the
  program's own brane. It is the same as `'eq` today (proposal `i1`), and it is the copy of the system
  statement landing in `a`'s own brane that is the cause, so I think it is right; but the user's own
  `'lookup = …` line is not flagged, and a reader sees the error at a use. Consistent with `'eq`; not
  changed.
- D2. `{5, 0, 'mod}$` shows `NK: operator nk` rather than the division-by-zero reason. Pinned as seen.

## 3. Task 2: further branes, measured

Every program below was run. "Before" means using only the language plus the three snippets above
(the shortest way I found); "after" uses the function brane. Limits are the defaults.

Naming note: the function brane's result statement is called `out`, not `r`. With `r`, ten
`sequencer::tests::foolish_*` unit tests failed: `unevaluated_statement_rendering` in
`foolish-ubca2/src/sequencer.rs` finds "the program's statement" as the first rendered line that starts
with `r =`, and the system brane's own `r =` lines came first. Renaming avoided editing that test; the
helper is fragile against any future `system.foo` statement whose line starts with `r =` (decision H8).

Calling convention found: a function brane reads its arguments by position, each named once so that
quoted rows can use the name: `f = {a = <<#-2>>; b = <<#-2>>; out = <<…>>}` called `({x, y} f)$`. The two
`#-2` are right because each name's statement sits one line later than the last; with one argument it is
`<<#-1>>`; with three, `<<#-3>>` each. (My first `min` used `b = <<#-1>>`, which reads the statement `a`
and gave `min(7,3) = 7`; caught by running both orders, now a case.)

| Brane | Written as | Output seen | Within limits? | Promoted? |
|---|---|---|---|---|
| `abs` | `{x = <<#-1>>; out = <<{{key = {x, 0, 'lt}$; value = 0 - x; key = 'True; value = x}, 'cond}$>>}` | 3, 4, 0 | yes | yes |
| `min`, `max` | same shape on `'lt` / `'gt` | see case | yes | yes |
| `even`, `odd` | `{v = <<#-1>>; out = <<{{v, 2, 'mod}$, 0, 'eq}$>>}` | `'True`/`'False` | yes | yes |
| `divides` | `{d = <<#-2>>; m = <<#-2>>; out = <<{{m, d, 'mod}$, 0, 'eq}$>>}` | see case | yes | yes |
| `gcd` | Euclid, `'cond` on `b = 0`, recursive row quoted | 6, 1, 7 | yes: gcd(48,18) is 3 iterations | yes |
| `pow` | `'cond` on `e = 0`, recursive row quoted | 32, 1, 9 | yes for small exponents | yes |
| `sum` | `({n, f} sum)$` = f(n) + … + f(1), `f` a function brane passed as an argument | `({4, square} sum)$` = 30; n = 6 gives 91 | up to n = 6; n = 8 ALARM | no |
| `fold` | `({n, acc, f} fold)$`, f takes `(i, acc)` | `({4, 0, add} fold)$` = 10, n = 5 gives 15 | up to n = 7; n = 8 ALARM | no |
| `times` | `({n, acc, f} times)$`, f takes `(acc)` | `({5, 1, double} times)$` = 32 | up to n = 7; n = 8 ALARM | no |

The `sum`, `fold` and `times` sources, as run:

```foolish
sum = {n = <<#-2>>; f = <<#-2>>; out = <<{{key = {n, 0, 'eq}$; value = 0;
	key = 'True; value = <<({n} f)$ + ({n - 1, f} sum)$>>}, 'cond}$>>};
fold = {n = <<#-3>>; acc = <<#-3>>; f = <<#-3>>; out = <<{{key = {n, 0, 'eq}$; value = acc;
	key = 'True; value = <<({n - 1, ({n, acc} f)$, f} fold)$>>}, 'cond}$>>};
times = {n = <<#-3>>; acc = <<#-3>>; f = <<#-3>>; out = <<{{key = {n, 0, 'eq}$; value = acc;
	key = 'True; value = <<({n - 1, ({acc} f)$, f} times)$>>}, 'cond}$>>};
```

They work and are short, but a counted loop reaches only about 7 iterations, so I did not promote them
(decision H4). A function brane passed as an argument works (`square`, `add`, `double`, `m35`).

### Euler-style uses, before and after

- **gcd(48, 18) = 6.** Before: the six-line `gcd` above, written in the program. After: `({48, 18} gcd)$`.
- **Sum of the even Fibonacci numbers below N, N = 40 gives 44.** Before (the even test written inline as
  `{{{a, 2, 'mod}$, 0, 'eq}$ …'cond}`): bound 20 gives 10, **bound 40 raises ALARM
  `Iteration exceeded 9999`**. After (`key = ({a} even)$`, case `euler_even_fibonacci_below_40`):
  bound 40 gives 44. Bound 60 and the real bound 100 (also 44) raise the ALARM in both forms. So the
  helper lowers the step cost enough to move the boundary (I did not locate it between 20 and 40 for
  the before form), but the Euler problem as stated (below 100) is not reachable at the default limits.
- **Sum of the multiples of 3 or 5 below 10 = 23.** Inline recursion, recursion over `divides`, and
  `sum` with a `divides` term all stop short: n = 6 gives 14 in each, n = 7 gives 14 (inline and
  `divides` recursion; `sum` with the function term already raises the ALARM at 7), `divides` recursion
  and `sum` raise the ALARM at n = 8, and every form at n = 9 (inline: tested at 9 only). The 23 is **not reachable** at the default limits with any form I wrote. The helper
  makes the program shorter (the inline `{{x, 3, 'mod}$, 0, 'eq}$` becomes `({3, x} divides)$`), not
  deeper.
- **Euler-style counting, `fold` hides the table and the function brane:** `({5, 0, add} fold)$` = 15 versus
  the seven-line recursion of `u15_sum_to_n` (`foop/37`). Within the limit up to n = 7.

### What cannot be written as ordinary Foolish (not built)

- **Snippet-form `{x, 'abs}$`, `{a, b, 'min}$`.** A snippet is one statement whose operands are `#-N`
  reads, and `#-N` inside a nested brane counts that brane's lines, not the line the snippet lands on.
  `abs` needs a brane (the `'cond` table), so the argument cannot be read from inside it. I ran it
  (`'abs = <<{{key = {#-1, 0, 'lt}$ …`): it returns `'True` for every argument. What would be missing is
  either a way for a nested brane to read a positional of an enclosing line, or comparison-like native
  snippets. I did not build either; the function-brane form works today.
- **`({x} 'abs)$`, a call by a null-characterized name.** `'name` is not a legal concatenation
  constituent (`expected <token>, found Apostrophe`, proposal `m2`/`m3`/`e7`). So function branes cannot
  be given the collision-checked `'` names that `'eq` has.
- **A loop deeper than about 7 iterations.** A limit of the stepper, not of the language. Not touched.

## 4. Decisions for the owner

The seven decisions Q-a to Q-g of [proposal.md](proposal.md) are still **unanswered**; I implemented the
proposal's recommendation as a DRAFT, so the following also stands on them (Q-a spelling and Q-b order
above all).

- [ ] **H1. Plain names or quoted names for function branes.** Options: (a) keep plain `abs`, `min`, `max`,
  `even`, `odd`, `divides`, `gcd`, `pow` (what is built; a user's own plain name silently shadows the
  system one, as `user_name_shadows_system_function` shows, and an unbound `min` in a user program now
  finds the system function instead of missing); (b) require a prefix such as `sys_abs`; (c) wait for `'name`
  as a call constituent so the unsteppable collision rule applies.
- [ ] **H2. Keep all eight, or fewer?** Options: keep as built; keep only `abs`, `min`, `max`, `even`, `odd`
  (no recursion); remove all function branes and keep only the three snippets.
- [ ] **H3. Positional or named arguments.** Built: positional (`({a, b} gcd)$`), the form `u01`/`u02`
  of FOOP-37 already use. Alternative: named (`({x = 3} abs)$`), which leaks caller names less but is longer.
- [ ] **H4. Promote `sum`, `fold`, `times`?** Options: no (current, because a counted loop reaches only
  about 7 iterations); yes under the names `sum`/`fold`/`times`; yes after the stepper's limits are
  reconsidered.
- [ ] **H5. `'mod` for negative operands and zero.** Built: truncating quotient, so -7 mod 3 = -1
  (sign of the dividend); zero divisor settles NK. Option: a floor-style (non-negative) remainder needs a
  different snippet (not written).
- [ ] **H6. Names of the three snippets.** `'lookup`, `'cond`, `'mod` (built); a program defining its own
  `'lookup`, `'cond` or `'mod` becomes unsteppable, as with `'eq`. Option: other names.
- [ ] **H8. Fix the test helper instead?** `unevaluated_statement_rendering` could pick the LAST line starting
  with `r =` (the program follows the system brane). Options: leave the helper and keep the `out` name
  (built); or change the helper (a one-line edit in `sequencer.rs`, outside my brief) and use any name.
- [ ] **H7. Is the DRAFT marker in `system.foo` enough, or should the draft names be behind a separate file
  (e.g. `system_draft.foo`) until ratified?**

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created. Records the DRAFT additions to `system/system.foo` (`'lookup`, `'cond`, `'mod`, eight
function branes), the per-case review of the 24 new `system/` einmo cases, the measured proposals not
built, and the owner decisions.
