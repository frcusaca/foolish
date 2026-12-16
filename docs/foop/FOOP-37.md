---
foop: D73
title: Deferral by use case — what the SF-style marks must do for calls, conditionals, counting and recursion
author: Claude Code / claude-fable-5-2 (directed by the human)
status: Draft
type: Standards
created: 2026-12-15
phase: phase-4
supersedes: []
begun: [ ]
---

# FOOP-37: Deferral by use case

FOOP numbering is little-endian; the full rules live in `foop.md` at the repository root — **read it
before creating or editing a FOOP.** The `foop:` field is the big-endian sort key (`D73`, file
`FOOP-37.md`, following FOOP-27's 72).

> **This is a working draft for iteration with the human.** Part I (the use cases and their measured
> results) is fact. Part II (the rules) is a proposal, and every rule in it is marked *proposed* until the
> human rules on it. There is no plan file yet; one is written when Part II is settled.

## Abstract

Foolish writes functions, conditionals and loops with one device: an expression is **marked** so that it
does not evaluate where it is written, and evaluates later, where the brane holding it is **used**. This
FOOP specifies what the SF-style marks (`<…>`, `<<…>>`, and FOOP-26's proposed `<<<…>>>`) must do, and
it does so **starting from use cases**: a ladder of seventeen small programs, from "call a function with
one argument" up to Project Euler 1, each with the result it should produce and the result
`foolish-ubca2` produces today.

Measured on `jia` at `cc521b37` (2026-12-15), **nine rungs of the ladder already work**, among them
function call by pre-concatenation, named parameters, partial application and a function calling a
function. The failures fall into **four separate classes**, and only one of them is the question FOOP-26
handed to this FOOP ("when does a mark come off"). The others are a statement that never settles, a value-search defect, and calls nested in arguments,
one of which settles on a wrong value without any alarm. The counting program meets two of them at once.

Part II then specifies each of the three marks **stage by stage through a FIR's life** — initialization,
stepping, constanic, and recoordination — as it is today and as proposed (human, 2026-12-15).

This FOOP is the "brane-depth mark remover" that FOOP-26 §2 names and leaves to "its own FOOP". The
strip budget of the FOOP-55 branch is not revived (human, 2026-09-02 and again 2026-12-15).

## The two marks in one picture (human, 2026-12-16)

- **SFF `<<…>>` is a literal quote**, like `'stuff'` in bash. What is inside is carried as written and
  nothing in it is looked up, until it is used somewhere else.
- **SF `<…>` is shipping in suspension.** One component is built on top of Everest, another at the
  bottom of the ocean — completely different environments — and both are assembled on the moon. Each
  arrives exactly as it was constructed, shipped in suspension. Nothing happens until they have been
  coordinated on the moon; then time resumes and all heck breaks loose.

In the terms of §4 and §5: the quote is "unanchored searches beneath an SFF do not scan here", the
suspension is "the copy an SF takes keeps every state", and the moon is the joined brane of a
concatenation, where the copy is reset and everything steps.

## Motivation

The FOOP-55 branch spent 113 commits trying to make Euler 1 and fibonacci run and ended with both at
`NK(ITERATION-EXCEEDED)`; no smaller recursive program settled either. FOOP-26 re-specified its results
for `foolish-ubca2` but says plainly that Euler 1 stays blocked after it, on the mark question. The
chain FOOP-07 → FOOP-46 → FOOP-26 therefore completes without reaching the goal it exists to serve.

Two things were missing. First, nobody had written down what the marks are *for* as a list of programs
with expected answers, smallest first; the only targets were the two largest programs, which fail for
several reasons at once. Second, the one design ever implemented (the strip budget) was rejected because
the required mark depth "is not derivable by reading the source".

After this FOOP, a Foolisher can read a program and say, from the source alone, when each marked
expression will evaluate; and the ladder below is the executable statement of that.

# Part I — The use cases (measured)

## §1. Vocabulary

- **Call** — concatenating an argument brane in front of a brane: `{3, 4} add`. The human's phrase:
  *function call by pre-concatenation of parameters*.
- **Parameter** — a marked search inside the called brane that finds its value among the statements the
  call put in front of it. **Positional**: `<<#-1>>`. **Named**: `<<p>>`.
- **Selection** — choosing one row of a table by value: `tbl~key=(c)&#1` finds the statement `key = c`
  and takes the statement after it.
- **Use** — any act that copies a brane or a statement's value into a new context: a call, a selection,
  a plain reference by name (`alias = m`), an extraction (`x$`).

## §2. The ladder

Every program below was run on `jia` @ `cc521b37` with `foolish-cli run`. **Expected** is a proposal
(the expectation is the human's call); **Today** is measured.

| # | Use case | Program | Expected | Today |
|---|---|---|---|---|
| U1 | Call, one positional parameter | `{ m = {r = <<#-1>> + 1}; x = {3} m; y = x$; }` | `y = 4` | ✅ `4` |
| U2 | Call, two positional parameters | `{ m = {r = <<#-2>> + <<#-1>>}; x = {3, 4} m; y = x$; }` | `y = 7` | ✅ `7` |
| U3 | Call, named parameters | `{ m = {r = <<p>> + <<q>>}; x = {p=3; q=4} m; y = x$; }` | `y = 7` | ✅ `7` |
| U4 | Parameters bound to names, marked use | `{ m = {a=<<#-2>>; b=<<#-2>>; r = <<a + b>>}; x = {3, 4} m; y = x$; }` | `y = 7` | ✅ `7` |
| U5 | Parameters bound to names, unmarked use | `{ m = {a=<<#-2>>; b=<<#-2>>; r = a + b}; x = {3, 4} m; y = x$; }` | `y = 7` | ❌ **H** — `r` never settles |
| U6 | A function passed along by name, positional | `{ inc = {r = <<#-1>> + 1}; alias = <inc>; x = {3} alias; y = x$; }` | `y = 4`; the plain `alias = inc` is NK by design (ruling R2) | ✅ `4`; plain form NK |
| U7 | A function passed along by name, named | `{ m = {r = <<p>> + 1}; alias = m; x = {p=3} alias; y = x$; }` | `y = 4` | ✅ `4` |
| U8 | Partial application, named | `{ add = {r = <<p>> + <<q>>}; inc = {p=1} add; y = ({q=5} inc)$; }` | `y = 6` | ✅ `6` |
| U9 | Partial application, positional | `{ add = {r = <<#-2>> + <<#-1>>}; inc = {1} add; y = ({5} inc)$; }` | **NK** — bad code (ruling R1); partial application is written with names (U8) | NK, as ruled |
| U10 | Function calls function | `{ inc = {r = <<p>> + 1}; twice = {t = <<({p = q} inc)$>>; u = <<({p = t} inc)$>>}; x = {q=3} twice; y = x$; }` | `y = 5` | ✅ `5` |
| U10a | Calls one per statement (the human's example, unrolled) | `{ a = {p1=<<#-2>>,p2=<<#-2>>; <<p1+p2>>}; i = ({3,4} a)$; j = ({2, i} a)$; u = ({1, j} a)$; }` | `u = 10` | ✅ `10` |
| U10b | Calls nested in arguments (the human's example, 2026-12-15) | `{ a = {p1=<<#-2>>,p2=<<#-2>>; p1+p2}, u = ({1, ({2, ({3,4} <a>)$} <a>)$} <a>)$ }` | `u = 10` | ❌ **H** as written; with `<<p1+p2>>`, **C** — NK |
| U10c | Calls nested in arguments, named parameters | `{ a = {<<p1>> + <<p2>>}, u = ({p1 = 1; p2 = ({p1 = 2; p2 = ({p1 = 3; p2 = 4} a)$} a)$} a)$; }` | `u = 10` | ❌ **C** — `8`, silently wrong |
| U11 | Selection, outside any function | `{ n = 0; tbl = {key = 'True; value = 0; key = 'False; value = 7}; r = tbl~key=({n, 0, 'eq}$)&#1; }` | `r = 0` | ✅ `0` |
| U12 | Selection inside a function | `{ f = {tbl = {key = 'True; value = 0; key = 'False; value = 7}; r = <<tbl~key=('False)&#1>>}; y = ({n = 0} f)$; }` | `y = 7` | ❌ **S** — NK |
| U13 | The row not selected stays unevaluated | `{ boom = 9; tbl = {key = 'True; value = 0; key = 'False; value = <<boom>>}; t2 = tbl; boom = 1; v = t2.value; }` | `t2`'s row still `<<boom>>`; `v = 1` | ❌ **D** — row became `9`; `v = 9` |
| U14 | Counting: count down to zero | see §2.1 | `y = 0` | ❌ **S** (and **D** once S is fixed) |
| U15 | Accumulating: sum 1..n | to be written once U14 runs | `sum(4) = 10` | not runnable |
| U16 | Recursion in the selected row: fibonacci | to be written once U14 runs | `fib(5) = 5` | not runnable |
| U17 | Project Euler 1, bound 10 then 1000 | `future_exercise_inputs/project_euler/1.foo.disabled` | `23`, then `233168` | ❌ does not parse (line 21, `$=`) |

Variants measured alongside, which sharpen the classes: U10 with the two calls left unmarked hangs
(**H**); U10 with positional parameters settles NK at `twice`'s definition (**D**); the nested-mark alias
from FOOP-26 §2 (`A = <{abcd = 1; deep = << <<#-2>> >>}>; B = A; C = B;`) settles NK at `B` (**D**).

### §2.1 U14 — the counting program

```foolish
{
	down = {
		tbl = {
			key = 'True;  value = 0;
			key = 'False; value = <<({n = n - 1} down)$>>
		};
		r = <<tbl~key=({n, 0, 'eq}$)&#1>>
	};
	y = ({n = 2} down)$;
}
```

Reading: `down` is called with `n`. It selects a row by whether `n` equals 0. The `'True` row is the
answer `0`. The `'False` row calls `down` again with `n - 1`, and is marked so that it evaluates only if
it is the row selected. Expected: `y = 0`, after three calls. Today: iteration limit exceeded, with `y`
still `BRANING`, for `n = 2` and for `n = 0` alike. The definition of `down` itself settles. The same
program with a plain `7` in place of the recursive row gives NK (class S), so S is met first; D is the
prediction for what remains once S is repaired.

## §3. The four failure classes

**H — a statement that reads a waiting name never settles (U5, unmarked U10).** `r = a + b`, where
`a = <<#-2>>`, never reaches a terminal state: it stays `BRANING` until the iteration limit, and nothing
after it in the program is stepped. The marked spelling `r = <<a + b>>` (U4) works. This is FOOP-55's
defect D8, there written `{100, n = <<#-1>>; r = n+1;}` — "`n` stays marked, `r` has nothing to read,
forever" — re-measured on `jia` today with the same result. The SF spelling `n = <#-1>` gives `r = 101`.
Whether "forever" is acceptable is a ruling for the human (Q7); this draft proposes it is not.

**A positional miss is NK, and that is correct (ruling R1, human, 2026-12-15).** An unanchored `#-N`
that asks for a statement N back when fewer than N precede it is bad code, and NK is its outcome. A
parameter is escaped with a mark, and `<<#-N>>` is meant to stay ECONSTANIC until the parameter is
prepended. So U9 (one argument prepended where two are needed) is NK by design, and the failures first
filed here as a separate class — U6, positional U10, the FOOP-26 §2 example — are class **D**: the mark
was removed by a use that prepended nothing, and only then did `#-N` run and miss.

**Passing a function along takes an SF (ruling R2, human, 2026-12-16: "to get the desired result, given
our current design, `alias = <inc>`").** A plain `alias = inc` copies `inc` with its state reset, so a
positional parameter runs at `alias` and is NK, correctly. `alias = <inc>` copies it without resetting
state and `{3} alias` gives `4`. U6 is therefore not a failure; its case states both forms.

**S — a marked forward value search fails after a call (U12).** Narrowed by measurement: inside a called
brane, `<<tbl$>>` and `<<tbl.b>>` give the right value, while `<<tbl~key=('False)>>` settles
`NK: anchored search found no match` — with a literal pattern, with or without the `&#1`, and whether
`tbl` is defined inside the function or outside it. Unmarked and at the top level the same search works
(U11). So the defect is specific to `~name=value` under a mark. Every conditional inside a function
needs it. *Cause not yet traced.*

**C — a call written inside the argument of another call (U10b, U10c). Traced 2026-12-15** by stepping
`{a = {p1=<<#-2>>,p2=<<#-2>>; <<p1+p2>>}, u = ({2, ({3,4} a)$} a)$}` one step at a time
(`fvm_storage::stepping`) and dumping NYES at each join. One call per statement gives the right sum
(U10a); nested in an argument it gives NK, and with named parameters a silent `8` for `10`. Three things
happen at the concatenation, in this order:

- **C1 — the argument brane is compiled as if under `<<…>>`.** A brane literal written as a
  concatenation constituent has every search inside it born ECONSTANIC, so the inner call does not run
  before the outer join. The constituent `a` is likewise wrapped in an SF by the compiler. (This is
  FOOP-55 §9's ergonomics, live on `jia`.)
- **C2 — an inconsistent NYES.** At the outer join the argument brane is WOCONSTANIC and its statement
  `({3,4} a)$` is ECONSTANIC, while the concatenation inside that statement is still PREMBRIONIC: a
  constanic parent over a child that has never been stepped.
- **C3 — the join removes the inner call's SF.** The join constanic-copies every statement of every
  constituent into one flat brane, resetting NYES and dropping marks at every depth. The inner
  `{3,4} <a>` therefore arrives as `{3,4} a`. When that bare `a` resolves, its copy is made with reset
  instead of preserved, `#-2` runs where the copy sits rather than in the inner joined brane, and
  settles NK. The inner join then copies statements that are already NK.

**C1 is the cause (human, 2026-12-15: "we put that in there, but it's bad, because it causes 2's
ECONSTANIC values").** Confirmed by experiment: writing each argument brane under an explicit SF, so that
it is evaluated where it is written and innermost first, gives the right answer on `jia` today —
`u = (<{1, (<{2, ({3,4} a)$}> a)$}> a)$` settles `10`, and the named form settles `10` where it gave `8`.

**The design is sound; C3 is the defect (human, 2026-12-15: "that should be okay, because once all
constituents are constanic, we copy the elements into a flat brane using constanic copy").** The inner
call is meant to run in the flat brane after the reset, and it would, had it kept its SF. Spike on
branch `claude/foop-37-spike-1346c51b` (throwaway, one condition in `revive_constanic`): **a copy that
meets an SF which has never been stepped keeps the wrapper.** Result: U10b `10` (was NK), U10c `10` (was
`8`); `foolish-ubca2` lib tests 186 of 186 with all three einmo gates green, so **no baseline moves**;
no other rung of the comprehensive changes.

**Design consequence to keep in view (human, 2026-12-15):** statements resolve inside the joined brane.
`{a=1, {a=-1}{b=2, c=a}}` gives `c = -1`, the `a` of the joined brane, not the `a = 1` outside it.
Measured so on `jia` and on the spike.

So class C is class D met at a concatenation: **a mark that has not yet done its work is thrown away by
an enclosing join.**

**D — marks come off at every depth (U13).** A use of a brane removes the marks of everything inside
it, to any nesting depth. So merely passing a table along evaluates the row that was never selected,
and a recursive call in that row fires unconditionally. This is the class FOOP-26 handed over, and the
one the strip budget addressed by counting copies.

# Part II — Proposed rules

All of Part II is *proposed*. It is written to be argued with.

## §4. The life of a mark, stage by stage

A FIR passes through four stages, and a mark has to be specified at each: **initialization** (the mark
is compiled into FIR), **stepping** toward constanic, **constanic** (what it holds once settled), and
**recoordination** (a use copies it into a new context, and the copy steps again).

### §4.1 Today

SF and SFF are implemented. The SF and SFF columns restate FOOP-26 §2.1–§2.2, with the rows marked †
re-measured on `jia` today. UFM is specified in FOOP-26 §3 and **does not exist in code**; its column is
that specification, unmeasured.

| Stage | SF `<…>` | SFF `<<…>>` | UFM `<<<…>>>` (FOOP-26 §3, not built) |
|---|---|---|---|
| Initialization | Content compiled as ordinary source; its searches are born PREMBRYONIC | Every search beneath it is born ECONSTANIC: already settled as "found nothing here" | Content compiled as ordinary source; holds it in `foolish_children` |
| Stepping | Steps its content where it is written and adopts the result†. A copy made by a search resolving under it keeps its NYES, so it does not evaluate again | Nothing to step: its content does not run where it is written† | Steps its content to constanic, copies it with every mark removed and every NYES reset, then steps that copy |
| Constanic | Holds the result of its content. A hit is a value (`{100, n = <#-1>}` gives `n = 100`†); a miss is ECONSTANIC for a name†, NK for `#-N`† | Holds its written content, unevaluated†. Renders as written | Has been consumed; only its result remains, and it no longer renders |
| During recoordination | The mark is not copied. The copy takes the mark's settled result if it has one, else its written content | The mark is not copied, **at any depth**†. The copy takes the written content | Never met by a copy: it was consumed |
| After recoordination | A value stays that value†. An ECONSTANIC miss is searched again in the new context† (`{m = {r = <zz> + 1}; x = {zz = 9} m}` gives `r = 10`). An NK miss stays NK† | Every search beneath is reset and runs in the new context†, including searches inside nested branes† (U13) | — |

Two measured observations that the table makes visible:

- **What SF does, measured in Detailed mode** on `s = <a>` against `t = a`, with `a` as in U10b. Under
  `<a>` the copy keeps every NYES: the brane and its statements WOCONSTANIC, the `#-2` searches
  ECONSTANIC, nothing evaluated. Under plain `a` the copy is reset, `#-2` runs at `t`, and every
  statement is NK. So `alias = <inc>` passes a function along intact today, and `alias = inc` kills a
  positional one. On a bare search inside its own brane (`r = <b> + 1`) SF and no mark behave alike.
- **Class D is the "at any depth" in the SFF column.** That phrase is the whole of the problem.

### §4.2 Rule 1 (class D), proposed — a mark waits for the brane it is written in

*Proposed.* Only the **recoordination** row changes, and only for marks inside a nested brane:

| Stage | SF `<…>` | SFF `<<…>>` | UFM `<<<…>>>` |
|---|---|---|---|
| Initialization | unchanged | unchanged | as FOOP-26 §3 |
| Stepping | unchanged | unchanged | as FOOP-26 §3 |
| Constanic | unchanged | unchanged | as FOOP-26 §3 |
| During recoordination | Q4 — follow SFF, or stay as today | **Written in the brane being used: removed, as today. Written inside a brane nested in it: copied as a mark, content untouched** | The one construct that removes marks at every depth |
| After recoordination | Q4 | A removed mark's content is reset and runs. A kept mark's content does not run. Everything unmarked is reset as today, **including unmarked content of nested branes** | as FOOP-26 §3 |

"The brane being used" means:

- for a **call**, each concatenated brane's own statements;
- for a **selection, reference by name or extraction**, the one statement's value. If that value is a
  brane, the brane's statements are *nested*, so marks written in them are kept.

Read from the source: **a mark belongs to the innermost brane it is written in, and comes off when that
brane is used.** No counting is involved, and doubling a mark (`<< <<X>> >>`) means nothing more than
`<<X>>`.

Walked by hand against the ladder (predictions; nothing implements the rule yet):

- **U10** `twice = {t = <<({p = q} inc)$>>; …}`, called as `{q = 3} twice`. The mark on `t` is written
  in `twice`, so it comes off. `q` sits inside the nested `{p = q}`, but under no mark written *in that
  nested brane*, so it is reset and finds `q = 3`. Unchanged from today: `5`.
- **U13** `t2 = tbl` uses the statement `tbl`; its value is a brane, so the row keeps `<<boom>>`.
- **U14** Calling `down` removes the mark on `r` (written in `down`) and keeps the `'False` row's mark
  (written in `tbl`). The selection then uses that one row's value, so its mark comes off there and
  `{n = n - 1} down` runs once, finding `n` in the call it was selected in.
- **U16** Each recursive call is a fresh use of the same function brane, so the deferral needed does
  not grow with recursion depth (FOOP-26 §2, requirement 2).
- **U6** `alias = inc` uses the statement `inc`, whose value is a brane, so `<<#-1>>` keeps its mark and
  stays ECONSTANIC until `{3} alias` prepends the parameter — which is what ruling R1 says a mark is for.

**Cost, stated plainly.** A parameter written inside a nested brane no longer binds at the outer call:
`twice = {t = ({<<#-1>>} inc)$}` must become `twice = {p = <<#-1>>; t = <<({p} inc)$>>}` — bind the
parameter in the brane that receives it, then refer to it by name. U4, U10 and U14 are already written
this way.

**Baselines.** 26 of the suite's 183 inputs contain a mark. How many of their outputs move under this
rule is unmeasured; each one that moves has a human-signed `verified/` twin.

## §4.3 Classes H and S

**H**, *proposed*: an operator whose operand is found but still waiting settles WOCONSTANIC, and is
stepped again after recoordination. In lifecycle terms this is the "stepping" stage of an *unmarked*
statement that reads a marked one. U5 is its test.

**S** is treated as a defect: traced first (`foolish-debugging` skill), then fixed, with U12 as its
test. If the trace shows the behaviour follows from an in-force rule, it becomes an open question.

## §5. The capture rule (human's proposal, 2026-12-15) and its spike

*Proposed by the human; spiked, not decided.* The marks act on **free references** only — the searches
that read the surrounding context — and leave everything else to step normally. In the human's words,
"we effectively capture escape when we do something special for unanchored searches … more like
reversed escape analysis, maybe capture analysis".

- **SFF `<<…>>`:** every **unanchored** search beneath it is born ECONSTANIC, including `#-N`, which
  reads the current brane. An anchored search is born normally and steps its anchor. Operators,
  concatenations, branes and SF marks beneath an SFF all step.
- **SF `<…>`:** the state-preserving copy is made **only** when an unanchored search (or `#-N`) resolves
  beneath it. An anchored search beneath an SF copies normally.

### §5.1 The class "unanchored search" — the FIR and its parameters

Two `FirSpec` variants, selected by one field. This is the whole class the marks act on:

| Written | AST node | `FirSpec` | Parameters that make it a member |
|---|---|---|---|
| `name` | `Identifier` | `Search` | `anchored: false`, `forward: false`, `is_value_search: false` |
| `?pattern` | `RegexpSearch`, no anchor | `Search` | `anchored: false` |
| `?=value`, `?name=value` | `ValueSearch`, no anchor | `Search` | `anchored: false`, `is_value_search: true` — it has a pattern child that must still step |
| `#-N` | `UnanchoredSeek` | `Index` | `anchored: false`, `offset < 0` |

Not members, so born and copied normally: `a.x` (`DotSearch`), `a?p` / `a~p`, `a~name=value`, `a#N`
(`Seek`), `a^` / `a$` (`HeadTail`) — all `anchored: true` — and every `&`-form, which sets
`contexted: true` on an anchored node.

### §5.1a Mechanism: intercept at the scan, not at birth (human, 2026-12-15)

**Ruling (human, 2026-12-16), verbatim:** "SFF: The content is stepped as per usual, the search step of
'unanchored search for markers' is intercepted and results in ECONSTANIC always (for any stepping under
a step of SFF step)." So it is wrong to say that content beneath an SFF "is not run". It runs. The one
thing that does not happen is the scan of an unanchored search.

*Proposed.* Beneath an SFF nothing is born settled. Every node is initialized as if it will run, and
steps. A member of the class in §5.1 steps its own children first (a value search's pattern, for
instance) and is **intercepted at the moment it would start its scan**: it settles ECONSTANIC there
without scanning. This replaces "born ECONSTANIC", and removes the case where a search reports
constanic over a child that has never been stepped.

Worked example, the unanchored value search: `pick = {hit = <<?=(want + 1)>>}`. Today the search is born
ECONSTANIC, so its pattern `want + 1` is never stepped at the definition. With interception, `want` is
intercepted and settles ECONSTANIC, `+` waits on it (WOCONSTANIC), and the value search is then
intercepted at its own scan and settles ECONSTANIC. The call `({want = 2; a = 3; b = 4} pick)$` gives
`3` on `jia` today and must still give `3`.

**Under SF every search runs; only the copy is verbatim (human, 2026-12-16).** SF does not stop any
search from scanning. What it changes is the copy a search takes of what it found: that copy keeps every
state. (2026-12-15: the verbatim copy is taken when an *unanchored* search resolves beneath the SF; an
anchored search copies normally.) Stated another way (human, 2026-12-16): **the content inside an SF is run, but the constanic copy does
not reset state, so what was constanic is still constanic.** In the code this is
`Nyes::transform_for_clone` returning the state unchanged when the copy is made beneath an SF.

So the two marks share the class in §5.1 and differ in the act: SFF
stops the scan, SF lets it run and suspends what it brings back.

**The status travels as a step parameter, not as a flag on the node (human, 2026-12-16).** It rides on
the stepping scope, set when the stepper descends through an SFF node, exactly as `has_ancestral_sfm` is
set today when it descends through an SF node (`ArenaScope`, `step_inner`). A flag on the node would
have to be maintained by every constanic copy; a parameter needs nothing from the copy: content copied
out from under an SFF is no longer beneath one, so its searches scan.

One compiler change makes this possible. Today a bare brane used as a concatenation constituent is
built "as if" beneath an SFF with **no SFF node in the tree**, so a descent would not see it. The
compiler shall synthesize a `StayFullyFoolish` wrapper for it, as it already does for a marked brane
constituent and as it synthesizes a `StayFoolish` for a bare search constituent. `ConcatRenderingAid`
already records which marks were written, so a synthesized wrapper is not rendered.

This is the same scope value FOOP-26 §2 reshapes into `MarkState`; the two must be specified together.

**Inputs may change (human, 2026-12-15).** Changing the SF/SFF implementation may require changing the
marks or parentheses in existing test inputs. Every suite input has a human-signed `verified/` twin, so
each such change goes through the human; FOOP-07's `.pre-07` method is the model.

### §5.2 Spike result

Branch `claude/foop-37-spike-1346c51b`, six pieces, throwaway. Measured against the comprehensive and
against all 183 suite inputs (CLI output compared with `jia`).

| Piece | What it does | Ladder | Suite outputs moved |
|---|---|---|---|
| P1 | A value search that a copy reset to EMBRYONIC queues its anchor and pattern | **U12 fixed** — this was class S | 0 |
| P2 | A search over a waiting anchor settles WOCONSTANIC (FOOP-07 §4.2, in part) | needed by P3 | 2 |
| P3 | SFF births only unanchored searches ECONSTANIC | — | |
| P4 | SF preserves state only for unanchored searches | — | |
| P5 | A copy removes an SF only when it holds something it found | U10b, U10c fixed | |
| P6 | A comparison over a waiting operand waits instead of NK | needed by P3 | |
| P1–P6 together | | U1–U4, U7, U8, U10, U10a–d, U11 right | **3** (the 2 from P2, plus `foop/13/concat_brane_nested_shadowed_resolution`) |

What the spike shows:

- **The idea holds up on everything that already worked, and on the nested calls.** Three outputs move
  out of 183.
- **Class S was a plain defect**, independent of this proposal: `value_search_step`'s EMBRYONIC arm
  assumed the PREMBRIONIC arm had queued the anchor and pattern, which is false after a copy resets a
  search. P1 alone fixes it with no output moved.
- **"Everything else steps" needs every operator to wait on a waiting operand.** With P3, content
  beneath an SFF runs at the definition. Any kind that answers NK for an operand that is merely waiting
  kills the definition for good: an anchored search over a missing anchor did (P2), a comparison did
  (P6). Class H is the same requirement for the arithmetic operator. FOOP-07's settle rule is therefore
  a prerequisite of this proposal.
- **Not finished:** with P1–P6, U12 fails again when its pattern is computed
  (`tbl~key=({n, 0, 'eq}$)&#1`; a literal pattern works). Content that partly evaluates at the
  definition leaves partial results behind, and after the copy resets it, some kind does not step
  cleanly over them. Not traced. U14–U16 still reach the iteration limit.
- **Spike imprecision:** P2 treats a *joined* WOCONSTANIC concatenation as waiting, so
  `misc/anchored_search_constanic_on_constanic` moves for the wrong reason. In `foop/13` the moved lines
  now render `y = <grab_shadow>` where they rendered `111`; whether the value changed or only the
  rendering was not checked.

## FIR Impact

To be written when Part II is settled. Known in outline: Rule 1 requires a constanic copy to
**reproduce** an SFF node it does not unwrap, which reverses FOOP-26 §2's "a constanic copy never
reproduces an SF, SFF or UFM node". No new FIR kind is foreseen.

## UBC Step Impact

To be written when Part II is settled. Rule 1 changes the copy made at each use; H changes
when an operator over waiting operands settles.

## Test Plan

**Method (human, 2026-12-16).** Gather what has been learned; establish this FOOP's einmo tests — one
individual case per use case, plus combination cases built from the individual ones in the
comprehensive; develop toward passing that one test set. Once it behaves as expected, go back and fix
the other tests that moved. Inputs of existing tests may need their marks or parentheses changed.

**The test set** (`foolish-ubca2/einmo_suite/input/foop/37/`, on the work branch
`claude/foop-37-deferral-by-use-case-1346c51b`):

- `uNN_<name>.foo` — 20 files, one use case each.
- `comprehensive.foo` — five combinations (`c01`–`c05`), each joining two or more use cases.
- Every expectation is a statement named `want_<value>`; 30 in all.

**Gates on the work branch with the cases present, measured 2026-12-16** (`cargo test -p foolish-ubca2
--lib -- einmo_gate`): three tests fail, each for a known reason, and none is marked ignored.

- `einmo_gate_checked` — the 21 new cases have no `checked/` baseline yet. Expected until the cases
  pass and are reviewed.
- `einmo_gate_verified` — the 21 new cases have no human-signed `verified/` twin. Expected until the
  human signs. This confirms by observation what `2026-12-recovery.md` §E had only read from the code.
- `einmo_corpus_wide_foolish_rendering_parses` — **a renderer defect found by U16.** The Foolish
  renderer drops the parentheses around a concatenation that is the anchor of `$`:
  `({n = n - 1} fib)$ + ({n = n - 2} fib)$` renders as `{n = n - 1} fib$ + {n = n - 2} fib$`, which
  does not parse. The same omission is silent wherever the result still parses: `({3,4} a)$` renders
  as `{3; 4} a$`, which parses as `{3; 4} (a$)` — a different program. U16 is the failing case that
  pins it. To be fixed in this FOOP before merge.

**Score, 2026-12-16:** `jia` 15 of 30; spike branch 18 of 30. Still failing on the spike: U5, U6, U12
with a computed pattern, U13 by name, U14, U15, U16, and combinations `c03` and `c05`.


- Measured on `jia` 2026-12-15: U1–U4, U7, U8, U10 and U11 give their wanted values; U6, U9 and U12 give
  NK; U13's `want_1_by_name` gives `9`; U14, U15 and U16, each run alone, reach the iteration limit with
  the call still `BRANING`; U5 hangs and is placed last, because a hang stalls every statement after it.
- **Spike before acceptance:** on a throwaway branch, implement Rule 1 crudely and run U13 and U14. The
  rule is accepted only if both behave as predicted.
- U15 and U16 are written, with Python references, once U14 runs.
- Each rung is also measured by itself, since in one file only the first hang is visible.
- U17 is measured after every merge on the chain and recorded, per FOOP-26's "measured, not gated".

## Plan of Execution for Plan

Deferred until Part II is settled. Expected shape: tracing H and S and reviewing every promotion are
judgment work for a larger model; writing the ladder's einmo cases from this document is execution
work for a smaller one.

## Relation to other FOOPs

- **FOOP-26** — names this FOOP as the "brane-depth mark remover". Its §2 statement that all marks
  drop on every copy is what Rule 1 changes. UFM `<<<…>>>` fits beside Rule 1 as the explicit "remove
  marks at every depth".
- **FOOP-07** — consistent with ruling R1 (`#` exhaustion is NK). Nothing here blocks it.
- **FOOP-34** (Recursion Upgrades) — proposes discovering recursion needs from example programs. The
  ladder here is the first part of that; FOOP-34's larger algorithm list follows once U16 runs.
- **FOOP-46** — `BraneConcatOp` is where a call's copy is made, so Rule 1 is implemented there or
  immediately after it.
- **FOOP-55** — design source only. Its strip budget is Rejected Alternative A.

## Rejected Alternatives

### A. The strip budget (FOOP-55 §5)

One mark comes off per copy, so deferral depth is written as mark depth. Rejected by the human
(2026-09-02, confirmed 2026-12-15): the number of copies a program performs cannot be read from its
source, so the right depth has to be found by experiment.

### B. Do nothing beyond FOOP-26

FOOP-26 states that Euler 1 remains blocked after it. Rejected because that is the goal.

### C. An unanchored `#-N` miss settles ECONSTANIC

Proposed in the first draft so that positional parameters would survive being passed along, as named
ones do. Rejected by the human (2026-12-15, ruling R1): running off the front of a brane is bad code and
NK is right; keeping the parameter alive is the mark's job, not the miss outcome's.

### D. Remove marks only where a value is demanded (full laziness)

Marks come off only when a selection or extraction demands that exact value, never on a call.
Not pursued: U1–U4, U7, U8 and U10 work today precisely because a call removes the callee's marks,
and they would all change.

## Open Questions

- **Q1 (Rule 1).** Is "a mark waits for the brane it is written in" the intended meaning of
  *brane-depth mark remover*? If the human had a different mechanism in mind, it replaces §4.2.
- **Q3.** Are the Expected columns of U5, U6, U12 and U13 right? Each is a claim about the
  language.
- **Q4b.** *Withdrawn.* The proposal to stop compiling the leading argument brane as if under `<<…>>`
  is not needed: the design is to resolve in the joined brane, and the spike fixes C3 without it.
- **Q4c.** §5: is the capture rule adopted? If so, FOOP-07 moves ahead of it, and every operator kind
  gets a "waits on a waiting operand" test.
- **Q4a (focus, human 2026-12-15: "the intersection of concatenation and the marks").** The spike's
  rule — an SF that has never been stepped survives a copy — is it the right statement, or a special
  case of something more general (for instance: no mark is removed until it has done its work)?
- **Q5.** Under Rule 1 a doubled mark is redundant. Parse error, warning, or silently accepted?
- **Q6.** Is the cost in §4.2 (a parameter must be bound in the brane that receives it) acceptable?
- **Q7 (class H).** Is a statement that waits forever on a marked name (FOOP-55 D8) a defect, as
  §4.3 proposes, or intended?
- **Q8.** Does a call also remove the marks written in the *argument* brane (`{p = <<q>>} inc`)? Today
  it does.
- **Q9.** UFM is specified in FOOP-26 §3. Does its lifecycle column stand as written, and is it built
  in FOOP-26 or here?
- **Q10.** The cause of S is unknown until traced.
- **Q11.** Measured while writing U13: after `t2 = tbl` has evaluated the marked row to `9`, the
  selection `t2~key=('False)&#1` still gives `1` (it evaluates the original row where the selection is
  written), while `t2.value` gives `9`. Two ways of reading one statement disagree. Which is right?

## References

- Prior FOOPs: FOOP-07, FOOP-23, FOOP-26 (§2, §3), FOOP-34, FOOP-43, FOOP-46, FOOP-55 (on branch
  `origin/worktree-foop-55-event-handlers`, §5, §8, §9).
- Measurements: `foolish-cli run` on `jia` @ `cc521b37`, 2026-12-15; programs as printed in §2.
- Code: `foolish-ubca2/src/fvm_storage/` (`revive_constanic`, `search_dispatch.rs`),
  `foolish-core/src/fir.rs` (`Nyes::transform_for_clone`).

## Last Updated

**Date**: 2026-12-15
**Updated By**: Claude Code / claude-fable-5-2
**Changes**: Created as a Draft for iteration with the human: a ladder of seventeen use cases measured
on `jia`, three failure classes (H, S, D), the stage-by-stage lifecycle of SF, SFF and UFM as it is today,
one proposed rule, and the human's capture rule (§5) with its spike result. Ruling R1 (an unanchored `#-N` miss is NK) recorded; the ECONSTANIC proposal withdrawn.
