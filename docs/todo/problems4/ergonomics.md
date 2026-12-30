# What was awkward writing 33 fourth-tier problems in Foolish (2026-12-29)

> **Correction (2026-12-29).** The counts in this file for "update temporaries" (`nX = ...; X = nX`) count programs
> that WRITE the temporary pair, not programs that NEED it. Rewriting all 146 ladder programs into the natural form
> and running both showed 35 of 132 convertible programs differ (32 silent wrong values, 3 no answer); 97 give
> identical answers. See `docs/todo/powers/simultaneous-update.md` (and its idioms: reorder the updates, or snapshot
> the old state in the function). Read the "temporaries" counts below as text, not need.

Same discipline as `docs/todo/problems3/ergonomics.md`: each item was met AFTER the program was written with what
exists; proposals are the smallest addition each awkwardness suggests, not decisions. Counts are of the 33 programs in
`foolish-ubca2/einmo_suite/input/problems4/`. **L** = a library brane (ordinary Foolish in `system`), **P** = needs a new
power, **D** = diagnostics (message, no semantics), **B** = a defect (see `defects/`). Nothing was built, and nothing
here changes a ruling of the owner.

## Ranking (programs affected, most first)

| Rank | Item | Programs | Group | Fix in one line |
|---|---|---|---|---|
| E1 | `nX = ...; X = nX` temporaries for every update of the loop state | 33 of 33 (every program has a `X = nX` pair; counted with the regular expression `\b([a-z0-9]+) = n\1\b`) | P: simultaneous rebinding in a call brane | calls read the pre-call values (same as problems3 E1) |
| E2 | A list is a hand-written `key = 1; value = ..; key = 2; value = ..` table; a growing or mutated list is `(mem {key = k; value = v})`, read backward | 19 (08 09 10 11 15 16 17 18 19 20 22 23 24 25 26 27 28 29 32: a table of rows keyed by place, or growing) | L: a `list` brane: `{1, 7, 3}` read as `xs#(i)`, `push`, `set` | a library brane with a computed index (not a new power: W1 works today) |
| E3 | A found-or-not test is a default row written in front of the table, `@({key = x; value = 0} t)?key=(x)&#1` | 6 (08 09 11 16 19 25; 11, 16 and 25 use it twice or three times) | L: `'member` or `'get_or` | `'get_or(table, key, default)` as a library brane |
| E4 | `'mod` pasted at the top | 11 (03 04 06 07 12 13 14 21 22 30 31; 13 and 26-style programs inline `n - n / b * b` instead) | L (already drafted) | `'mod` in `system` |
| E5 | Choices without `and` / `or`, nested tables of two rows for every condition (three conditions = three tables) | 12 (07 12 14 18 22 23 25 26 27 28 32 33) | L for `'and`/`'or`; P for a one-line `'cond` | `'and`, `'or` |
| E6 | The budget is shared by the whole program, so a case holds 2 to 5 statements; the depth wall (15 to 19) stops loops before the step budget | 10 cases cut (07 13 14 21 23 24 26 27 28 31, see progress.md "Cut to fit") | engine (not language) | say in the alarm what ate the steps (problems2/3 E2, E5) |
| E7 | A recursive function written as an inline statement is expanded at its definition: PREMBRIONIC everywhere, nothing says why | 1 incident (28), `inner = <<{...}>>` fixes it; 23 and 24 avoid it with tables | D / L | name the trap in the README, or quote automatically |
| E8 | A search on a call-supplied name in the key of another search, inside a program-level table: NK, or the outer name wins | 1 incident (27), pinned as d1 and d2 | B | see `defects/` |
| E9 | NK from an overflow deep in a loop is reported as `anchored index found no match` | 1 (33 at 5 / 121) | D | the cause that made the key NK (problems2 E6 again) |
| E10 | `{y = y}` forwarding a parameter loops; a function called with no argument is written `({} f)$` | 1 incident (23 draft) | D (pinned in problems2/defects/d1) | none new |

## E1 Simultaneous updates

Minimal (33, Egyptian fractions): `({t = (d + n - 1) / n; nn = n * t - d; nd = d * t; n = nn; d = nd; last = t} go)$`. Wanted:
`({n = n * ((d + n - 1) / n) - d; d = d * ((d + n - 1) / n); last = (d + n - 1) / n} go)$`, with every right-hand side
reading the values from before the call. Programs with four or more state names (18: seven names plus seven temporaries;
19; 32; 08, 09 with `nseen`) have more temporaries than state. Same item as problems3 E1 (22 of 32), problems2 E1 (30 of
31): 33 of 33 here (the temporaries are the loop's own counter in most of them).

## E2 and E3 Lists, and found-or-not

The two workarounds (candidates.md W1 and W2) are ordinary Foolish and work, but a newcomer cannot see them from the
README: 08's comment spends eight lines explaining them. What they cost to read:

* `@mem?key=(@mem?key=(pc + 1)&#1)&#1 + @mem?key=(@mem?key=(pc + 2)&#1)&#1` (20, Intcode: operand one is a read of a read);
* `@({key = x; value = 0} seen)?key=(x)&#1` for "the place of x, or 0" (08, 09, 11, 16, 19, 25).

Smallest additions, library only: `get(table, key)` and `get_or(table, key, default)` as `system` branes, and a `put` that
appends. The mutated list also tells the cost of a write: every write appends a row, so a read walks back over the
history; the 14-instruction Intcode and the 20-place Kolakoski are well inside the budget, so for these sizes the cost is
the loop count, not the table length.

Related and new: **no seen-set was needed in 22** (digit factorial chains), because the loops have period 1, 2 or 3, and a
WINDOW (the current term and the two before) detects every repeat. A general "seen" is W1 + W2; a window is cheaper
and shorter (22 and 18 use one). Worth a sentence in the README as the first resort.

## E5 Choices

12 (practical numbers) is five nested two-row tables for what Stewart's theorem says in two sentences (`verdict`, `tail`,
`divide`, `step`, `rows`). The structure repeats: a table whose rows are `'True` and `'False`, each holding the next table.
`'and`/`'or` would flatten it by one level, not remove it; a many-row `'cond` in one line would.

## E7 An inline recursive statement

Minimal (28, edit distance): `inner = {del = ({...} ed)$; ...}` where `ed` calls `jzero` calls `inner`: every statement
of the program prints PREMBRIONIC and the alarm is the ordinary step alarm, even for a statement that never reaches
`inner`. Tables (`rows = {key = 'True; value = ...}`) are read by `@`, which does not expand them. `inner = <<{...}>>`
quotes it. The same trap appeared in problems3 E10; this time the program had no table to hide behind.

## E8 d1 and d2 (defects, details in `defects/`)

d1: `row = {key = 'False; value = @ch~key=({@a~key=(1)&#1, b, 'gt}$)&#1}` with `a` supplied only by the call is NK. d2: the
same with `a` defined earlier in the program: the earlier `a` wins, silently. The workaround is to read `a` in the
function body. Both are old (the same on `c77b213b`). The cost: a program that mostly worked (27) printed an unrelated
`NK: anchored index found no match` three levels from the cause.

## What worked well (and was new)

- **W1 and W2** (candidates.md): a mutated list and a found-or-not test with nothing new in the language: Van Eck, the
  memory game, Intcode (a machine with memory), the trampolines (a list rewritten as it is walked).
- **Real puzzle examples run unchanged**: AoC 2018 d1, 2019 d1, d2, d4, 2020 d1, d10 (both parts), 2017 d5 (both parts),
  all with their published example inputs and answers.
- **Deep-ish structures at small size**: 25 checks an 8-queens placement, 07 nests a totient loop inside a chain loop,
  22 reaches 69 (a six-digit middle term) with a window.
- **Closed forms at huge size**: 03 reaches index 8191, 05 n = 100 000, 04 move 16 384, all in 13 to 17 iterations.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Added the correction note on the "update temporaries" counts (text, not need) after the
simultaneous-update proposal. Earlier history: `git log` on this file.
