---
foop: D73
title: Deferral by use case — what the marks do for calls, conditionals, counting and recursion
author: Claude Code / claude-fable-5-2 (directed by the human)
status: Implementing
type: Standards
created: 2026-12-15
phase: phase-4
supersedes: []
begun: [x]
---

# FOOP-37: Deferral by use case

FOOP numbering is little-endian; the full rules live in `foop.md` at the repository root — **read it
before creating or editing a FOOP.** The `foop:` field is the big-endian sort key (`D73`, file
`FOOP-37.md`, following FOOP-27's 72).

> **Reading guide.** Part I is the use cases and what they give. Part II is the specification in force
> on branch `claude/foop-37-deferral-by-use-case-1346c51b`. Part III records how it was reached — the
> defects found on the way and the proposals that were replaced. Items still needing the human are
> gathered in §"Open Questions", each marked `[ ]`.

> **2026-12-18:** Part V adds UFM `<<<…>>>` in DRAFT. SF `<…>` and SFF `<<…>>` keep their names and
> meanings throughout; a proposal of the same day to rename `<<…>>` was withdrawn (Q4).

## Abstract

Foolish writes functions, conditionals and loops with one device: an expression is **marked** so that
it is not evaluated where it is written, and is evaluated where the brane holding it is **used**. This
FOOP specifies what the two marks `<…>` (SF) and `<<…>>` (SFF) do, starting from use cases: twenty
small programs, from "call a function with one argument" to fibonacci, plus five combinations of them.

Before this FOOP, `foolish-ubca2` met 17 of those programs' 31 expectations (measured by running the
final inputs on `jia`). After it, all 31. Counting down, summing 1..n and fibonacci run and terminate;
a call written inside the argument of another call gives the right value where it gave NK or, with
named parameters, a silent wrong answer. **Project Euler 1 computes 233168** — with the stepper's two resource guards
raised; within them it reaches the bound 10 (§11).

The specification is short:

- **SFF is a quote.** Everything beneath it steps. The one thing withheld is the *scan* of an
  **unanchored** search, which settles ECONSTANIC instead.
- **SF is shipping in suspension.** Everything beneath it steps and every search scans. The one thing
  withheld is the *reset* in the copy a search takes of what it found.
- **A mark leaves a copy only when its work is done.** A quote written directly in the statement being
  used is removed there. A quote inside a nested brane waits for that brane. An SF is replaced by what
  it found, once it has found something.

This is the "brane-depth mark remover" that FOOP-26 §2 names and leaves to its own FOOP. The strip
budget of the FOOP-55 branch is not revived (human, 2026-09-02 and 2026-12-15).

## The two marks in one picture (human, 2026-12-16)

- **SFF `<<…>>` is a literal quote**, like `'stuff'` in bash. What is inside is carried as written and
  nothing in it is looked up, until it is used somewhere else.
- **SF `<…>` is shipping in suspension.** One component is built on top of Everest, another at the
  bottom of the ocean — completely different environments — and both are assembled on the moon. Each
  arrives exactly as it was constructed, shipped in suspension. Nothing happens until they have been
  coordinated on the moon; then time resumes and all heck breaks loose.

The moon is the joined brane of a concatenation.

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
expression is evaluated; the use cases below are the executable statement of that.

# Part I — The use cases

## §1. Vocabulary

- **Call** — concatenating an argument brane in front of a brane: `{3, 4} add`. The human's phrase:
  *function call by pre-concatenation of parameters*.
- **Parameter** — a quoted search inside the called brane that finds its value among the statements the
  call put in front of it. **Positional**: `<<#-1>>`. **Named**: `<<p>>`.
- **Selection** — choosing one row of a table by value: `tbl~key=(c)&#1` finds the statement `key = c`
  and takes the statement after it.
- **Use** — any act that copies a brane or a statement's value into a new context: a call, a selection,
  a reference by name, an extraction (`x$`).
- **Joined brane** — the one flat brane a concatenation builds from its constituents' statements.

## §2. The use cases

Each is an einmo case under `foolish-ubca2/einmo_suite/input/foop/37/`. Every expectation is a
statement named `want_<value>`; there are 31. "Before" was measured by running these inputs on the `jia`
build (`cc521b37`): 17 of 31 met.

| Case | What it demonstrates | Wanted | Before |
|---|---|---|---|
| `u01_call_positional` | A call with one positional parameter | `4` | `4` |
| `u02_call_two_positional` | Two positional parameters | `7` | `7` |
| `u03_call_named` | Named parameters | `7` | `7` |
| `u04_bound_marked_use` | Positional parameters bound to names; the use of the names is quoted | `7` | `7` |
| `u05_bound_unmarked_use` | Named parameters bound to names, used without a mark | `7` | `7` |
| `u06_alias_positional` | A function passed along under an SF: `alias = <inc>` (ruling R2) | `4` | `4` |
| `u06b_plain_reference_positional` | The same function passed along by a plain reference (M3; Q2) | `4` | NK |
| `u07_alias_named` | A function with a named parameter, passed along | `4` | `4` |
| `u08_partial_named` | Partial application with names | `6` | `6` |
| `u09_partial_positional` | Partial application with positional parameters (NK under R1; `6` since ruling R7) | `6` | NK |
| `u10_call_in_call` | A function that calls another function | `5` | `5` |
| `u10a_calls_per_statement` | Adding 1, 2, 3, 4 with one call per statement | `10` | `10` |
| `u10b_calls_in_arguments` | The same sum with each call inside the next call's argument | `10` | **NK** |
| `u10c_calls_in_arguments_named` | As u10b, named parameters | `10` | **`8`** |
| `u10d_resolves_in_joined_brane` | A statement finds the `a` it was joined behind | `-1` | `-1` |
| `u11_select_top_level` | Selection with a computed pattern | `0` | `0` |
| `u12_select_in_function` | Selection inside a function: the conditional | `0`, `7` | **NK**, **NK** |
| `u13_unselected_row_stays` | A quoted row survives its table being passed along | `0`, `1`, `1` | `0`, `1`, **`9`** |
| `u14_count_down` | Counting down to zero by recursion | `0`, `0` | **no result** |
| `u15_sum_to_n` | The sum of 1..4 | `10` | **no result** |
| `u16_fibonacci` | `fib(5)`, two recursive calls in the selected row | `5` | **no result** |
| `comprehensive` | Five combinations of the above (`c01`–`c05`) | `10`, `5`, `0`, `7`, `1`, `0` | 2 of 6 |

"No result" means the program ran to the 9999-step limit.

The counting program, as the shape every recursion here follows:

```foolish
{
	down = {
		tbl = {
			key = 'True; value = 0;
			key = 'False; value = <<({n = n - 1} down)$>>
		};
		r = <<tbl~key=({n, 0, 'eq}$)&#1>>
	};
	want_0_from_2 = ({n = 2} down)$;
}
```

`down` selects a row by whether `n` is 0. The `'False` row calls `down` again with `n - 1`. It is quoted
*inside the table*, so it is evaluated only when it is the row selected; at `n = 0` the `'True` row is
selected and the recursion stops.

# Part II — Specification

## §3. The class the marks act on: unanchored searches

Both marks act on **free references** — the searches that read the surrounding context — and on
nothing else. In the human's words (2026-12-15): "we effectively capture escape when we do something
special for unanchored searches … more like reversed escape analysis, maybe capture analysis".

The class is two `FirSpec` variants selected by one field, `anchored: false`:

| Written | AST node | `FirSpec` | Parameters |
|---|---|---|---|
| `name` | `Identifier` | `Search` | `anchored: false`, `forward: false`, `is_value_search: false` |
| `?pattern` | `RegexpSearch`, no anchor | `Search` | `anchored: false` |
| `?=value`, `?name=value` | `ValueSearch`, no anchor | `Search` | `anchored: false`, `is_value_search: true` |
| `#-N` | `UnanchoredSeek` | `Index` | `anchored: false`, `offset < 0` |

`#-N` belongs to the class although it reads only the current brane (human, 2026-12-15).

Not members: `a.x`, `a?p`, `a~p`, `a~name=value`, `a#N`, `a^`, `a$` — all `anchored: true` — and every
`&`-form, which sets `contexted: true` on an anchored node.

## §4. SFF `<<…>>` — the quote

> **Clarification (human, 2026-12-24).** The two marks act on different things. **SF affects how a
> constanic copy treats what an unanchored search brings back** (§5): the copy is verbatim and keeps
> state. **SFF affects how an unanchored search behaves**: while the search is stepped beneath an SFF it
> is intercepted at the moment it would scan, and settles ECONSTANIC (§3 lists the searches). It is
> **not** "every search beneath an SFF is born ECONSTANIC" — that was the pre-FOOP-37 behaviour, and the
> cause of the defects of §12. **The code does exactly this:** the compiler builds nothing special
> beneath an SFF (`compiler.rs`, the `Astn::StayFullyFoolish` arm builds an ordinary node over ordinary
> content), the stepper sets `ArenaScope::under_sff` on descending through it (`step_inner`), and the
> interception is a single test at the scan in `name_search_step`, `value_search_step` and the
> unanchored `Index` arm (`search_dispatch.rs`, `fvm_storage.rs`).

**Ruling (human, 2026-12-16), verbatim:** "SFF: The content is stepped as per usual, the search step
of 'unanchored search for markers' is intercepted and results in ECONSTANIC always (for any stepping
under a step of SFF step)."

1. **Nothing beneath an SFF is built in a special state.** The compiler builds an ordinary
   `StayFullyFoolish` node over ordinary content. (Before this FOOP every search beneath an SFF was
   *born* ECONSTANIC, finished before it started, and so never stepped its own operands.)
2. **Everything beneath an SFF steps.** Operators, concatenations, branes, SF marks and anchored
   searches all run. An anchored search whose anchor is a literal resolves there:
   `<<{p = 5}.p>>` is `5` where it is written.
3. **A member of §3 is intercepted at its scan.** It steps its own children first — an unanchored value
   search steps its pattern — and at the moment it would scan it settles ECONSTANIC without scanning.
4. **The status is a step parameter** (human, 2026-12-16: "I'd prefer step parameter"). It rides on the
   stepping scope as `ArenaScope::under_sff`, set when the stepper descends through a
   `StayFullyFoolish`, beside `has_ancestral_sfm`. It is not a flag on the node: content copied out
   from beneath an SFF is simply no longer beneath one, so a copy has nothing to maintain.
5. **A bare brane written as a concatenation's constituent is quoted by the compiler.** It gets a
   synthesized `StayFullyFoolish` wrapper, so its unanchored searches wait for the join. A brane the
   Foolisher marked is built exactly as written: `<{…}>` is prepared where it stands, `<<{…}>>` waits.
   A bare *search* constituent gets a synthesized `StayFoolish`, as before. `ConcatRenderingAid`
   records which marks were written, so a synthesized wrapper is not rendered.

An SFF node itself settles WOCONSTANIC while its content waits, and CONSTANT when its content
concludes (`<<1 + 2>>`).

## §5. SF `<…>` — suspension

> Per the human's clarification of 2026-12-24 (§4): **SF is about copies, not about searching.** Nothing
> beneath an SF is intercepted, and every search scans (item 1); what SF changes is the copy a search
> takes of what it brings back (item 2). In the code that is `ArenaScope::has_ancestral_sfm`, read by
> `revive_constanic` as its `sfm` argument, and nothing in the compiler.

**Rulings (human, 2026-12-16):** "under SF, all searches run, just the copy is verbatim"; and "the
content inside is run, but constanic copy doesn't reset state, so constanic stuff are still constanic."

1. An SF steps its content where it is written. No search beneath it is intercepted.
2. When a search beneath an SF resolves, the copy it takes of what it found is **verbatim**: every
   state is kept (`Nyes::transform_for_clone` returns the state unchanged), and marks in it travel
   whole — wrapper, state and result (§6, M5).
3. The SF adopts its content's result and that result's NYES.

So `<a>` gives the brane `a` intact: its parameters still ECONSTANIC, its sum still WOCONSTANIC.
A plain `a` gives a copy whose waiting parts are reset and run where the copy sits.

## §6. The copy: when a mark is removed

A constanic copy (`FVMStorage::revive_constanic`) is made by every use. It carries a mark along unless
that mark's work is done. "The thing used" is: for a search result, the found statement's value; for a
join, each statement of each constituent.

- **M1 — a quote is carried as written.** Whenever the content of an SFF is copied, the copy is of
  what was *written*: the written structure, each node in the state it is born in, nothing computed
  carried over (`revive_as_written`). What stepped beneath the quote meanwhile — a search intercepted,
  an operator left waiting on it — belongs to the place it was written.
- **M2 — a quote written directly in the thing used is removed**, at any depth of the expression, and
  its content then steps in the new place. `c = <<a + <<b>>>>; r = c` evaluates all of `a + b` at `r`.
- **M3 — a quote inside a nested brane is reproduced.** It waits for *that* brane to be used. Copying
  a table does not un-quote its rows; a call un-quotes the function's own statements and leaves a
  quoted row in a table inside the function alone.
- **M4 — a quote around a brane that is a concatenation's constituent is reproduced.** A brane
  constituent always waits for its join, so that quote is part of how the concatenation is written.
  (A quoted *search* constituent, `<<f3>>`, is an ordinary quote under M2.)
- **M5 — an SF is replaced by what it found, once it has found something.** An SF whose search was
  never run, missed, or is still waiting on its anchor holds only what was written, and is reproduced
  as an SF, to search in the new place. Beneath an SF (a verbatim copy) every mark travels whole.

Read from the source: **a quote belongs to the innermost brane it is written in, and comes off when
that brane's statement is used.** No copies are counted, and doubling a quote means nothing more.

## §7. The join

A concatenation steps its constituents in place, then builds one flat brane and copies every statement
of every constituent into it, in order. Statements resolve **inside the joined brane**:
`{a=1, {a=-1}{b=2, c=a}}` gives `c = -1` (human, 2026-12-15).

- A **quoted** constituent (a bare brane, or `<<{…}>>`) ends its deferral here: its statements leave
  the quote as written, with quotes written directly in them removed (M1, M2).
- Any other constituent's statements are copied with state reset, as before.

**A copy that resets a concatenation does not carry its join** (2026-12-17). The join is a function
of the constituents; the copy resets them, and the concatenation joins again when it is stepped. The
same holds for an **anchored** search or index: what it found is a function of its anchor, which the
copy resets with it, so it scans again once the anchor has settled. An unanchored search still rests
at its result (what it found lies outside the copy). A copy that keeps state (beneath an SF) keeps
both. Before this a call written without an SFF inside a function was joined twice and never concluded
(`foop/37/d03_unquoted_call_in_function`).

A call written inside the argument of another call therefore waits with its argument for the outer
join, arrives in the joined brane as written — its `StayFoolish` and its quoted argument intact — and
runs there.

## §8. Waiting

- **A search over a waiting anchor waits.** If the anchor settled ECONSTANIC or WOCONSTANIC and what it
  resolves to is not a brane to scan — or is a concatenation that has not joined — the search settles
  **WOCONSTANIC**, not NK: its scan never ran. This is FOOP-07 §4.2's second row, landed here because
  §4 needs it: beneath an SFF an anchored search steps while the name it is anchored on is quoted, and
  NK there would kill the definition for good.
- **A comparison over a waiting operand waits** (WOCONSTANIC), for the same reason.
- An arithmetic operator over a waiting operand already waited.

## §9. The life of each mark, stage by stage

| Stage | SF `<…>` | SFF `<<…>>` |
|---|---|---|
| Initialization | An SF node over ordinary content. Synthesized around a bare search constituent | An SFF node over ordinary content. Synthesized around a bare brane constituent |
| Stepping | Content steps; every search scans; a search resolving beneath takes a verbatim copy | Content steps; an unanchored search is intercepted at its scan and settles ECONSTANIC |
| Constanic | Holds its content's result, with that result's NYES | WOCONSTANIC while its content waits; CONSTANT if its content concluded |
| During a copy | Replaced by what it found (M5); reproduced as written if it has found nothing; whole beneath an SF | Removed if written directly in the thing used (M2); reproduced inside a nested brane (M3) or around a brane constituent (M4); whole beneath an SF |
| After the copy | What it found runs with state reset, or kept beneath an SF. A reproduced SF searches again | Removed: the content, as written, steps in the new place and its searches scan. Reproduced: it steps beneath the quote again |

UFM `<<<…>>>` (FOOP-26 §3) was not part of this FOOP as first written. It is now built, in draft: see
Part V.

## §10. Rulings recorded

- **R1 (2026-12-15) — reversed by R7.** An unanchored `#-N` that runs off the front of its brane is NK;
  "that's just bad code". A parameter is escaped with a quote, which waits until the parameter is
  prepended.
- **R7 (2026-12-17).** "`#-N` is econstanic": an unanchored `#-N` that runs off the front of its brane
  has missed, as an unanchored name misses, and settles ECONSTANIC. It counts again when its brane is
  joined behind another. Positional parameters need no SFF (`@p1 = #-2`), and positional partial
  application works (`u09` now gives `6`). Five older cases move; see
  [FOOP-37.moved-baselines.md](FOOP-37.moved-baselines.md), B7–B12.
- **R2 (2026-12-16).** "To get the desired result, given our current design, `alias = <inc>`." `u06`
  expects exactly that. Under M3 the plain `alias = inc` now gives `4` as well, which this ruling did
  not anticipate; that is Q2, and `u06b_plain_reference_positional` is the case that shows it.
- **R6 (2026-12-16).** Two-phase validation: "Promotion to checked is entirely up to you … you check
  and I verify." The agent determines and signs `checked`, including for the pre-existing cases this
  FOOP changes; the human verifies. Written into AGENTS.md, `rust_instructions.md` and `foop.md`.
- **R3 (2026-12-15).** The marks act on unanchored searches only; anchored searches step normally (§3).
- **R4 (2026-12-16).** SFF and SF as quoted in §4 and §5; the status as a step parameter.
- **R5 (2026-12-16).** Method: establish this FOOP's tests from the use cases, develop until they pass,
  then go back and fix the other tests. The bar the agent holds is `checked`.

## §11. Limits

- **The step limit is a stepper setting, not part of the language, and its value is not printed** (ruling
  of the owner, 2026-12-29, `docs/todo/async-fvm/design-iteration-1.md` Q3). A program that does not settle
  within the budget renders the banner `!! This Foolish program did not complete stepping within the step
  budget !!` and carries the alarm reason `step budget exhausted` (earlier: `...within the limit of 9999
  steps !!` and `Iteration exceeded 9999`). Only the text changed; the budget, the evaluation and every
  other output are as before (baseline `foop/62/infinite_loop`, `moved-baselines` B13).
- **Source nested deeper than 128 levels, or a syntax tree taller than 384, is refused by the parser** (oracle
  round 2, P1/P2, 2026-12-30). Before, a sum of about 530 parentheses, 1 100 terms, or branes 390 deep
  aborted the process with a native stack overflow: the recursive parser, `validate_astn` and `build_fir`
  run before the stepper, so its depth limit of 100 never guarded them. Now `foolish_parser::parse` returns
  `nesting too deep (limit 128 levels of braces, parentheses and marks)` or `nesting too deep (limit 384
  levels of syntax tree)`, and `foolish run` prints `Error: Compilation failed: syntax error at line L, column
  C: nesting too deep (...)` and exits 1. `MAX_NESTING` counts what is open at once: braces, parentheses,
  marks `<` `<<` `<<<`, `@`, `[...]` and `if`; the outer brane is level 1. `MAX_TREE_HEIGHT` counts nodes on
  the longest path of a closed construct, so a chain (`1 + 1 + ...`, `a.b.c...`, `#1#1...`) of more than
  about 380 links is refused and chains inside nests add up. Measured over the 573 parseable `.foo` files of
  the repository (einmo inputs, `docs/`, `future_exercise_inputs/`, `system/`): deepest nesting 11, tallest
  tree 22, so each limit is more than four times the repository's maximum. The overflow depths measured
  behind the choice are in `docs/todo/oracle2/README.md`. Unit tests only (a parse error is not an einmo
  case): `foolish-parser/src/nesting_tests.rs` and the end-to-end tests at the end of
  `foolish-ubca2/src/fvm_storage/tests.rs`, all on a 2 MiB thread.
- **Integers are `i64`; there is no wrapping and no bignum** (ruling of 2026-12-24,
  `docs/todo/arithmetic/README.md`, README §"The Unknown"). A result that does not fit settles the
  operator NK with the reason "integer overflow", as division by zero settles NK; an integer literal above
  `9223372036854775807` settles NK with "integer literal out of range". The brane keeps stepping. Programs
  past the edge — `2^40 * 2^40`, a factorial past 20 — are therefore NK (`arith/overflow`,
  `arith/overflow_in_a_loop`). Whether Foolish should have arbitrary-precision integers is open.
- **Positional partial application binds the LAST parameter first.** Under R7 `{1} add` works, and the
  one argument is taken by whichever `#-N` reaches it: for `add = {@p1 = #-2; @p2 = #-2; …}` that is
  `p2` (`foop/37/r17_positional_without_marks`). Named parameters (`u08`) say which is meant.
- **An unmarked read of a positional parameter settles** (since 2026-12-17, §18a; it did not
  terminate before). In `{100, n = <<#-1>>; r = n + 1}` the sibling `r` reads `n` by reference and
  waits with it; with a bare `n = #-1` it is `101`. `add = {p1 = #-2; p2 = #-2; r = p1 + p2}` called
  with `{1, 2}` gives `3` (`foop/37/d01_unmarked_positional_read`), and SFF parameters read by plain
  name give `7`. What it was: the read took a copy of the index, counted from the reader's line, landed
  on the parameter itself, and so on (traced 2026-12-16: a chain of 190 `#-1` indexes after 200 steps).
  **Still a limit:** a reader in a NESTED brane takes a relocating copy, so
  `add = {p1 = #-2; p2 = #-2; r = {s = p1 + p2}}` leaves `s` waiting after the call; write `@p1 = …`
  there (`foop/37/r10_positional_parameter_nested_reader`).
- **Project Euler 1 is right, and is stopped by two guards, not by the marks.** The program is
  `future_exercise_inputs/project_euler/1.foop37.foo`. Measured 2026-12-16:

  | Bound | Result | Conditions |
  |---|---|---|
  | below 10 | `23` ✓ | default limits |
  | below 16 | `60` ✓ | `MAX_DEPTH` raised |
  | below 100 | `2318` ✓ | `MAX_DEPTH` raised; 2.5 s |
  | below 301 | `21150` ✓ | both limits raised; 22 s, 55 MB |
  | **below 1000** | **`233168`** ✓ | both limits raised, unlimited stack; **286 s, 172 MB**, release build |

  With the default limits every bound above 10 reports the iteration alarm. The cause is
  `step_inner`'s `MAX_DEPTH = 100`: a recursion nests each call inside the last, the stepper declines
  to descend past 100 levels, makes no progress, and runs out the 10 000-step budget. Raising the
  guards is not a fix — the stepper recurses on the native stack, and the cost grows roughly with the
  square of the depth. A stepper that reaches a deep node without recursing, and cheaper re-entry, are
  work for a follow-on FOOP. The limits on the branch are unchanged.
- **Fibonacci within the default limits reaches `fib(6) = 8`.** `fib(7)` reports the iteration alarm,
  for the same two guards.
- **There is no modulo operator.** `%` is not an operator in the surface language (`n % 3` is two
  statements); the program above uses `n - n / 3 * 3`. `'mod` and `'or` existed only on the FOOP-55
  branch.

## FIR Impact

No new NYES. Parts II–III add no FIR kind; Part IV adds a `by_ref` flag to `FirSpec::Search` and
`FirSpec::Index` and to the statement's `Identifier`; Part V adds the kind `FirSpec::UnstayFoolish`.
Changed by Parts II–III:

- `ArenaScope` gains `under_sff: bool`.
- The compiler no longer sets a search's birth NYES and no longer takes an `under_sff` parameter;
  `check_sff_marked_child` and its sift are removed with the invariant they checked.
- `revive_constanic` gains the mark rules of §6 through `revive_at`, `revive_as_written`,
  `revive_mark_verbatim`, `revive_unquoted`, `sf_found` and the `MarkPlace` value.
- `FirPointer::is_waiting_anchor` (§8).

## UBC Step Impact

- `step_inner` sets `under_sff` on descending through a `StayFullyFoolish`.
- `name_search_step`, `value_search_step` and the `Index` arm intercept an unanchored search at its scan.
- The same three, and `Comparison`, settle WOCONSTANIC over a waiting anchor or operand.
- `value_search_step`'s `Embryonic` arm queues an anchored search's operands (§12, defect S).
- The `Index` arm settles a reset unanchored index from the result it already holds (§12, defect I).
- `populate_concat_helpers` copies a quoted constituent's statements as written (§7).

## Test Plan

- **Einmo:** 51 cases under `foop/37/` as of 2026-12-18 — the 22 of §2 (`u*`, `comprehensive`), then
  `r01`–`r17` (Part IV), `d01`–`d03` and `n01` (defects repaired, a negative example), `s01`–`s04`
  (Part V) and `v01`–`v04` (the review's findings) — each promoted to `checked` after a
  statement-by-statement review; and twelve pre-existing cases re-checked (B1–B12 in
  [FOOP-37.moved-baselines.md](FOOP-37.moved-baselines.md)). **`einmo_gate_checked` passes.**
  `einmo_gate_verified` is red for all of these, which await the human's verification — the second
  phase (R6). It is not marked ignored.
- **Tests removed or rewritten**, each because it pinned the rule this FOOP replaces:
  - removed `check_sff_marked_child_accepts_all_econstanic_descendants` and
    `check_sff_marked_child_rejects_a_non_econstanic_descendant` — the function they tested, and the
    invariant "every search beneath an SFF is born ECONSTANIC", no longer exist (§4);
  - `compiler_sff_marks_descendant_searches_econstanic` → replaced by
    `compiler_builds_nothing_beneath_an_sff_in_a_special_state`, which asserts the opposite birth state;
  - `revive_constanic_unwraps_stay_foolish_to_its_settled_constanic_result` — its hand-built SF now also
    adopts its result's NYES, as a real settle does; the assertion is unchanged;
  - `search_found_inside_sf_threads_ancestral_sfm_to_its_clone` — the copy `sf` holds is now the quote
    itself, so the test looks one level in; what it asserts about the `a + b` inside is unchanged.
- **Unit tests** in `foolish-ubca2/src/fvm_storage/tests.rs`, one per rule:
  `sff_intercepts_an_unanchored_search_at_its_scan`,
  `compiler_builds_nothing_beneath_an_sff_in_a_special_state`,
  `compiler_wraps_a_bare_brane_constituent_and_leaves_a_marked_one_as_written`,
  `a_search_over_a_waiting_anchor_waits`,
  `a_quote_inside_a_nested_brane_survives_a_copy_of_the_brane`,
  `a_quote_written_directly_in_a_used_statement_is_removed`,
  `a_call_inside_the_argument_of_another_call_runs_in_the_joined_brane`,
  `recursion_in_an_unselected_row_does_not_fire`,
  `no_constanic_node_is_left_over_an_unfinished_written_child`,
  `anchored_value_search_reset_by_a_copy_steps_its_anchor_and_pattern`,
  `sf_keeps_state_only_for_what_an_unanchored_search_brings_back`.
- **Renderer:** round-trip tests in `sequencer.rs` for parenthesized search anchors (§12, defect P).
- **Pre-existing baselines that move** are listed with their reasons in §13. The agent re-checked
  each (one by editing its input) and signed `checked`; their `verified/` twins are untouched.

## Plan of Execution for Plan

See `FOOP-37.plan.md`. The design decisions, the tracing and every promotion review are judgment work
done by the larger model. The renderer repair was delegated to a subagent on its own branch with a
failing test as its fixed target and a named stop condition (any rendering change outside `foop/37/`).

## Relation to other FOOPs

- **FOOP-26** — its §2 ("a constanic copy never reproduces an SF, SFF or UFM node", and the
  compile-time `under_sff` rule) is superseded by §4 and §6 here. Its `MarkState` reshapes the same
  scope value that gains `under_sff`; FOOP-26 must be re-read against this FOOP before it is planned.
- **FOOP-07** — §8 lands the second row of its §4.2 settle table. The rest of FOOP-07 (the `.`/`?`
  distinction, a `?` miss settling ECONSTANIC, the NK annotations) is untouched and still to do. Its
  plan's table of settle sites and its line numbers were read at `e9ba3ee5` and are stale on this
  branch; they must be re-read before FOOP-07 is executed.
- **FOOP-46** — `BraneConcatOp` rewrites the join that §7 changes. Its phased search resolution
  addresses the same "resolve in the joined brane" requirement; re-read it against §7.
- **FOOP-34** (Recursion Upgrades) — its premise that recursion needs new primitives is answered for
  the shapes in §2: none were needed. Its larger algorithm list remains a good next test set.
- **FOOP-55** — design source only. Its strip budget is Rejected Alternative A.

## Rejected Alternatives

### A. The strip budget (FOOP-55 §5)

One mark comes off per copy, so deferral depth is written as mark depth. Rejected by the human
(2026-09-02, confirmed 2026-12-15): the number of copies a program performs cannot be read from its
source, so the right depth has to be found by experiment.

### B. Do nothing beyond FOOP-26

FOOP-26 states that Euler 1 remains blocked after it. Rejected because that is the goal.

### C. An unanchored `#-N` miss settles ECONSTANIC

Proposed in the first draft so that positional parameters would survive being passed along. Rejected by
the human (R1): running off the front of a brane is bad code and NK is right; keeping the parameter
alive is the quote's job. **Adopted after all on 2026-12-17 (R7)**, once search to reference made
unmarked positional parameters readable; this alternative is no longer rejected.

### D. A flag on the search node instead of a step parameter

Proposed so that a bare brane constituent, which had no SFF node, could be recognized. Rejected by the
human (R4): every constanic copy would have to maintain the flag. The compiler synthesizes the node.

### E. Stop quoting a bare argument brane

Proposed after tracing §13's class C, to let an argument's inner call run before the outer join.
Withdrawn: the design is to resolve in the joined brane, and M1/M4 make the inner call arrive intact.

## Open Questions

- **Q1 — answered by §18a (2026-12-17), pending Q29:** the unmarked positional read now settles — a
  sibling reads a statement holding an unresolved `#-N` by reference, so the index stays counted from
  the statement it was written in. (As first asked: your nested-sum example was written `p1+p2`,
  without a mark, and that form did not terminate.)
- [ ] **Q2 — the plain reference now works too** (the same decision as Q4: one code path gives both). Under M3, `alias = inc` keeps `<<#-1>>` quoted, so
  `{3} alias` gives `4` without the SF. R2 said the SF is required "given our current design". Is the
  new behaviour acceptable, or must a plain reference un-quote?
- [ ] **Q3 — verify the six pre-existing cases the agent re-checked (§13).** Old against new, with the
  agent's reason for each: [FOOP-37.moved-baselines.md](FOOP-37.moved-baselines.md). One changes a
  VALUE (`misc/concat_sf_f_more`, `-54` → `-116`); one had its input edited (`foop/42/…_hfs`).
- **Q4 — answered (2026-12-18): M3 stands.** The human first proposed renaming `<<…>>` and adding a
  second definition-time mark with the old behaviour, then withdrew that the same day: "UFM is exactly
  SFF just an application time call. Why don't we then keep all names and meanings, and use UFM when
  we mean it?" So `<<…>>` keeps its name (SFF) and its meaning (M1–M5, M3 included), and the old
  behaviour — every mark off at every depth — is asked for at the place of use with UFM (Part V).
- **Q8 — answered by R7 (2026-12-17):** positional partial application works; `u09` expects `want_6`.
- [ ] **Q9 — three process calls the agent made**, each the human's to confirm: this FOOP's `status:
  Implementing` and `begun: [x]`; the notice on FOOP-26 that its §2 is superseded; and FOOP-37's place
  ahead of FOOP-07 in INDEX Track 6.
- [ ] **Q5 — renderer: a name search anchoring a further suffix** renders without parentheses in signed
  baselines (§12, defect P). Fixing it changes those baselines' text.
- **Q6.** A doubled quote is redundant under §6. Parse error, warning, or silently accepted?
- **Q7 — answered (2026-12-18):** UFM is built, in draft (Part V).
- [ ] **Dependency readiness and forward reads** (owner, 2026-12-29; pins only, except that the forward-search panic is repaired to a wait). You
  ruled that a statement waits for what it needs, not for "everything before me". Today a few forward reads
  depend on run order instead. Example: `{x = 1; a = 0; b = a&#3; x = 2; c = x;}`. Today `b` reads the later
  statement `c` before `c` has run, copies its unfinished body and runs it where `b` stands, so it finds
  `x = 1` and gives `b = 1`. If `b` waits for `c`, it gives `b = 2`, which is what `c` itself says. Which
  do you want? The same question covers a forward value scan (which silently skips a later statement that
  has not run), whether a brane halted by an unsteppable statement should still run the statements that do
  not depend on it, and a statement that needs itself in a cycle (stop at the step limit today, or NK).
  The program that used to crash, a forward name search over a later statement that is a sum,
  `{a = 0; b = a&~c; c = 2 + 3;}`, no longer does (2026-12-30): `b` WAITS (WOCONSTANIC, printed as
  written) and `c = 5`; a later copy of `b` finds `5`. The wait is not resolved in place (that needs the
  scheduler change in `design-iteration-2.md`), and a search that reaches its own statement is NK. The programs, today's outputs and my reading of each are in
  `docs/todo/async-fvm/order-dependence.md`; the pins are the tests named `awaiting_ruling_*` (for the
  forward reads, `awaiting_ruling_forward_*`) in `foolish-ubca2/src/fvm_storage/tests.rs`, each with a
  comment saying what your answer would change.
- [ ] **Q31 — lookup-table ergonomics** (human, 2026-12-18): "should be easier to construct a table, then
  `value table 'lookup$` to trigger" — to be done as a future task or by a separate agent, based on the
  specifications here. A read-only design study is running; its proposal will be linked here.

# Part III — How this was reached

## §12. Defects found and repaired

- **S — a reset value search never stepped its operands.** `value_search_step`'s `Embryonic` arm
  assumed the `Prembrionic` arm had queued the anchor and pattern, which is false after a copy resets
  the search. `r = <<tbl~key=('False)&#1>>` gave `NK: anchored search found no match` wherever `r` was
  used. Present on `jia`. This alone blocked every conditional inside a function.
- **I — a reset unanchored index scanned twice and panicked.** `{a = 1; b = 2; c = {zz, 0, 'eq}$;}`
  panics on `jia` ("search FIR already has a result"). The `Index` arm did not check for a result
  carried by the copy, as the name-search arm does.
- **C — the join threw away marks that had not done their work** (§13).
- **P — the renderer dropped parentheses that change the program.** `({3,4} a)$` rendered `{3; 4} a$`,
  which parses as `{3; 4} (a$)`; `({n = n - 1} fib)$ + …` rendered text that does not parse. Found by
  `u16_fibonacci` through `einmo_corpus_wide_foolish_rendering_parses`. Repaired for a concatenation or
  operator anchoring a search, for a value search's pattern, and for operator grouping
  (`zz * (yy + 1)` rendered `zz * yy + 1`). Each repair is tested by AST equality with the source.
  Measured after the repairs: of the suite's 204 inputs, rendered unevaluated, 188 parse back to the
  source's tree (185 before). The 16 that do not are **not repaired here**:
  - 5 — a name search anchoring a further suffix (`recipe.steps~step_1`); signed baselines carry the
    spelling (Q5).
  - 3 — a name search as an operator's left operand (`joined.sum + joined.x`).
  - 4 — a statement-level contexted tail loses its `&` (`before = b~setting=10&#-1` renders
    `before =$ b~setting=10`).
  - 3 — a quoted unanchored search (`?tag'x` renders `tag'x`); possibly the same program.
  - 1 — `foop/65/comprehensive`: a mark lands on the wrong element of a backtick concatenation.

  These belong to FOOP-27 (E1, the text round trip); the count gives it a starting measurement.

## §13. The trace, and the baselines that move

**The trace.** Stepping `{a = {p1=<<#-2>>,p2=<<#-2>>; <<p1+p2>>}, u = ({2, ({3,4} a)$} a)$}` one step
at a time (`fvm_storage::stepping`) and dumping NYES at each join showed, on `jia`:

1. The argument brane was compiled with every search born ECONSTANIC, so the inner call did not run
   before the outer join. This was by design.
2. At the outer join the statement `({3,4} a)$` was ECONSTANIC while the concatenation inside it was
   still PREMBRIONIC — a constanic parent over a child never stepped.
3. The outer join's copy dropped every mark at every depth, so the inner `{3,4} <a>` arrived as
   `{3,4} a`. The bare `a` then resolved with a state-resetting copy, `#-2` ran where that copy sat and
   not in the inner joined brane, and settled NK. With named parameters a name found the wrong
   neighbour instead and the program settled `8` for `10`, with no alarm.

The human confirmed (2026-12-15) that 1 is intended and that it causes 2; §4 removes 2 by having
everything step, and §6 removes 3.

**Pre-existing baselines that move.** Six of the suite's 183 cases changed under Parts II–III (six more
under ruling R7, Part IV; all twelve are in [FOOP-37.moved-baselines.md](FOOP-37.moved-baselines.md)). Under R6 the agent
re-checked each and signed `checked`; each still has its old `verified/` twin, for the human.

| Case | Change | Reason |
|---|---|---|
| `misc/anchored_search_constanic_on_constanic` | four `!! NK:` annotations gone | §8: `b?γ` with `b` undefined waits |
| `foop/42/humanizing_sequencer_formatting_exhaustive_aka_hfs` | **input edited**: `anchored_lookup_fail` moved below `brane_with_stuff`; its output line moves with it, annotation kept | §8: written above the definition it now waits. The case means a real miss, which needs the brane defined first |
| `misc/complex_sff_in_nested_brane` | `inner;` renders `inner`, was `{c = 3; 3}` | M3: a reference to `inner` leaves `c = <<a+b>>` quoted |
| `misc/concat_sf_f_more` | `oo = -116`, was `-54` | §7: `<<b + …>>` in `f3` finds the `b` joined in front of it (`-60`), not the outer `b = 2` |
| `foop/33/creation/referential_equality` | `ba~=(bb?v)`, was `ba~=bb?v` (4 lines) | Defect P: the signed text parses as `(ba~=bb)?v`, a different program from the source `ba~=(bb.v)`. Values unchanged |
| `foop/13/concat_brane_nested_shadowed_resolution` | `y = <grab_shadow>`, was `111`; `g2` likewise | M5: the SF arrives in the joined brane as written and is rendered as written. Values unchanged, measured: `extended.y` is `111`, `extended.g2` is `101` on both builds |

## §14. Proposals that were replaced

- *Rule 1 as first written* ("a use removes marks down to, but not into, nested branes") survives as M3.
- *Rule 2* (an unanchored `#-N` miss is ECONSTANIC) — Rejected Alternative C.
- *"An SF that has never been stepped survives a copy"* — the first spike. It was a special case: such
  an SF existed only beneath a search born ECONSTANIC, which §4 abolishes. M5 is the general form.
- *Class H* ("an operator over a waiting operand never settles") was a misdiagnosis. The operator
  waits correctly; the non-termination is the self-landing read of §11, confirmed by trace.
- The spike branch `claude/foop-37-spike-1346c51b` holds the throwaway experiments.

# Part IV — Proposed: search to reference (`@`)

> **Status: implemented on the work branch (plan Phases 5b and 5d); what the code does is what §17–§20
> say.** Ruled by the human: the syntax (§17), the two flags (§18), ruling R7, and the OUTCOMES of §19
> (a read stays constanic, never a wrong value, never NK for want of a label). The mechanism that
> delivers those outcomes — §18a, §19's copy rule, §7's rescan of a reset anchored search — is the
> agent's and awaits confirmation (Q27, Q29). Ruling R7 and the baselines it moved are in force with
> the rest of the branch; there is no separate switch. Opened by the human on 2026-12-16. A throwaway
> spike is on branch `claude/foop-37-str-spike-1346c51b`; §19a and §21 keep its measurements, marked
> where the work branch now differs. Cases: `foop/37/r01`–`r17`, `d01`–`d03`, `v01`–`v04`.

## §15. The problem, in the human's words

"The econstanic/woconstanic were originally designed to relocate code and scan in a new context. But we
didn't anticipate brane concatenation at that time. Without a brane concatenation, an e-/wo-constanic
element can never find anything, but with concatenation, they could find something. … The searches we
have so far all are called search to value; in particular, it shrinks WoConstanic chains to the final
EConstanic element, and performs the Econstanic search in the newly coordinated position. This search
to value behavior is causing our problem." (2026-12-16)

Two programs show it, with the same result on `jia` and on this branch:

```foolish
f = {p = <<q>>; q = 99; r = p};
y = ({q = 1} f)$;                               !! y = 99. After the call p is 1, yet r is not p.

add = {p1 = <<#-2>>, p2 = <<#-2>>; <p1> + <p2>};
z = ({3, 4} add)$;                              !! z = 6, not 7: both indexes ran from the sum's line.
```

Neither raises an alarm. The second is the positional form of the first, and §11's non-terminating
read is the same thing once more: there the relocated `#-N` lands on the statement being read.

## §16. Terms

- **STV — search to value.** Every search before this Part. On finding a statement the search takes a
  constanic copy of its body; whatever in that copy is still waiting runs again *where the reader is*.
  "An STV search", "read by STV".
- **STR — search to reference.** On finding a statement the search takes **no copy**. It holds the
  found statement and its value is that statement's value. Nothing runs again at the reader.

A constanic statement is never stepped again in place, so in place an STR and an STV read of a
*conclusive* statement give the same value. They differ in two places only: reading an *inconclusive*
statement (STV runs it again at the reader, STR waits on it), and being copied (§19).

## §17. Syntax

- `@` is a **prefix operator that binds tight**, to the primary that follows it (human, 2026-12-17:
  "it would actually look better if we did `@a`, it more fits English: the value at that label").
  `@p1 + @p2` marks both reads; `@(p1 + p2)` marks a group; `p1 = @<<#-2>>` marks a parameter's own
  search. (A suffix form of lowest precedence was considered first and replaced.)
- **Search-time `@`**: `p = @q` makes the search for `q` STR. It says nothing about how `p` is read: a
  later plain `p` is an STV read of `p`.
- **Definition-time `@`**: `@special = blah` (human, 2026-12-17: "Let's do definition time STR"; it
  "means that `@special` cannot be constanically cloned when constanic"). Every search that finds
  `special` reads it by reference, whatever the reader wrote. It is not `special =@ blah`. (This
  replaces the ruling of earlier the same day that only search-time `@` exists.)
- **`a =@ b` makes the whole right-hand side the child of `@`** (human, 2026-12-17: "just make b the
  child of @"). Like the existing `=$` and `=^`, it requires **no space between `=` and `@`** (human,
  2026-12-17). `sum =@ p1 + p2` is `sum = @(p1 + p2)`; `sum = @p1 + p2`, with the space, marks `p1`
  only. Measured on this branch for the existing sugar: `u =$ t` parses; `u = $ t`, `u = $t` and
  `u =$t` are parse errors.
- **Known wart, left as it is:** `sum =@p1+p2` reads like a prefix on `p1` and is the sugar. This is an
  existing property of Foolish's assignment sugar, not introduced here (human, 2026-12-17: "note it and
  leave it there").
- `@` becomes a token. Today the lexer swallows it: `b = a @ 3` evaluates as `b = a; 3`. That leniency
  is closed.

## §18. What is STR

"All children of (`@`) are STR and the `@` FIR takes on the value of its only child." (human,
2026-12-17)

1. **STR is a flag on the search** (human, 2026-12-17). The compiler sets it on every member of §3's
   class — unanchored name search, unanchored value search, unanchored `#-N` — written beneath an `@`,
   at any depth. The flag is fixed by the source, so a copy carries it without maintaining anything.
   (Rejected Alternative D refused a flag for SFF because that one changes as content leaves the mark;
   this one never changes.)
2. **No FIR node is built for `@`** (implementation, 2026-12-17). The human's sentence — "the `@` FIR
   takes on the value of its only child" — is met by building the child alone: the flags are all there
   is. The cost is in rendering: `@` written on a search renders where it was written, but `@` around
   a group renders distributed onto its searches (`@(p1 + p2)` → `@p1 + @p2`, `@<<q>>` → `<<@q>>`) —
   the same program, a different tree. A node would have to be transparent to every reader of a value.
3. Anchored searches beneath an `@` are STV, as they are beneath the marks (R3). See Q13.

4. **Definition-time STR is a flag on the statement**, set by the compiler for `@name = …`. A search
   reads by reference when **either** flag is set: its own, or the found statement's. The statement's
   flag applies to every search that finds it, anchored ones included.

**§18a — a positional parameter is read by reference by its siblings (agent, 2026-12-17, to meet the
human's ruling that the unmarked form "should produce 3"; repairs Q28).** A statement whose body holds
an unanchored `#-N` that has found nothing yet — it missed, or an SFF intercepted it — written in the
statement itself and not inside a nested brane, is read by reference by any search **in the same
brane**, as if it were written `@name = …`. Its index counts from its own line; a sibling's copy would
count from the sibling's line of the same brane. A reader in **another** brane still takes a copy that
counts that brane's lines: that is the relocatable snippet (`snip = <<#-2 + #-1>>; {3, 4, snip}$` is
`7`), and it is how a system comparison reads its operands (`{n, 0, 'eq}$`). Decided where the search
accepts what it found (`search_dispatch::reads_by_reference`); nothing is stored. A first version
without the same-brane condition broke every comparison and the snippet, and was not kept.

**Mechanism — as built** (the agent's; the human asked for "an efficient design for updates to search
FIRs to handle both types", and this has not been ruled on — Q27).

- *Two static flags.* One on `Search`/`Index` (written beneath `@`), one on the statement
  (`@name =`). Both come from the source; a copy carries them and maintains nothing.
- *One decision function, four call sites.* `search_dispatch::found_by_reference` is called wherever a
  search accepts a found statement: `handle_found` (name and value searches) and the three `Index`
  arms (unanchored, contexted, anchored). It shares the body if either flag is set, or §18a applies,
  and otherwise the caller clones. Before either, it refuses a read of itself (§19b).
- *The copy* (§19): one classification where a search holding a shared result is copied — was the
  held statement itself copied by this copy? — and one test where a search to value is copied. A
  search that holds by reference is recognised by what it holds, the found statement's own body.
- *One map for the extent of a copy*, statement → its copy, filled only when the arena holds a
  reference (`FVMStorage::has_references`). No walk precedes a copy and nothing is stored on a brane.
  The rescan test of §19 (c) still walks a carried result; that is the remaining per-copy cost.
- *One thing that looks like something else.* `reference_of` recognises a search to reference "by what
  it holds": its first result is the found statement's own body. A search to VALUE that shares a
  concluded body looks identical. The two are treated alike, which is harmless today (a concluded
  body has nothing to wait for or to re-find); it also hides the reviewed defect A when the value read
  is a scalar. Do not rely on the distinction.
- `has_references` is set by the compiler for `@`, and at run time when a sibling reads an unfilled
  positional parameter (§18a) — so a program with neither takes no new path, and one with a
  positional parameter read by a sibling does, though it writes no `@`.

**The life of a search that reads by reference:**

| Stage | What happens |
|---|---|
| Scan | As STV: the same navigator, the same match. A miss settles ECONSTANIC. Beneath an SFF it is intercepted (§4) |
| Found | No copy. `ubc_children[0]` is the found statement's own body, shared; `[1]` is the usual `FoolRef`. The two-child shape holds; `[0]` is no longer a clone |
| NYES | The target's, if the target is conclusive or NK. Otherwise WOCONSTANIC |
| Copy | §19 |

## §19. The copy of a search that read by reference

**As implemented on the work branch, 2026-12-18.** The human ruled the outcome — such a read stays
constanic; it is never a wrong value and never NK for want of a label — and the rule below is the
agent's way of delivering it (Q27). It replaced two earlier forms, both kept in §20 for the record.

**The rule.** When a search that holds a statement by reference is copied, one question is asked: *was
that statement itself copied by this copy?*

| The held statement | The copy |
|---|---|
| Never found (the search missed) | Reset; it searches in the new place, as any ECONSTANIC search does |
| Concluded | The search concluded too, and is shared like any concluded node |
| NK | Carried, as a search to value carries what it found |
| **Copied by this copy**, no value | A copy that resets **forgets it and looks its label up again** when stepped; a copy that keeps state (beneath an SF) is **pointed at the copy** of the statement |
| **Not copied by this copy**, no value (ECONSTANIC or WOCONSTANIC) | **Keeps the same statement.** It neither carries a copy of it nor looks the label up again. The copy waits on what the original was bound to |

"Copied by this copy" is exact, not a guess from the parent chain: a copy records each statement it
copies (`FVMStorage::copied_statements`), and a reader follows what it reads, so a statement that is
part of the copy is recorded by the time its reader is copied. One copy has one extent: the root
handed to `revive_constanic`, or, at a concatenation, one constituent's statements together.

The rule does not depend on what the copy is rooted at — a brane, a single statement's body, an
index's result, a concatenation's constituent, a UFM's content are all the same copy.

**Why this gives the ruled outcome.** A reference that leaves the brane its label lives in cannot look
the label up from the new place (it would take whatever carries that name there) and has no value to
carry. Keeping the statement it was bound to is the only thing left, and it is always safe: the copy
waits exactly as long as the original would.

```foolish
big = {a = fancy; prog = {r1 = @a + 1, r2 = @a + 2}; r = {s = prog.r1 + prog.r2}};
a = 11;
v = big.r.s;            !! waits. Never 25: the `a = 11` beside the read is not taken
t = big.prog.r1;        !! waits. Never 12
fancy = 0 - 1;
x = big.r.s;            !! 1: read from where `fancy` is known, `big` is evaluated afresh
```

**Why a resetting copy maintains no reference structure (human, 2026-12-17): "reference structure is
preserved by virtue of FIR structure is preserved, as long as constanic reset happens."** A copy
reproduces the FIR tree shape for shape. A reference to a statement inside the copy is dropped by the
reset and found again by its label when the copy is stepped; because the shape is the same, the label
resolves to the corresponding statement *of the copy*. Unit test:
`references_in_a_copy_point_into_the_copy`.

**A copy that keeps state is the exception, and does maintain it.** Beneath an SF nothing is stepped
again, so a dropped reference could never find its label. Such a copy points the reference at the copy
of the statement, using the map above. A function passed along through SF marks therefore keeps
reading its own parameters (`y = ({3, 4} <add>)$; g = <add>; h = <g>; ({7, 8} <h>)$`), and a reference
out of an SF copy still names a statement of that copy. Unit test:
`a_state_keeping_copy_points_its_references_at_the_copied_statements`. (The same re-pointing for
resetting copies remains a possible optimization; it would change no result.)

**(c) A search to value whose carried result reaches a valueless label by reference.** A search to
value carries the found statement's body out of its brane. If that body holds a reference without a
value, a resetting copy of the search **discards the result and scans again**
(`carried_result_holds_a_valueless_reference`), taking its result from where the copy now stands:

```foolish
a = 77;
outer = {big = {a = fancy; s = @a}; t = big.s};     !! `t` waits, holding `big`'s own `a`
fancy = 10;  again = outer;
w = again.t;            !! 10: in the copy, `big.s` is searched for afresh; 77 is never taken
```

Results that hold no reference are carried as before, so the comparison idiom (`{n, 0, 'eq}`), which
relies on a carried result running again at the reader, is untouched.

**The exception (agent, 2026-12-24; `docs/todo/nested-call/README.md`).** A **positional read is carried,
never scanned again from where the copy stands** (unless it mentions an enclosing statement, below). An unanchored `#-N` counts from the line it was written
on; a rescan from the statement that holds the copy counts that statement's neighbours and reads the wrong
things. The exemption is exactly what `carried_result_counts_by_position` tests: an UNANCHORED search (or an
unanchored `#-N` itself) is exempt from the rescan when the result it carries HOLDS an unanchored `#-N`
anywhere in its written structure outside nested branes and concatenations. So it covers a bare `#-N`; it
covers a search whose carried result is one, as `'gt` finds `#-2 > #-1`; and it covers any operator tree
that holds one, `@a + #-1` among them. Run: with `a = 77` beside it,

```foolish
{
	a = 77;
	big = {a = 14; one = 1; s = @a + #-1};
	again = big;
	w = again.s;
}
```

gives `s = 15` in both `big` and `again` (and `w = 15`): the `#-1` stays the `one` beside the `14`, and the
`77` outside is never taken. Before this, `({n = ({n = a; i = 2; s = 1} d)$; i = 2; s = 1} d)$` compared
`i` with `s` and gave `1` for 220 once a looping brane recoordinated it
(`foop/37/w01_call_in_an_argument_in_a_loop`). Spec reading: §7 says the inner call "arrives in the joined
brane as written … and runs there", so its `a` is the caller's and the outer comparison reads `i` and `n`;
no reading gives `1`.

**The limit of the exception, and its interaction (agent, 2026-12-29;
`docs/todo/nested-call/README.md` §"Regression").** The exception does not hold when the carried result
holds, among its OWN operands, a search written beneath `@` that has found nothing
(`carried_result_misses_an_explicit_reference`): `@c` asks that the label be looked up where the copy
stands, which only a rescan does, and without the limit `{ f = {@c, <f>, 'eq}$; h = f; }` takes a further
copy of `f` each time round. "Own operands" has the same boundary as `carried_result_counts_by_position`:
a nested brane or concatenation is not entered. A miss inside a brane an operand brought along (the table
rows an unfinished call's result still holds, with the `@tab` one of them reads) belongs to the statement it
is written in, which scans again when it is copied and stepped; it is not a miss of the comparison, whose
operands were read correctly. The first form of the limit searched the whole carried result and so undid the
exception for `d(d(a))` whenever a row of `d`'s table read an `@` table: `1` again, silently (Euler 21 at its
real bound; `foop/37/w02_call_in_an_argument_through_a_lookup_table`). Spec reading: §19b says an unanchored
miss "settles as an ordinary miss"; the operands of a comparison that was written with a miss are that miss,
while a call's pending rows are the call's.

**The final rule for (c) (agent, 2026-12-30; `docs/todo/rule-c/README.md`).** A resetting copy of a search to
value whose carried result reaches a valueless label by reference **discards the result and scans again,
unless the result counts by position and does not mention an enclosing statement**. "Counts by position":
the result holds, among its written structure outside nested branes and concatenations, an unanchored `#-N`
(a comparison, `@a + #-1`); such a result is carried, because a rescan from where the copy stands counts that
statement's neighbours (the exception above). "Mentions an enclosing statement": among its own operands (the
same region) a plain unanchored name search names a statement that encloses the search, `f = {@c, <f>, 'eq}$`;
carrying that takes another copy of `f` each time round, so it is rescanned after all. Nothing else is
asked: no test of whether an operand is an `@` search or whether it missed. That earlier fourth test (the
"F2 limit", key-NK case `foop/37/z01_call_supplied_name_in_a_nested_key_search`) is subsumed.

**A limit, recorded (Q37).** A concatenation's constituent written as a search is taken under a
synthesized SF (§4), which keeps state. A reference in it to a valueless statement *outside the
constituent* therefore keeps waiting on a statement that this state-keeping copy never steps again:
with `held = {a = absent; @b = {b2 = @a}}`, `({zz = 1} held.b)$` still waits after `absent = 3` is
defined, where `<<<held.b>>>` and `held.b` read from the same place give `3`.

## §19b. A statement cannot read itself

A contexted or indexed read that looks forward can land on the statement it is written in
(`b = a&#1`), can be copied into the statement it lands on (`u = x&#2; t = u` — `t`'s copy of `u`'s
index counts to `t`), or can close a ring of statements that hold each other by reference
(`@u = x&#2; @t = u`). Each used to abort the process with a native stack overflow (the first on `jia`
as well; `jia` raised the iteration alarm on the second). The read settles **NK**, reason "a statement
cannot read itself": the same statement stands in the same place in every copy, so no recoordination
can give it a value — the standard for NK. An unanchored scan never offers a search its own statement
and settles as an ordinary miss (`{a = a + 1}`), as before. Decided in
`search_dispatch::found_by_reference`, before anything is copied or shared. Case
`foop/37/v04_a_statement_cannot_read_itself`.

**A copy of a statement that mentions its own name (agent, 2026-12-24; `docs/todo/self-mention/README.md`).**
The unanchored miss applies to a COPY as well: `{ i = i; k = i; }` looped, because the copy of `i = i`'s body
that `k` takes scans from `k`, finds `i = i` again and copies again. A search that finds the statement a
search above it (in the same brane, nothing but expressions between) has just read is a miss: IB, then AB,
then ECONSTANIC; the reader waits. Cases `foop/37/x01_self_mention_waits`, `x02_forwarded_parameter`.

Still open, and pinned by a `should_panic` unit test: a contexted forward **name** search that reaches
a statement not yet stepped (`b = a&~c; c = 2 + 3`) panics in the scan's body check, on `jia` as well.
What a forward read of an unstepped statement should see is the human's to rule
(`docs/todo/async-fvm/design-iteration-1.md`, Q1 and Q6).

## §19a. Relocating a program that holds references: measured

First measured on the spike under the simple rule; every row re-measured on the work branch under
§19, unchanged (again after the review's repairs, 2026-12-18). `BIG` is
`big = {a = fancy; prog = {r1 = @a + 1, r2 = @a + 2}; s = prog.r1 + prog.r2}`.

| Works | Program | Result |
|---|---|---|
| Plain copy | `fancy = 10; again = big; v = again.s` | 23 |
| Join, the argument supplies the missing name | `v = ({fancy = 10} big)$` | 23 |
| Join, the argument has a name `big` also defines | `v = ({a = 100; fancy = 10} big)$` | 23 |
| Join, `big` in front | `fancy = 10; v = (big {t = s + 1})$` | 24 |
| Join supplies the label itself | `big = {prog = {r1 = @a + 1}; s = prog.r1}; v = ({a = 10} big)$` | 11 |
| Extract a part after relocation | `fancy = 10; x = big.prog; y = x.r1` | 11, also with a top-level `a = 100` |
| Through SF, twice | `kept = <big>; again = kept; v = again.s` | 23 |
| Nested two deep | `outer = {mid = {a = fancy; big = {r1 = @a + 1}}}; fancy = 10; o2 = outer` | `o2.mid.big.r1 = 11` |
| Positional parameter, nested reader | `big = {@p = <<#-1>>; prog = {r1 = @p + 1}; s = prog.r1}; ({10} big)$` | 11 |

A name bound before a join stays bound (`a = 1; f = {c = @a}; ({a = -1} f)$` gives `1`, as plain
`c = a` does); deferred by an SFF or written in a bare constituent it binds in the joined brane (`-1`).

**The same list under the rule now implemented (§19), measured on the work branch 2026-12-18:**

1. A plain read of a statement that holds a value-less reference, then relocated —
   `outer = {big = {a = fancy; s = @a}; t = big.s}; fancy = 10; o2 = outer; w = o2.t` — **gives `10`**
   (§19 (c)), also with another `a` in reach of where `outer` is written (`foop/37/v02`).
2. A value-less reference landing beside another statement of the same name —
   `prog = {a = not_found; b = {b2 = @a}}; a = 100; moved = prog.b` — **waits**, by every kind of read:
   name, tail, index, contexted index, value search, concatenation, UFM (`foop/37/v03`). It gave `100`
   under the simple rule, and until 2026-12-18 still gave `100` for every read except the two that
   take a statement by name (`prog.b`, `prog~b`).
3. A by-reference name as a concatenation constituent — `alias = @inc; ({3} alias)$` — **gives `4`**.
4. **A lookup table written inside the function** still does not terminate without marks: the
   concatenation copies it.
5. A call written unquoted inside a function — `twice = {@q = <<#-1>>; r = ({({q} inc)$} inc)$}` —
   **gives `6`** (`foop/37/d03_unquoted_call_in_function`). It never concluded before, for two causes
   older than `@`: a copy that reset a concatenation carried the join made where it stood, beside the
   new one, so every statement appeared twice; and a reset anchored index re-ran the result it carried
   (`p + 1`) outside the joined brane. Now a reset concatenation joins again from its copied
   constituents, and a reset **anchored** search or index scans again once its anchor has settled (§7).
6. `outer = {BIG; t = big.s}; fancy = 10; o2 = outer; w = o2.t` **gives `23`**
   (`foop/37/d02_extracted_sum_after_relocation`): in the copy of `outer` the reset anchored search
   `big.s` scans again (§7) against the copied `big`.
7. A sibling's read through a brane that holds an outside reference — `prog = {a = not_found;
   b = {b2 = @a}; c = b.b2}` — waits in place, on `prog`'s own `a`, and is `3` in a copy of `prog` made
   where `not_found` is `3`. (Under the withdrawn §20 this was the "coarseness", Q26.)

Spike switches these were first tried behind: `X_RESCAN` (adopted as §19 (c)) and `X_SF_KEEP` (a
state-keeping copy keeps every pointer; replaced by re-pointing at the copied statement, §19).

**With M3 switched off** (`X_NO_M3`), the FOOP-37 cases score 24 of 31. Failing: the plain alias
(`u06b_plain_reference_positional`, NK), `u13_unselected_row_stays` (`want_1_by_name` gives `9`),
`u14_count_down`, `u15_sum_to_n`, `u16_fibonacci` and one statement of `comprehensive` — every case
with its table inside the function. Rewritten with the table outside and reached as `@tbl`, count-down,
sum, fibonacci and Euler below 10 pass with M3 on or off. For passing a function along, with M3 off
only `alias = <inc>` and `alias = @inc` used as `@alias` work; plain `alias = inc` is NK again (R2).

## §20. Withdrawn: "a brane that cannot be copied yet", and its predecessors

Three earlier answers to the same question — what happens to a reference whose label has no value when
the thing holding it is copied elsewhere — are recorded here because each was implemented and measured.

1. **"Moot search result" (NK).** A read that would copy such a brane settled NK. Withdrawn by the
   human (2026-12-17: "our definition of moot is wrong … we could still recoordinate `big_program`
   somewhere"): NK is not run again by a copy.
2. **"No sealing" (the simple rule).** Anything without a value looked its label up again in the new
   place. Withdrawn the same day: `v = big.r.s` beside `a = 11` gave `25`, silently.
3. **"Cannot be copied yet" (a walk before every copying read).** A read that would copy a brane first
   walked it for a reference bound to an ECONSTANIC statement outside it, and waited if it found one.
   On the work branch from 2026-12-17 to 2026-12-18. Withdrawn after the independent review, which
   found three defects in it:
   - **A concluded brane became unreadable** with no `@` written. The walk entered a shared, concluded
     statement of the copy and met a stale carried copy in which a positional parameter was read by
     reference: `view = {d = obj.data; n = d.v + 1}; y = view.n` waited for good where `jia` gives `6`.
   - **Only brane-rooted copies were guarded.** A copy rooted at a statement (`t = big.s`, `x = f$`)
     reset the reference, which then took the neighbouring name: `77`, `78`, `51`.
   - **Only the name search called the walk.** Tail, index, contexted index, value search,
     concatenation and UFM copied without it and gave `100`.

   It was also the per-read cost the human had asked to avoid, and it was coarse (a sibling's
   `c = b.b2` waited behind it).

§19 replaces all three with one rule at the copy itself, which needs no walk and treats every kind of
read alike. The human's phrase for what §20 was after — "a value that is unready to be referenced
STV" — is now simply a reference that keeps its statement and waits.

### `@` together with SFF

On the spike `@<<q>>` and `<<@q>>` are the same program — a search for `q` that is deferred by the SFF
and, when it finally runs, reads by reference — and both render `<<@q>>`. Measured:
`f = {p = @<<q>>; q = 99; r = p}` called with `{q = 1}` gives `99` (the plain reader `r` copies `p`'s
body and runs it again at `r`); with `r = @p` it gives `1`; with `@p = <<q>>; r = p` it gives `1`.
Accepted by the human (Q21).

## §21. Problems this is meant to solve

| # | Problem | With STR | Measured |
|---|---|---|---|
| 1 | A read of a parameter runs the parameter's search again at the reader (§15, `y = 99`) | `r = @p` reads `p` itself | — |
| 2 | Two positional parameters read in one expression collapse to one (§15, `z = 6`) | `@p1 = <<#-2>>, @p2 = <<#-2>>; p1 + p2`, or `@p1 + @p2` at the read | — |
| 3 | An unmarked read of a quoted positional parameter does not terminate (§11, Q1) | Written with `@` the read takes no copy, so no chain grows. Written without, it settles too since §18a | `r01`, `r02`, `d01` |
| 4 | The read must itself be quoted (`<<p1+p2>>`, `u04`) for positional parameters | No quote on the read | — |
| 5 | Passing a function along needs `<inc>` (R2, Q2) | `alias = @inc` holds `inc` itself. Depends on Q16 once `alias` is inside a called function | — |
| 6 | A table copied by a call runs its unselected rows (Q4, M3) | Only if the table is reached without a copy: `@tbl`, table outside the function, **and** Q16 is answered "keep the pointer" — a table of quoted rows is waiting, not conclusive | — |

**Measured on the spike (2026-12-17, branch `claude/foop-37-str-spike-1346c51b` @ `7c177ebe`,
search-time `@`; definition-time `@` in the last-but-one item). A historical record: three of its
statements no longer hold on the work branch and are marked.**

- Row 1: `r = @p` gives `1`. `p = @<<q>>; r = p` still gives `99`.
- Row 2: `@p1 + @p2` over `<<#-2>>` parameters gives `7`. **`p1 = @<<#-2>>; p1 + p2` gave `6`,
  silently** — the agent's reasoning that a search-time `@` on the parameter's own search would be
  enough was wrong. A mixed read `(@p1) + p2` did not terminate. *(Work branch since §18a: both give
  `7`.)*
- Row 3: the definition terminates whenever every read is `@`. The nested sum of 1, 2, 3, 4 gives `10`.
- Row 5: an uncalled function and a table of SFF rows both settle WOCONSTANIC, so the seal (keyed on
  ECONSTANIC) never fires on `@inc` or `@tbl`.
- Row 6 and Q16: with **"keep the pointer"** for an outside WOCONSTANIC target, count-down, sum,
  fibonacci (5, 6) and Euler below 10 (`23`) run **with no marks at all**, table outside the function
  and reached as `@tbl~key=(…)&#1`, with M3 on or off. With "carry as STV" the mark-free forms do not
  terminate, and the SFF-row forms need M3.
- The `prog` example: `a = not_found` → `prog.b`, `.b1`, `.b2` all NK, `prog` usable; `a = 5` →
  `prog.b.b2 = 5`. No silent rebind in any variant tried. *(Work branch: these wait, they are not NK —
  §19.)*
- No pre-existing `checked/` case moved; `foop/37` stays 31 of 31.
- **Definition-time `@` (spike @ `0bf6e95b`):** `add = {@p1 = <<#-2>>, @p2 = <<#-2>>; p1 + p2}` called
  with `{3, 4}` gives `7`; uncalled, it terminates; `x = add$` waits; the nested sum gives `10`;
  `f = {@p = <<q>>; q = 99; r = p}` called with `{q = 1}` gives `1`; an anchored read `j.p1` of a
  flagged statement gives `3`. With out-of-bounds `#-N` switched to ECONSTANIC, `@p1 = #-2` with no
  marks at all gives `7` and `10`. Not measured: the recursion use cases with `@name` parameters.
  One failure, not introduced by `@name`: a call written unquoted inside a function,
  `twice = {@q = <<#-1>>; r = ({({q} inc)$} inc)$}`, did not terminate at its definition. *(Work
  branch: `6`, case `d03`.)*
- A hazard: marking everything beneath `@` breaks comparisons (`'eq` must be read by value); the spike
  marks only an anchored search's anchor, not its value pattern.

**Not addressed by STR:**

- Stopping a name from binding where a function is *defined*. That is SFF, unchanged.
- Carrying a thing out of the scope it was defined in. That is SF: it carries a copy, where STR must
  find its target again.
- The stepper's depth and step limits (§11).

## §22. Open questions of this Part

- **Q10 — answered (2026-12-17):** moot is ordinary NK with a description.
- **Q11 — answered (2026-12-17):** prefix `@`; `a =@ b` covers the whole right-hand side.
- **Q12 — answered by §19 (c):** a search to value whose carried result holds a valueless reference
  scans again when copied.
- [ ] **Q13 — anchored searches beneath `@`** stay STV (proposed, by R3). Is that intended?
- **Q14, Q24 — as built (§19):** a state-keeping copy points a reference at the copy of the statement
  it held, or keeps the statement when that was not copied. `<@x>` behaves as `@x`.
- **Q16 — as built (§19):** a reference to a statement that is not part of the copy and has no value
  keeps that statement, ECONSTANIC and WOCONSTANIC alike.
- [ ] **Q17 — a search whose target encloses it.** The scan does not offer a search its own enclosing
  statement, so `x = {… @x …}` is an ordinary miss; implemented as "never shares" should it arise.
  Confirm that recursion is written through a table, not through `@self`.
- **Q18 — answered (2026-12-17):** definition-time `@name = e` is in (§17, §18).
- **Q19, Q20 — closed with §20's withdrawal:** there is no check before a copy, neither a walk nor a
  stored bit.
- **Q21 — answered (2026-12-17):** `@<<q>>` is right as it stands ("okay, I understand that's right").
  `@` may stand in front of a mark or a parenthesis and marks every unanchored search inside.
- **Q22, Q23 — answered (2026-12-17):** neither is accepted as it stood; §19 replaces both.
- [ ] **Q30 — how an unconcluded result that FOUND a brane is rendered.** After R7,
  `misc/nested_brane_boundary` and `misc/seek_across_nested_brane_boundary` print `f = #-1` as written
  where they used to print the brane found. Human, 2026-12-17: "that should be a sequencer flag. In the
  round-trip sequencer this makes sense but is inefficient. Let's put a note to think about it more."
  To think about: a sequencer flag choosing between "as written" (round-trips) and "what was found so
  far" (informative). Not designed, not built.
- [ ] **Q27 — the copy rule of §19 is the agent's, not ruled.** The human ruled the *outcome*
  (2026-12-17: "It should be constanic, if it's NK or something else, then it isn't right"). How it is
  met — keep the statement when it is not part of the copy, look the label up again when it is, point
  at the copied statement in a state-keeping copy, scan again for a carried result — is the agent's,
  and was rebuilt on 2026-12-18 after the independent review (§20). The entries above marked "as
  built" record that implementation, pending this confirmation.
- **Q28 — repaired (2026-12-17), pending the human's confirmation of the rule:** §18a. The unmarked
  form gives `3`; regression test `a_sibling_reads_an_unresolved_positional_parameter_by_reference`,
  case `foop/37/d01_unmarked_positional_read`.
- **Q25 — repaired (2026-12-17):** §19a item 6, cause found; regression test
  `a_read_of_a_statement_that_is_waiting_to_copy_waits_and_scans_again_after_relocation`, case
  `foop/37/d02_extracted_sum_after_relocation`. (Commit `09523340`'s message says "item 6 traced"; it
  was not, until `39bb9410`.)
- [ ] **Q29 — two rules added while repairing, the human's to confirm:** §18a (same-brane readers of a
  positional parameter read by reference), and §7's "a reset anchored search scans again". The second
  changes what every resetting copy does with an anchored search; no existing checked case moved.
- **Q26 — dissolved (2026-12-18):** with §20 withdrawn, a sibling's `c = b.b2` waits on the same `a`
  it would read in place, and is `3` in a copy made where `a` has a value (§19a item 7).
- [ ] **Q35 — a callee name in call position is looked up again at every concatenation, unless the
  callee had concluded** (independent review, finding F). Today:

  | Program | `v` |
  |---|---|
  | `inc = {r = #-1 + 1}; f = {g = ({q} inc)$}; v = ({inc = {r = #-1 + 100}; q = 3} f)$` | `103` — the caller's `inc` |
  | the same with `f = {h = inc; g = ({q} h)$}` | `4` — the definition's `inc` |
  | `k = {r = 5}; f = {g = ({q} k)$}; v = ({k = {r = 100}; q = 3} f)$` | `5` — bound |
  | the same with `k = {r = zz}` | `100` — rebound |

  M5 says an SF is replaced by what it found, and §19a says a name bound before a concatenation stays
  bound; but a found SF standing as a concatenation's constituent is reproduced as written (§7, §27.2),
  so whether the name stays bound depends on whether the callee had concluded and was shared. Either
  (a) a callee name binds where the call is written (`4`, `4`, `5`, `5`), or (b) it is a free name of
  the function, looked up where the function is used (`103`, `4`, `100`, `100` — the concluded case
  changes too). Not a regression: `jia` gives NK or no result on all four. Pinned as it stands by
  `awaiting_ruling_a_callee_name_in_call_position_is_looked_up_again_at_each_join`.
- [ ] **Q36 — two consequences of §18a and R7 for a relative index** (finding G; adds to Q29).
  (1) `{5, c = <<#-1>>; r = c}` leaves `r` waiting: `c` is read by reference by its sibling, so M2 does
  not un-quote it at `r`. M2 states no exception. Either §18a is an exception to M2 (as built), or
  `r = c` should give `5`. (2) `a = 1; b = {c = #-1; d = 2}; z = 9; v = b.c; w = b^` gives `v = 9` and
  `w = 9`: read from outside its brane, the unresolved `#-1` counts from the READER's line, so the
  head of `b` evaluates to a statement that is not in `b`. §18a sanctions this as the relocatable
  snippet; R7's wording covers only a brane joined behind another. `jia`: NK. Pinned as it stands by
  `awaiting_ruling_an_unresolved_relative_index_read_by_a_sibling_and_from_outside`.
- [ ] **Q37 — a reference out of a concatenation's constituent waits on a statement the constituent's
  state-keeping copy never steps again** (§19, the recorded limit). Program, measured 2026-12-24:
  `held = {a = absent; @b = {b2 = @a}}; absent = 3; v = ({zz = 1} held.b)$; w = held.b; u = <<<held.b>>>`
  gives `v` waiting, `w.b2 = 3` and `u.b2 = 3`. Accept, or should a constituent that holds such a
  reference be taken by a resetting copy? Pinned as it stands by
  `awaiting_ruling_a_reference_out_of_a_constituent_waits_on_a_statement_never_stepped_again`.
- **Q15 — answered (2026-12-18):** all of them. SF and SFF keep their names and meanings, M3 stands
  (Q4), and UFM is added (Part V). Whether `<inc>` or `@inc` is the *recommended* way to pass a function
  along is a matter for the README, not a change of rule.

# Part V — UFM `<<<…>>>`, the Unstay Foolishness Mark — DRAFT

> **Status: DRAFT PROPOSAL, implemented on the work branch 2026-12-18 (plan Phase 5c). Names and
> semantics may still change.** Ruling (human, 2026-12-18): "UFM is exactly SFF just an application
> time call. Why don't we then keep all names and meanings, and use UFM when we mean it?" This Part
> implements FOOP-26 §3 against the tree as Parts II and IV left it. Nothing in Parts I–IV changes:
> `<<…>>` is still SFF and still follows M1–M5.

## §23. What it is

SFF `<<…>>` is written where a thing is **defined** and says "do not look this up yet". By M3 it
belongs to the innermost brane it is written in, so copying that brane does not remove it.

UFM `<<<…>>>` is written where a thing is **used** and says "give me this with nothing deferred".

**The rule in one sentence: a UFM takes a constanic copy of what its content resolved to, with every
SF, SFF and UFM mark removed at every depth — nested branes included — and every state reset, and steps
that copy where the UFM stands.**

Side by side, for a copy that is not beneath an SF:

| | removes an SFF written directly in the statement used | removes an SFF inside a nested brane |
|---|---|---|
| a plain name (M2, M3) | yes | no |
| `<<<…>>>` | yes | yes |

## §24. The life of the mark

| Stage | UFM `<<<…>>>` |
|---|---|
| Initialization | An ordinary operator node (`FirSpec::UnstayFoolish`) over ordinary content. Never synthesized |
| Stepping | (1) Its content steps under whatever scope the UFM itself has — beneath an SFF its unanchored searches are intercepted like any others. (2) It copies what the content resolved to: marks removed at every depth, states reset, even when the UFM is beneath an SF. (3) The copy steps where the UFM stands, under `ArenaScope::under_ufm`, which is absorbing: an SF met below does not make later copies keep state |
| Constanic | Holds the copy as its result. CONSTANT when the copy concluded, WOCONSTANIC while it waits, NK if it is NK |
| During a copy | "A UFM does not survive its own copy": once it has a result, a copy carries the result. One that has not stepped is reproduced as written; another UFM's copy removes it |
| Rendering | Once it has a value, the value. Until then, as written |

Syntax is FOOP-26 §3.2's angle-run rule: a run of one, two or three `<` opens SF, SFF or UFM; an opener
run of four or more is rejected; closers split by nesting depth, so `<<a + <<b>>>>` still parses as it
did. Nested marks whose openers would touch are written with a space: `<<< <<q>> >>>`.

## §25. Measured

All on the work branch; cases in `foolish-ubca2/einmo_suite/input/foop/37/`.

| Program | Result | Case |
|---|---|---|
| `boom = 9; inner = {v = <<boom>>}; plain = inner; boom = 1; plain.v` | `1` | `s01` |
| the same with `unstayed = <<<inner>>>` | `unstayed` is `{v = 9}`; `unstayed.v` is `9` | `s01` |
| `n = 100; f = {out = {a = <<n>>; b = @a * 2}}; plain = ({n = 3} f)$` | `plain.a` is `100`, `plain.b` waits (the M3 hazard) | `s02` |
| `whole = (<<<{n = 3} f>>>)$` — UFM around the whole concatenation | `{a = 3; b = 6}` | `s02` |
| `early = ({n = 3} <<<f>>>)$` — UFM around the function alone | `{a = 100; b = 200}` | `s02` |
| `c = <<boom>>` read as `c` and as `<<<c>>>` | the same | `s03` |
| `({3} inc)$` and `({3} <<<inc>>>)$`, parameters in SFF | `4` and `4` | `s03` |
| `< <<<inner>>> >` where `inner = {v = late}` and `late` is defined after it | the copy is `{v = 5}`; `<inner>` alone stays unresolved | `s04` |
| `t = << <<<s>>> + b >>; want_3 = t` | `t` waits; read, it is `3` | `s04` |
| a function with its lookup table inside and the recursive row in `<<…>>`, called as `({n = 2} <<<down>>>)$` | `0`, as the plain call (it ran to the step limit before §19b's copy rule; was Q33) | unit test only |

**Where the UFM is written matters** (row 4 against row 5). Around the function alone, the marks come
off before the concatenation is made, so a marked statement runs where the UFM stands, out of reach of
the argument. Around the whole concatenation they come off in the flat brane the concatenation builds,
where the argument is in reach. To call a function and have its nested marked statements run with the
argument, write `(<<<{…} f>>>)$`.

**What it costs** (last row). A function that keeps its lookup table inside it relies on M3: the SFF on
the recursive row must survive the call's copy. A UFM removes it before any row is selected.

## §26. When to reach for it

- **A marked statement inside a brane must run now, here:** `<<<x>>>`. This is the M3 hazard of
  `s02` — a function returning a brane of marked members.
- **Pass a thing along intact, or read it without a copy:** not UFM — `<x>` or `@x` (Part IV).
- **A lookup table whose unselected row must not run:** not UFM — keep the SFF on the row, or put the
  lookup table outside the function and read it as `@rows`.
- **Often simpler than a UFM:** move the mark outside the braces. `out = <<{a = n; b = n * 2}>>` is
  removed by the call itself (M2), and needs nothing at the call site.

## §27. Choices made where FOOP-26 §3 was silent or the tree had moved on

1. **What is copied is what the content resolved to** (`content.value()`), not the content node. For a
   name that is the copy the search took; the UFM then copies that with marks removed.
2. **A mark standing as a concatenation's constituent is kept**, as in the ordinary copy (M4, and the
   SF the compiler puts around a bare search constituent). Those are how a concatenation is written;
   removing them would change how every call inside the copied thing is made.
3. **A UFM as a constituent** (`{3} <<<f>>>`) is built as written and the concatenation takes its
   result.
4. **An unconcluded UFM renders as written.** FOOP-26 §3 has a constanic UFM render as its result; here
   that holds once it has a value. Until then it prints as `<<<…>>>`, like every other unconcluded
   process, so the rendering still parses back to the program. Related to Q30.
5. **The closers are split by the parser** (`Parser::expect_closer`), with no `>>>` token: the lexer
   already fuses `>>`, and each open mark takes the `>` it needs. The `>` of one closer may not be
   separated by space.
6. **`under-ufm` is a step parameter** (`ArenaScope::under_ufm`) beside `under_sff`, not FOOP-26 §2's
   three-valued status enum, which was never built.
7. **Marks that already reached a value are not rebuilt.** A copy shares every conclusive node, a
   concluded mark included; it defers nothing.

## §28. Open questions of this Part

- [ ] **Q32 — is `(<<<{…} f>>>)$` an acceptable spelling** for "call, and run the nested marked
  statements with the argument"? `({…} <<<f>>>)$` reads more naturally and does not do that (§25).
- [ ] **Q33 — the call through a UFM that does not conclude** (§25, last row) ran to the step limit. It was
  the self-mention regress (`{n = n - 1}` reads its own name); repaired with §19b's copy rule, 2026-12-24.
- [ ] **Q34 — an SF around a concluded brane renders with its mark** (`rerun = <{v = 5}>` in `s04`).
  Older than this Part; noticed here.

## References

- Prior FOOPs: FOOP-07 (§4.2), FOOP-23, FOOP-26 (§2, §3), FOOP-34, FOOP-36, FOOP-46, FOOP-55 (on branch
  `origin/worktree-foop-55-event-handlers`, §5, §8, §9), FOOP-86 (§6).
- Code: `foolish-ubca2/src/fvm_storage.rs` (`ArenaScope`, `step_inner`, `revive_constanic`,
  `MarkPlace`), `foolish-ubca2/src/fvm_storage/compiler.rs` (`build_concat_element`),
  `foolish-ubca2/src/fvm_storage/search_dispatch.rs`, `foolish-ubca2/src/sequencer.rs`.
- User-facing description: `README.md` §"Calls and Marks".

## Last Updated

**Date**: 2026-12-31
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Merged the stepper/search-cost branch (`claude/foop-37-perf-1346c51b`) onto the nesting-limit head. §11 Limits: source nested past 128 levels or 384 tree levels is a parse error, not a native stack overflow (oracle2 P1/P2). §19 (c) keeps both the limit of the exception (`foop/37/w02_call_in_an_argument_through_a_lookup_table`) and the final rule for (c). Earlier entries: see `git log docs/foop/FOOP-37.md`.
