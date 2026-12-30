# What was awkward writing 32 third-tier problems in Foolish (2026-12-29)

> **Correction (2026-12-29).** The counts in this file for "update temporaries" (`nX = ...; X = nX`) count programs
> that WRITE the temporary pair, not programs that NEED it. Rewriting all 146 ladder programs into the natural form
> and running both showed 35 of 132 convertible programs differ (32 silent wrong values, 3 no answer); 97 give
> identical answers. See `docs/todo/powers/simultaneous-update.md` (and its idioms: reorder the updates, or snapshot
> the old state in the function). Read the "temporaries" counts below as text, not need.

Same discipline as `docs/todo/problems2/ergonomics.md`: each item was met AFTER the program was written with what
exists; proposals are the smallest addition each awkwardness suggests, not decisions. Counts are of the 32
programs in `foolish-ubca2/einmo_suite/input/problems3/`. **L** = a library brane (ordinary Foolish in `system`),
**P** = needs a new power, **D** = diagnostics (message, no semantics). Nothing was built, and nothing here
changes a ruling of the owner.

## Ranking (programs affected, most first)

| Rank | Item | Programs | Group | Fix in one line |
|---|---|---|---|---|
| E1 | `nX = ...; X = nX` temporaries for every update of the loop state | 22 of 32 (all but the 10 without a loop) | P: simultaneous rebinding in a call brane | calls read the pre-call values (same as problems2 E1) |
| E2 | `'mod` pasted at the top | 12 (04 07 11 12 17 18 19 23 26 27 28 29) | L: `'mod` as a system name (already drafted) | none |
| E3 | Many-way and conjunctive choices: `'cond` with a row per case, or arithmetic standing in for `and` | 8 (02 03 04 07 08 17 27 29) | L for `'and`/`'or`; P for a `'cond` that does not need `<<...>>` and `$` in every user | `'and`, `'or`; one-line `'cond` spelling |
| E4 | Digit peeling (`n mod 10`, `n / 10`, a `dsum` loop) written again and again | 6 (11 12 23 26 29 32; three of them carry a whole `dsum` loop) | L | `digit_sum`, `last_digit`, `drop_digit` library branes |
| E5 | The budget is shared by the whole program, so a case holds 3 to 5 statements | 6 cut (18 25 26 27 28 29) | engine (not language) | say in the alarm what ate the steps (problems2 E2) |
| E6 | A value search that misses is NK, and nothing can select on NK | 1 (30), AoC 2020 day 1 and Ulam-style searches in the candidates | P: a "found?" test | `report~?=(v)` as a boolean, or a `'maybe` brane |
| E7 | A function that needs the same two-way helper twice stops the program | 1 incident (08), pinned as d1 | defect | see defects/d1 |
| E8 | `@{...}` where `<<...>>` is needed gives no message | 1 incident (02), pinned as d2 | D | see defects/d2 |
| E9 | An integer square root had to be counted up by a loop | 1 (25) | L: `isqrt` brane | a library `isqrt` (the problems/09 bisection, tidied) |
| E10 | Recursive rows inside an inline `'cond` table recurse eagerly | 1 incident (09 draft) | D / L | name the table, or quote each recursive value |

## E1 Simultaneous updates

Minimal (10, Lucas): `({na = b; nb = a + b; nk = k - 1; a = na; b = nb; k = nk} go)$`. Wanted:
`({a = b; b = a + b; k = k - 1} go)$`, every right-hand side reading values from before the call. 14 (Padovan) needs
seven names for three, 22 (Farey walk) ten for five, 25 (continued fraction) a long line of arithmetic for `nd`
and `na` because `nm` cannot be reused. Same item as problems P1 and problems2 E1: 22 of 32 here, 52 of 63 in the
two ladders so far.

## E2 and E4 `'mod` and digit helpers

12 programs begin with `'mod = <<#-2 - #-2 / #-1 * #-1>>;`. Three programs (11 digital root, 12 Harshad, 26 Smith)
each carry their own 6-line `dsum` loop with an accumulator; 11 and 26 also need it as a function inside another
loop (a nested call). Library fix, no semantics: `digit_sum` in `system`, written once. The nested use worked
without trouble (11: 627615 takes two outer rounds of a six-digit inner loop).

## E3 Choices

Minimal (03, triangle kind) has no `and`: equilateral is "a = b and b = c", written as
`{(a - b) * (a - b) + (b - c) * (b - c), 0, 'eq}$` (a sum of squares is 0 only when both terms are), and isosceles
as a product `(a - b) * (b - c) * (a - c)` equal to 0. It reads, but only after a comment, and a newcomer would
reach for `and`. 04 (coin piles) is a `'cond` with three `'False` rows because "all three hold" is an `and`.
`'cond` also needs, in every function, `r = <<{{rows}, 'cond}$>>`: the quotes and the `$` are boilerplate that
appears in 8 programs and gets wrong silently (E8).

## E5 The shared budget

27 (sum of multiples) holds two statements: a three-factor test per number costs about as much as the whole
budget allows for 14 numbers, and a second statement of 10 numbers alarmed. 26 (Smith) holds 22, 4, 21; 13 and 27
alarm as the fourth statement. 25 holds three values of N, whose steps total 10. The reader has no way to tell, from
`ALARM: Iteration exceeded 9999` and a statement printed back unresolved, whether the statement is too big or an
earlier one used the steps up. Smallest help: name the statement that crossed the limit and the total spent by
each `want_` (a count the stepper already has).

## E6 A miss in a value search

30 (AoC 2020 day 1): `report~=(2020 - 1721)` is 299, but `report~=(2020 - 979)` is
`NK: anchored search found no match`, correct by FOOP-23 and exactly what makes "try every entry" impossible
to write: an NK key cannot be selected on by a table (problems2 E6 again). Smallest addition: a boolean form
of the search ("is there a statement of `report` with this value"), or a library `'maybe`. Ulam numbers, Ludic
numbers and the other "is this in the list I am building" problems in candidates.md need the same thing plus
a growing list.

## E7 d1 and E8 d2 (defects, details in `defects/`)

d1 cost an hour: the same function body passes alone and stops the program once a sibling function with the
same shape is defined, and the alarm says only "Iteration exceeded 9999", the same words as an honest too-big
input. d2: a mis-spelled `'cond` (an `@` where `<<...>>` is needed) leaves the call unresolved with no message
at all. Both are cheaper to find if the engine says why it stopped (E5).

## What worked well (and was new)

- **Nested calls inside loops**: 11 (digit sum inside a persistence loop), 26 (digit sum inside a factor loop),
  23, 25 and 32 call functions from the loop body without trouble after the FOOP-37 nested-call repair.
- **Value search as a table lookup**: 30's `report~=(2020 - x)` reads like the puzzle.
- **Closed forms, tiny programs**: 01, 05, 08 are one or two lines of arithmetic; 06 (trailing zeros) is a six-line
  loop that reaches 10 ** 11.
- **Largest answer so far**: 20 solves Euler 100 at its real bound, with the 15-step recurrence that fits
  the depth, and 25 reaches sqrt 61 (period 11).
- **64-bit care**: 05 at k = 10000 and 13 at the 64-bit edge give exact answers, and the next size up is
  `NK: integer overflow`, loud and correct.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Added the correction note on the "update temporaries" counts (text, not need) after the
simultaneous-update proposal. Earlier history: `git log` on this file.
