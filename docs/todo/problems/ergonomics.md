# What was awkward writing 22 graded problems in Foolish (2026-12-24)

> **Correction (2026-12-29).** The counts in this file for "update temporaries" (`nX = ...; X = nX`) count programs
> that WRITE the temporary pair, not programs that NEED it. Rewriting all 146 ladder programs into the natural form
> and running both showed 35 of 132 convertible programs differ (32 silent wrong values, 3 no answer); 97 give
> identical answers. See `docs/todo/powers/simultaneous-update.md` (and its idioms: reorder the updates, or snapshot
> the old state in the function). Read the "temporaries" counts below as text, not need.

Same discipline as docs/todo/euler/ergonomics.md: each item was met AFTER the program was written with what
exists. Proposals are the smallest addition each awkwardness suggests, not decisions. Counts are of the 22
programs in `foolish-ubca2/einmo_suite/input/problems/`. Two groups: **L** = a library brane (ordinary Foolish
in `system.foo`, see the draft helpers `abs min max even odd divides gcd pow` and `'lookup 'cond 'mod` in
branch claude/foop-37-systemfoo-1346c51b, docs/todo/lookup-ergonomics/system-branes.md), **P** = needs a new power.
Nothing was built.

## Ranking (programs affected, most first)

| Rank | Item | Programs | Group | Fix in one line |
|---|---|---|---|---|
| P1 | Two-name updates need temporaries (`nn = ..; n = nn`); the obvious spelling is a silent wrong answer | 20 of 22 | P: simultaneous rebinding in a call brane | calls read the pre-call values |
| P2 | Every loop is table + function + `@rows~key=(...)&#1`; the staircase of tables for 3-way decisions | 22 (staircase: 01 11 14 16 20 21 22) | P: a conditional trigger (`'cond`) that costs no more than the table, and nests | see P2 |
| L1 | No modulo: `x - x / y * y` written out | 12 (01 02 03 05 06 12 13 14 16 17 20 22) | L: `'mod` | `{x, y, 'mod}$` |
| L2 | `is_prime` and "d divides n" are re-written from scratch | 3 here (14 16 22), 4 in euler/ | L: `prime`, `divides` | `({n} prime)$` |
| L3 | digit peel (`n / 10`, last digit) re-written | 4 (05 06 13 20), 2 in euler/ | L: `'digit_sum`-like helpers: `last_digit`, `digits_rev` | `({n} last_digit)$` |
| L4 | gcd and pow re-written | 2 (02, 18) | L: the draft `gcd`, `pow` | already drafted; see note |
| P3 | A list is `key = 1; value = ..` pairs, twice the text | 2 (10 11), more once lists are in | P: a list-to-table literal, or computed index `#(i)` | `items = {31, 7, 84}` read by `items#(i)` |
| P4 | The step budget, and one number for "too big" | all | P: engine | see P4 |
| P5 | A typo shows as NK or as ALARM, far from the cause | 3 incidents | P: diagnostics | see P5 |
| P6 | 64-bit only | none reached here | P: bignum | needed by Euler 13 16 20 25 48 at full size |

## P1 Simultaneous updates

Minimal (12, Josephus; 19 other programs here are the same): the step, `j` and `i` both change and `nj` reads `i`

```foolish
({nj = j + k - (j + k) / i * i; ni = i + 1; j = nj; i = ni} go)$
```

Wanted: `({j = j + k - (j + k) / i * i; i = i + 1} go)$`, every right-hand side reading the values from before
the call. As written, `j`'s statement would read the new `i` if `i = i + 1` came first, so it is silent wrong,
as euler/ergonomics.md E1 shows. Smallest fix: in a call brane, the right-hand sides read the caller's names.
20 of the 22 programs lose their `n..` temporaries (about a third of the loop line).

## P2 The loop is three pieces; three-way decisions are a staircase

Minimal (01, leap year): three tables chained, each row re-testing

```foolish
by4 = {key = 'True; value = 'True; key = 'False; value = 'False};
by100 = {key = 'True; value = 'False; key = 'False; value = @by4~key=({y - y / 4 * 4, 0, 'eq}$)&#1};
by400 = {key = 'True; value = 'True; key = 'False; value = @by100~key=({y - y / 100 * 100, 0, 'eq}$)&#1};
leap = {r = @by400~key=({y - y / 400 * 400, 0, 'eq}$)&#1};
```

Wanted (the shape `'cond` already has, one table, first true key wins):

```foolish
leap = {r = {{key = {y, 400, 'divides}$; value = 'True;
              key = {y, 100, 'divides}$; value = 'False;
              key = {y, 4, 'divides}$; value = 'True;
              key = 'True; value = 'False}, 'cond}$};
```

The seven programs with three or more tables (01, 11, 14, 16, 20, 21, 22) would each lose one or two named
tables. The cost measured in docs/todo/lookup-ergonomics/ is that `'cond` with a quoted recursive row reaches
fewer iterations than the table form, so this only helps once its step cost matches (engine matter, P4).
This is the same item as euler E2; here it is 7 of 22 for the staircase.

## L1 `'mod`; L2 `prime` and `divides`; L3 digit helpers

Minimal for L1: `{m - m / d * d, 0, 'eq}$` is how 14, 16, 22 test "d divides m". With the drafted branes:
`({d, m} divides)$` and `{m, d, 'mod}$`. Minimal for L2: the whole of 22's six-line `is_prime` is the same text
as euler/c07, p07 and p10. Minimal for L3: `n - n / 10 * 10` (last digit) and `n / 10` (drop it) in 05, 06, 13 and
20; proposal `last_digit` as a one-line brane, and a `digit_sum` that takes a function (the 20 happy
program is "digit_sum of squares", 13 is "digit_sum of cubes": one `fold_digits` with the function passed in
would give both; a function passed as an argument works, as the system-branes draft's `sum` shows).
Cost check: the drafted function branes were measured at one extra loop iteration per use; 20 (happy) is 1.1 s
now and would need a cheaper `'mod` to stay in budget (see P4).

## L4 gcd, pow

02 re-writes Euclid and 18 re-writes power; both exist in the draft system branes. The measured limit
(02: (987, 610) takes 8 s, (4181, 2584) alarms after 122 s) comes from the Euclid loop nesting, which
the library version does not change.

## P3 Lists

Minimal (10): the list 31, 7, 84, 19, 56 as written for the machine

```foolish
items = {key = 1; value = 31; key = 2; value = 7; key = 3; value = 84; key = 4; value = 19; key = 5; value = 56};
```

Wanted: `items = {31, 7, 84, 19, 56}` and `items#(i)` for the computed index (euler E7). A key table
with a computed key already works (`@items~key=(i)&#1`, used in 10 and 11), and so does binary search
over it, so this is a text and readability problem, and the missing power is only computed `#(i)`
on a plain brane (`d#(i)` fails today). It is what stands between us and H-99 problems 1-28, Euler 11 and 24.

## P4 The step budget

Measured, not new: every flat loop gives out near 15 iterations (07, 08, 09, 12, 17 at 15 to 17), a
loop that calls a loop gives out sooner (02 gcd 987 610 takes 8 s on the debug build, 4181 2584 alarms at 122 s). An exponential
tree (21 coin sums, 19 Ackermann) gives out at tiny sizes (n = 7; A(3, 1)). Non-tail recursion (04
Hanoi) gets 12 levels, more than a loop with the same body would get, since the table is read once per
level. No program here could be rescued by cleverness; this is the same item as euler E4, and each problem
above has its measured edge in progress.md.

## P5 Diagnostics: a typo looks like a hard problem

Three times a wrong program gave an unhelpful answer, each found by running a smaller input:

1. 21 (coin sums), first draft: missing the `c = 0` base case, so `ways` recursed to `c = -1` forever.
   The output is `ALARM: step budget exhausted`, the same message an honest too-big input gives
   (3 such inputs in this set), so the Foolisher cannot tell "wrong" from "big".
2. 22 (Goldbach), first draft: `~key=({x = p; d = 2} is_prime)$&#1` (the call not wrapped in parentheses)
   settled `NK: anchored index found no match`, which names a search failure, not a misplaced `$`.
3. 17, first draft: a helper statement `r2 = rr` inside the loop never read: no message at all (the program
   was simply wrong); it was found by reading, not by the tool.

Small additions: the alarm could say whether the depth or the step count was reached, and how deep the
calls were at that point (a count of 12 deep against 9999 steps says "big", a loop at depth 100 with
tiny steps says "forever"); no language power needed.

## Worked fine

- A call inside an argument brane of another call (20, 18: `({b = k; e = k; acc = 1} power)$` inside the
  sum loop) and `{n = n; acc = 0} squares` where the argument has the same name as the function's
  (works, though it looks as if it should be circular).
- A table with computed keys, `@items~key=(mid)&#1`, in a binary search; read by reference, one row ever runs.
- Unrelated base cases kept to the table form (04, 08, 14): the "table of two rows" is a conditional
  that reads well: `key = 'True; value = 0; key = 'False; value = ...`.
- Statement names with underscores print with a `ˍ` (the printer's choice) so names such as
  `want_true_for_2000` read differently on the screen than in the file; only a cosmetic point.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Added the correction note on the "update temporaries" counts (text, not need) after the
simultaneous-update proposal. Earlier history: `git log` on this file.
