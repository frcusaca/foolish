# What was awkward writing 31 next-tier problems in Foolish (2026-12-24)

> **Correction (2026-12-29).** The counts in this file for "update temporaries" (`nX = ...; X = nX`) count programs
> that WRITE the temporary pair, not programs that NEED it. Rewriting all 146 ladder programs into the natural form
> and running both showed 35 of 132 convertible programs differ (32 silent wrong values, 3 no answer); 97 give
> identical answers. See `docs/todo/powers/simultaneous-update.md` (and its idioms: reorder the updates, or snapshot
> the old state in the function). Read the "temporaries" counts below as text, not need.

Same discipline as docs/todo/problems/ergonomics.md: each item was met AFTER the program was written with what
exists, and the proposals are the smallest addition each awkwardness suggests, not decisions. Counts are of the
31 programs in `foolish-ubca2/einmo_suite/input/problems2/`. **L** = a library brane (ordinary Foolish in
`system.foo`), **P** = needs a new power, **D** = diagnostics (message, no semantics). Nothing was built.

## Ranking (programs affected, most first)

| Rank | Item | Programs | Group | Fix in one line |
|---|---|---|---|---|
| E1 | `nX = ...; X = nX` temporaries for every update of two names | 30 of 31 (all but 12, which has no loop) | P: simultaneous rebinding in a call brane | calls read the pre-call values (same as problems P1) |
| E2 | The depth wall: every flat loop stops at 16 iterations, and the step budget is shared by the whole program | all 31 (cases cut to fit: 24 25 27 28 30) | P: engine | see E2 |
| E3 | `'mod` is pasted into 19 programs; digit and base peels (`n / 10`, `n mod b`) are re-written in 15 | 19 and 15 | L: `'mod`, `digits` helpers | `'mod` as a system name (already drafted) |
| E4 | Three-way and conjunctive decisions are a staircase of named tables (3 to 7 tables) | 11 (14 17 21 22 25 26 27 28 29 30 31) | L for `and`/`or`; P for `'cond` cost | `'and`, `'or`; cheaper `'cond` |
| E5 | A table of 10 values read by digit is 20 statements | 4 (08 11 19 20) | P: computed index, or sugar for a list | `weights = {1, 7, 49, ...}` read as `weights#(d)` |
| E6 | A failure far from its cause: `NK: anchored index found no match` hides "the call needs parentheses" and "boolean `eq` is NK" | 3 incidents (20, 21, 13 drafts) | D | see E6 |
| E7 | min/max/abs re-written (Kaprekar routine: 4 calls of two helpers per step) | 1 here, 3 in problems/ | L: `min`, `max` (already drafted) | none |
| E8 | A loop that needs its first element peeled: the start state is written by hand | 1 (23 look-and-say) | L/P: none cheap | see E8 |
| E9 | Dangling name `n = n`: a function forwarding its own parameter loops | 1 incident (13, wrapper), pinned as a defect | defect | see defects/d1 |

## E1 Simultaneous updates (the same item as problems P1)

Minimal (03, Fibonacci):

```foolish
({na = b; nb = a + b; nk = k - 1; a = na; b = nb; k = nk} go)$
```

Wanted: `({a = b; b = a + b; k = k - 1} go)$`, every right-hand side reading the values from before the call.
Several programs update four or more names per step (16 modular inverse: four names and five temporaries;
23 look-and-say: five names), so the temporaries are over half of the loop line. Only 12 (no loop) is free of them.

## E2 The wall is depth, then cumulative steps

Measured here, not new in kind but new in two details:

- The 16-iteration wall is **depth**: a loop whose body costs nothing (`t = k`) and one whose body does four
  `'mod` reads reach the same 16. Cost per iteration moves only the step budget.
- `MAX_STEPS` is **cumulative over the program**. A statement that passes alone fails as the third `want_`: six
  10-iteration loops pass in one brane, the seventh alarms. Five cases had to be cut for it, and nothing in
  the message says which statement ate the budget (the first unfinished one is shown, not the expensive one).
  The Foolisher cannot tell "this is too big" from "something before it was".

Smallest additions: say in the alarm whether depth or steps ended the run and where the steps went;
or a per-statement budget. No language change.

## E3 `'mod` and digit helpers

Minimal (14, Moebius): `{{m, d, 'mod}$, 0, 'eq}$` in three places; the same pair of lines
`'mod = <<#-2 - #-2 / #-1 * #-1>>;` at the top of 19 programs. Digit peel: `n - n / 10 * 10` and `n / 10` in
05 06 07 08 19 20 23 24 25. As library branes: `'mod` as a system name (the drafted `'mod` already exists on
the systemfoo branch) and a `last_digit`/`drop_digit` pair, or one `fold_digits` taking a function.
Cost check, measured: a program of independent statements runs out of budget between 400 and 800 inline
`x - x / y * y` statements and between 200 and 400 `'mod` statements, so `'mod` costs about twice the
inline form as a statement. In a flat loop the choice makes no difference (both stop at 16); but see defect d3.

## E4 Tables as a staircase; no `and`/`or`

Minimal (21 Kaprekar number): "the parts add to n AND the right part is not zero" is two tables:

```foolish
nonzero = {key = 'True; value = 'True; key = 'False; value = ({nk = k * 10; k = nk} go)$};
hit = {key = 'True; value = @nonzero~key=({{sq, k, 'mod}$, 0, 'gt}$)&#1; key = 'False; value = ({nk = k * 10; k = nk} go)$};
```

Wanted: `key = {{sum, n, 'eq}$, {r, 0, 'gt}$, 'and}$`. My first draft wrote the conjunction as
`{ {a, n, 'eq}$, {r, 0, 'gt}$, 'eq}$` and got `NK: comparison: non-integer operand` (the comparison
operators take integers: the message is right; the program was wrong). 11 programs have three or more
`key = 'True` tables (31 has 7, 26 and 29 have 5), and 12, 17, 21, 24, 25, 29 each have an "and" written
as two nested tables. Fix: `'and`, `'or` library branes on two booleans (a table each); the rows then
still cost one brane per use, so this is a library fix only if `'cond` also gets cheaper
(docs/todo/lookup-ergonomics/system-branes.md measured `'cond` with quoted recursive rows below the table form).

## E5 A table by digit

Minimal (08 digit factorials): ten factorials need `key = 0; value = 1; key = 1; value = 1; ...`, twenty
statements and two lines of source, read by `@fact~key=(d)&#1`. Same in 11 (Zeckendorf: ten Fibonacci
numbers), 19 (weights 7**d), 20 (bits 2**d). Wanted: a list literal and a computed index, `fact#(d)` on
`{1, 1, 2, 6, ...}`. `#(i)` fails today (problems/ergonomics.md P3); this is a text problem and, for loops
over a list, a power problem. 4 programs here, 2 in problems/.

## E6 Failures far from their cause

Three incidents, each found by running a smaller input:

1. 20 (circular prime), first draft: `key=({x = n; d = 2} is_prime)$&#1`, the call not wrapped in parentheses,
   settles `NK: anchored index found no match` (same as problems P5-2). The message names the search, not
   the misplaced `$`.
2. 21 (Kaprekar number), first draft: the comparison of two booleans is NK with the right reason
   (`comparison: non-integer operand`) on the middle statement, and the table that selects with it shows
   only `anchored index found no match`; the reason is on another line of the output. No cause is carried
   to the table.
3. 13 (pentagonal), first draft: a wrapper function forwarding `n = n` (defect d1) gives `ALARM`, the same
   word as an honest too-big input (see E2).

Small additions: carry the key's NK reason into "anchored index found no match", so the output says
"key was NK: comparison: non-integer operand"; make the alarm name depth against steps.

## E7 min and max

30 (Kaprekar routine) needs the largest and smallest of three digits: `bigger`, `smaller`, `max2`, `min2` and a
nest of four calls per step. The drafted `min` and `max` function branes of the systemfoo branch would replace `max2` and `min2`
but not the four calls per step; those calls are what make defect d3 bite.

## E8 First element of a loop

23: the look-and-say walk keeps the digit of the current run, so the first digit has to be taken before the
loop, written in the case: `{n = 1211 / 10; cur = 1211 - 1211 / 10 * 10; cnt = 1; acc = 0; place = 1}`. The
sentinel alternative (cur = 0, cnt = 0) breaks the place counter. No small addition: it is the shape of the
problem; a `fold` that takes the first element as its seed would give it, which is the same item as lists (E5).

## What is pinned as a defect or a cost cliff

- `defects/d1_forwarded_parameter_loops.foo`: a function that forwards a parameter it received from its caller,
  under the same name (`wrap = {r = ({n = 9 * n} id)$}` called as `{n = 3} wrap`), never settles. WRONG
  BEHAVIOUR (expected 27). `d2` is the same wrapper with the name changed, and works.
- `defects/d3_mod_in_loop_body_cliff.foo`: one Kaprekar step with `'mod` for two digit reads in the body
  exhausts the step budget on its own; with the same digits written inline the whole routine fits.
  Not a wrong value; a cost cliff of more than 4 times that no flat loop shows.

## Worked fine

- A call of a function brane inside an argument brane (`x = ({x = a; y = b} max2)$` in 30, `{n = m; ...} reverse` in 24).
- Names and values carried through a pair of calls (16: the extended Euclid state, 8 names, six statements per step).
- 64-bit care: a product kept below 2^63 by reduction (15) works; the unreduced product is `NK: integer overflow`
  at the right size (3037000500 squared), so the failure is loud and correct.
- Self-updating counters (`i = i + 1` written without a temporary, 22) work when no later statement in the same
  argument brane reads `i`; the silent-wrong-answer rule (problems P1) is about the other case.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Added the correction note on the "update temporaries" counts (text, not need) after the
simultaneous-update proposal. Earlier history: `git log` on this file.
