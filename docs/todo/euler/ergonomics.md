# What was awkward writing Euler in Foolish (2026-12-24)

> **Correction (2026-12-29).** The counts in this file for "update temporaries" (`nX = ...; X = nX`) count programs
> that WRITE the temporary pair, not programs that NEED it. Rewriting all 146 ladder programs into the natural form
> and running both showed 35 of 132 convertible programs differ (32 silent wrong values, 3 no answer); 97 give
> identical answers. See `docs/todo/powers/simultaneous-update.md` (and its idioms: reorder the updates, or snapshot
> the old state in the function). Read the "temporaries" counts below as text, not need.

Discipline: every item below was met after the program was written with what exists (two ways where
two exist: the mark-free lookup table read with `@`, and the `'cond` / `'mod` snippets). The proposals are
the smallest addition each awkwardness suggests, not decisions; none is needed to make the 28 cases
run. Counts are of the 28 programs in `foolish-ubca2/einmo_suite/input/euler/`.

## Ranking (programs shortened, most first)

| Rank | Item | Programs hit | Proposal in one line |
|---|---|---|---|
| E1 | State updates need temporaries, and the obvious spelling is a SILENT wrong answer | 27 | a call brane's statements all read the values from BEFORE the call |
| E2 | Every loop is a lookup-table brane plus a function brane plus `@rows~key=(…)&#1` | 28 | one `'cond`-like trigger that the table form can use from outside, with no per-step cost |
| E3 | No modulo operator | 22 | system `'mod`, or an operator; measured cost of `'mod` is one loop iteration |
| E4 | The step limit | 28 | (engine; being fixed elsewhere); measurements below |
| E5 | A helper statement that calls a function spins at its definition | 1 (p04) | none needed if E2 lands; otherwise document "put calls in rows" |
| E6 | No larger-of / smaller-of | 3 | system `'max` and `'min` snippets |
| E7 | No list, no computed index, no remove-the-i-th | 5 not written or contorted | a way to index a brane by a computed number |
| E8 | No memoisation of calls | 1 (p18) | nothing small; noted |
| E9 | 64-bit only, and overflow PANICS the VM | 5 | an overflow error value (NK) instead of a panic; bignum is a separate project |

## E1 State updates need temporaries; the natural spelling is silently wrong

Wanted (Fibonacci step, the swap is the point):

```foolish
rows = {key = 'True; value = a; key = 'False; value = ({a = b; b = a + b; i = i - 1} go)$};
go = {r = @rows~key=({i, 0, 'eq}$)&#1};
want_fib = ({a = 1; b = 1; i = 5} go)$;
```

Result: `16`, not `8`. The second statement reads the NEW `a` (`a = b` has already been joined), so it is
`b = b + b` and the program doubles. No alarm, no NK: a silent wrong value, and it only shows if the
Foolisher knows the answer. The working form, used in 27 programs, introduces one temporary per
statement that depends on another updated name:

```foolish
({na = b; nb = a + b; ni = i - 1; a = na; b = nb; i = ni} go)$
```

(Single-name updates are fine, e.g. `{n = n - 1}`; two-name updates that read each other are not.)
Small addition: in a call brane (the `{...}` before a function name), every right-hand side reads the
caller's/definition's value of the names it redefines, i.e. simultaneous rebinding. Then
`{a = b; b = a + b; i = i - 1}` would be correct and 27 programs lose a third of their loop line.

## E2 Every loop is three pieces

Minimal program (`p25_first_fibonacci_with_digits`): the table `rows`, the function `go` whose only
statement is the search into the table, and the call:

```foolish
rows = {
	key = 'True; value = ({na = b; nb = a + b; ni = i + 1; a = na; b = nb; i = ni} go)$;
	key = 'False; value = i
};
go = {r = @rows~key=({b, 100, 'lt}$)&#1};
```

Wanted: one statement that says "when the test is true do this, otherwise that", with the function brane
being the thing written once.

```foolish
go = {{key = {b, 100, 'lt}$; value = <the step>; key = 'True; value = i}, 'cond}$;
```

The second way, `'cond` (docs/todo/lookup-ergonomics/proposal.md), exists today and is the shape wanted,
but it is half as deep: the same Fibonacci loop reaches index 10 (b < 50) with `'cond` and quoted rows
(`<<…>>`), and index 17 (b < 1000) with the table read as `@rows`. Euler 1 written with `'cond`
(`future_exercise_inputs/project_euler/e1_cond2.foo`) does not finish for below 10, while the table form
does for below 14. So the mark-free table is what all 28 programs use; it works, and is wordy.
Small addition: the `'cond` trigger with the cost of the table form (this is engine work, E4), and the
`@` reference taking a table from outside. The proposal's note that `'cond` with the table outside
(`@rows`) alarms (`n4`) is still true.

## E3 No modulo

Minimal: `x - x / y * y` appears in 22 programs, each with a comment saying what it is.
The snippet `'mod = <<#-2 - #-2 / #-1 * #-1>>`, used as `{b, 2, 'mod}$`, works: p02 written with it gives
the same answers, but its bound drops from 2000 to 1000 (one more `$` brane per test costs about an
iteration). Small addition: a system-level `'mod` (or `%`) that is a single step; it would shorten
the 22 programs' tests by half and remove the explaining comment.

## E4 The step limit (measured, for the record)

Every program above stops at about 15 loop iterations, because one iteration is about 600 steps and the
step limit is 9999. Examples: Euler 1 to n = 13, Euler 2 to 2000 (16 terms), Euler 6 to 16, Euler 15 to
16 by 16 (it would fit 64 bits at 20), digit sums up to 16 digits, binary to 16 bits. Euler 5 to 12 takes
95 s for n = 13 on the debug build before it alarms (the Euclid loop nests, so the root-descent cost
is quadratic, as docs/todo/async-fvm/measurements-2026-12-18.md says). It is the only item here that
no program can work around.

## E5 A helper that calls a function spins at its definition

Minimal (`p04`): a plain statement outside the loop that calls `rev` with a waiting argument

```foolish
rev = ...;   !! a loop, as above
is_palindrome = {({n = a * b; acc = 0} rev)$, a * b, 'eq}$;   !! a and b are not known yet
```

runs until `ALARM: step budget exhausted`, while the same text quoted (`<<…>>`) or placed inside a
table row (only the selected row runs) is fine. Statements that only compare or do arithmetic on waiting
names (`term = ...` in p01) wait harmlessly; it is the CALL on a waiting argument that spins. Only p04 hit it (its palindrome test had to move into a table row); the other programs call
functions only inside rows or inside a function body that is called, never in a bare outer statement. Small addition: a call whose argument is waiting should wait, not
step the callee (this is likely an engine matter rather than a language one).

## E6 No larger-of

`larger_rows = {key = 'True; value = x; key = 'False; value = y}` plus a function, in p04, p08, p18.
Small addition: system `'max` / `'min` in the shape of `'mod`: `{x, y, 'max}$`.

## E7 No computed index

Wanted: the i-th digit, the i-th row of a triangle, "remove the i-th remaining element" (Euler 24, not
written because of it), the 2-D neighbour (Euler 11, not written). What exists: a key table
(`letters~key=(n)&#1` in p17, `10 * r + c` as the key in p18), which works but must be spelled out
cell by cell. `d#(i)` fails today (known). Small addition: `#(expression)` for the computed index, or a
fold helper for walking a brane. This is the most common reason a problem was not written (11, 13, 22,
24); it is not the first reason a written one is long.

## E8 No memoisation

p18 with five rows of triangle makes 31 calls (every call recomputes), which is past the step limit;
four rows (15 calls) works. Euler's own triangle has 15 rows. A bottom-up row-by-row fold would fit, but
needs E7. Nothing small proposed.

## E9 64-bit only, and overflow panics

`c03_power` with 2 ** 40 by repeated squaring panics the VM (`attempt to multiply with overflow`,
`fvm_storage.rs:1778`, debug build): the last squaring `b * b` is not even needed by the answer. A
Foolish program cannot catch it. Euler 13, 16 (e = 1000), 20 (100!), 25 (1000 digits) are written at small
sizes only; they need bignum or digit lists. Small addition for the panic: arithmetic overflow settles NK
(or an alarm) instead of panicking; the bignum question is a separate project.

## Not an awkwardness (worked fine)

The lookup-table idiom as a conditional (`@rows~key=(…)&#1`) reads well once seen: p18 uses it for the
recursion base case and p07 for a three-way choice with two small tables. Key/value tables as data
(`letters`, `days`, `triangle`) read like the problem statement. Composition of functions
(`({n = ({e = 15; acc = 1} power)$; acc = 0} digit_sum)$` in p16) works, including a call inside the
argument brane of another call.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Added the correction note on the "update temporaries" counts (text, not need) after the
simultaneous-update proposal. Earlier history: `git log` on this file.
