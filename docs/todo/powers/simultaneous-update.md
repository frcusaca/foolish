# Proposal: updating several loop names at once (2026-12-29)

For the owner. No code was written. Every claim carries a tag: **[ran: program, output]** (run with the existing
`foolish-cli`, programs kept only in this document), **[read: file, function]**, or **[inference]**.

The standing rule (`AGENTS.md`, "The Standing Goal", step 5) is that a new power comes only when the same
awkwardness shows up in several programs AND the owner has been asked. This is that ask.

## 0. The short answer

Four findings, in the order they matter.

1. **A working idiom exists today, and it is short.** Put the updates in an order where each name is rewritten
   only after everything that reads its old value, and use one temporary per cycle. Fibonacci needs one
   temporary instead of three; gcd needs one instead of two. A second idiom, a snapshot of the old state kept
   in the function (`old = {a = a; b = b}`, read as `old.b`), needs none at the call. Both are in section 2A.
2. **The counts in the five ergonomics files overstate the pain.** They count programs that WRITE the temporary
   pair (`a = na`), not programs that NEED it. Mechanically rewriting every ladder program into the natural
   form gave the same answers in 97 of 132 reliably converted programs (about 73 percent). In 35 it did not:
   32 gave a silent wrong value and 3 gave no answer (section 1.3). The trap is real but is a quarter of the
   programs, not all of them.
3. **Collatz is not an example of the trap.** Its natural form is already correct today (section 1.2).
4. **My recommendation is the smallest thing: adopt and teach the idiom, and if you want a power, take the
   per-statement marker (design B), which moves no existing result.** Design C, the changed default, would move
   about 135 checked cases and is not recommended.

## 1. The problem

### 1.1 What the awkwardness is

A call joins the argument brane in front of the function. The statements of the argument brane are copied into
one flat brane, in order, and every name in them is looked up INSIDE that joined brane, from the statement's own
line backward [read: `docs/foop/FOOP-37.md` section 7; `foolish-ubca2/src/fvm_storage/search_dispatch.rs`,
`populate_concat_helpers`, which copies every constituent's statements into one helper brane with their state
reset]. The search for a name looks at the lines before the reading line in the joined brane, then at the
enclosing branes [read: `search_dispatch.rs`, `ib_search_by_pattern` then `ab_search_by_pattern`]. So the second
statement of `{a = b; b = a + b}` finds the NEW `a` written one line above it. The first statement's `b` finds
nothing above it in the brane and goes on to the caller's `b`, which is why only the second statement goes wrong.
Names that appear on the left of a statement also hide the caller's name of the same spelling for every later line.

### 1.2 Three real programs

**Fibonacci** (`foolish-ubca2/einmo_suite/input/problems2/03_fibonacci.foo`). Today's form, with temporaries:

```foolish
value = ({na = b; nb = a + b; nk = k - 1; a = na; b = nb; k = nk} go)$
```

Natural form:

```foolish
value = ({a = b; b = a + b; k = k - 1} go)$
```

With `k = 12; a = 0; b = 1` the program with temporaries prints `f12 = 144`; the natural form prints
`f12 = 2048` [ran: Fibonacci with both forms, 144 and 2048]. No alarm, no unknown. The natural form read the new
`a` in `b = a + b`, so `b` doubled every round (2 to the power 11 is 2048).

**gcd** (`.../input/euler/c01_gcd.foo`). Today:

```foolish
value = ({nx = y; ny = x - x / y * y; x = nx; y = ny} gcd)$
```

Natural: `({x = y; y = x - x / y * y} gcd)$`. The three checks in the file want 6, 1 and 21. Today they print
6, 1, 21; the natural form prints 18, 5, 462 [ran: gcd both forms]. Those are the first argument, not the answer:
`y = x - x / y * y` read the new `x`, which is the old `y`, so `y` became 0 at once and the loop stopped early.

**Collatz** (`.../input/problems2/10_collatz_steps.foo`). Today:

```foolish
value = ({nn = @next~key=({{n, 2, 'mod}$, 0, 'eq}$)&#1; nsteps = steps + 1; n = nn; steps = nsteps} go)$
```

Natural: `({n = @next~key=(...)&#1; steps = steps + 1} go)$`. Both print 8, 0, 6 for the three checks
[ran: Collatz both forms]. Each update reads only its OWN name (and a name reading itself skips to the caller's
value, see `FOOP-37.md` section 19b), so no statement reads another updated name. The temporaries in this
program are not needed. This matters: it is the most common shape in the ladders (section 1.3).

A Collatz-family program that does go wrong is `.../input/problems3/28_hailstone_sum.foo`, which also adds `n`
into a running total: `({n = @next...; acc = acc + n} go)$` prints 1, 32, 282 where the checks want 1, 36, 288
[ran: hailstone natural form]. Write `{acc = acc + n; n = @next...}` (sum first) and it is right.

### 1.3 How many programs are really hit (measured)

The ergonomics files report it as: Euler 27 of 28 programs, problems 20 of 22, problems2 30 of 31, problems3
22 of 32, problems4 33 of 33 (`docs/todo/euler/ergonomics.md` E1, `docs/todo/problems/ergonomics.md` P1,
`docs/todo/problems2/ergonomics.md` E1, `docs/todo/problems3/ergonomics.md` E1,
`docs/todo/problems4/ergonomics.md` E1). The request that started this document quoted 32 of 32 for the third
ladder; the file says 22 of 32, and my own count finds 24 of 32 (an `X = nX` text match). I quote the files.

I wrote a throwaway script that rewrote every ladder program (146 files) into the natural form: drop each
`X = nX` line and let `nX = ...` become `X = ...` in its place. Then it ran both versions and compared every
top-level value line. [ran: script over all five ladders]

| Result | Programs |
|---|---|
| no temporary pairs written at all | 12 |
| natural form gives the same answers | 97 |
| natural form gives a different answer | 35 (32 silent wrong value, 3 no answer: two run out of steps, one unknown) |
| script could not convert reliably (a temporary is read by another statement) | 2 (problems4/06, problems4/07) |

I then ordered each rewritten brane so each name is rewritten after its readers, with one extra temporary only
where two names read each other (a cycle). 419 temporary pairs across the ladders become 25 temporaries in 20
programs. 126 programs gave the same answers; 8 did not convert right because my script is crude (a plain update
such as `cnt = 1` mixed in, a nested call, a helper temporary read by two statements), so they are NOT language
results and I have not hand-fixed them [ran: ordering script]. The 8 are euler/p04, euler/p08, problems/19,
problems2/16, problems2/23, problems4/06, problems4/07, problems4/21.

## 2. Candidate designs

### 2A. No new power: an idiom

**What does NOT work** (all with Fibonacci, all printed 2048, so equal to the natural form's wrong value):
`{a = @b; b = @a + @b}`, `{a = <b>; b = <a> + <b>}`, `{a = <<b>>; b = <<a>> + <<b>>}`,
`{a = <<<b>>>; b = <<<a>>> + <<<b>>>}`, `{a = @<b>; b = @<a> + @<b>}`. `{a = ({} b); ...}` gave unknown
("concatenation constituent indexes where it's not a brane") [ran: each form]. Reason: each of these still looks
up `a` in the brane where it is written, which holds the NEW `a`. A mark only changes WHEN a name is looked up,
not WHERE the search starts [read: `FOOP-37.md` sections 4, 5 and 18; inference for the "not where" part].

**What works.**

*Idiom A1: order, plus one temporary per cycle.* Rewrite a name after every reader of its old value.

```foolish
({t = a + b; a = b; b = t; k = k - 1} go)$        !! Fibonacci: one temporary, not three
({t = x - x / y * y; x = y; y = t} gcd)$          !! gcd: one temporary, not two
({acc = acc + n; n = @next~key=(...)&#1} go)$     !! hailstone: no temporary
```

Fibonacci gives 144 and gcd gives 6, 1, 21 [ran: both]. A variant with no temporary at all exists for Fibonacci
only, by arithmetic: `{b = a + b; a = b - a; k = k - 1}` gives 144 [ran]; it is a curiosity, not an idiom.
Measured across the ladders: 419 temporary pairs become 25 temporaries in 20 programs (section 1.3).
Cost: the Foolisher must see the dependency order by eye. The wrong order is silent. [ran: `{b = a + b; a = b; ...}` gives 2048]

*Idiom A2: a snapshot of the old state, kept in the function.*

```foolish
go = {old = {a = a; b = b; k = k}; r = @rows~key=({k, 0, 'eq}$)&#1};
... ({a = old.b; b = old.a + old.b; k = old.k - 1} go)$
```

The call has no temporaries and reads straight; `old.b` means "the `b` before this call". Fibonacci gives 144
and gcd gives 6, 1, 21 [ran: both]. It also works with two functions that each carry their own `old`, one called
inside the other's argument: a total of gcd(i, 12) over i = 1 to 6 gave 17, which is correct [ran: nested loop].
Why it works [inference, matches the runs]: the call's argument lines come BEFORE `old` in the joined brane, so a
search for `old` from an argument line finds nothing in that brane and climbs to the previous round's `old`.
Cost: one extra statement per function and `old.` on every read; the reader must trust the order rule.
Not measured: the extra step cost per loop round (the printed output does not show it).

Neither idiom changes the language. Both depend on reads by position inside a brane, which the owner's first
async ruling (`docs/todo/async-fvm/design-iteration-1.md`, Q1: a statement is ready when what it depends on is
ready, not by position) may later change; if it does, A1 changes meaning and A2 mostly survives [inference].

### 2B. A new marker: parallel assignment, chosen per statement

Syntax candidates in the language's own style:

- **B1 (my pick): a different assignment arrow.** `{a <- b; b <- a + b; k <- k - 1} go`, written with the
  Unicode arrow `←` as the language prefers (`{a ← b; b ← a + b} go`). Read it as "a becomes b, as b was
  before the call". Per statement, so a brane can mix ordinary and parallel lines; like `=$` and `=^` it is part
  of the assignment sign, no spaces. Does not reuse an existing mark: `@`, `<…>`, `<<…>>` and `<<<…>>>` were
  tried and do not do it (section 2A) [ran].
- **B2: a prefix on the brane.** `⇉{a = b; b = a + b} go`: every statement in it is parallel. Fewer characters
  on long argument lists, but a brane that needs one ordinary line (such as a helper) cannot say so.
- **B3: a keyword.** Not offered: the language has no keywords.

*Meaning.* The right-hand side of a parallel statement is looked up starting at the enclosing branes, skipping
the earlier lines of its own brane. So it sees the caller's values and never a sibling. Names the function
defines later in the joined brane are not visible to it (they come after), exactly as for any argument today.

*What it does to the three programs.* Fibonacci `({a ← b; b ← a + b; k ← k - 1} go)$`, gcd
`({x ← y; y ← x - x / y * y} gcd)$`, Collatz is unchanged (it already works) [inference; not runnable, the
marker does not exist].

*What existing results could change.* None, because a program that does not write the arrow is read as before
[inference]. Nothing in `einmo_suite/input` uses the arrow.

*Implementation sketch.* A flag on the statement, set by the compiler, carried across copies the way the
by-reference flag `@name = ...` is (FOOP-37 section 18, point 4). In the unanchored name, value and `#-N` searches,
a statement with the flag starts the climb at its enclosing brane instead of scanning the brane's earlier lines
[read: `search_dispatch.rs`, `ib_search_by_pattern` is where the earlier-lines scan starts, and
`ab_search_by_pattern` is where the climb to enclosing branes starts]. Lexer: one new token; parser: one new
assignment form; compiler: set the flag where statements are built (`compiler.rs`, near `build_concat_element`).
Cost: small; roughly the size of the `@name =` flag.

*One thing to check with the owner.* The async ruling Q2 says a descendent brane searches its immediate and
ancestral branes "without skipping parents" unless there is a proof. B skips SIBLINGS in the statement's own
brane, never a parent, and only where the writer asks for it. I read that as allowed, but it is yours to say.

### 2C. Change the default

Every non-final constituent of a join (the arguments) would look up its right-hand sides in the caller, and the
function's names would be bound after. Then `({a = b; b = a + b} go)$` is simply correct.

*What it breaks.* All of these read an earlier sibling inside an argument brane today and would find the caller's
value or nothing instead:

- every temporary pair `a = na` (the reader `a = na` finds `na` in its own argument brane). A text scan finds
  about 135 ladder programs plus `foolish-ubca2/einmo_suite/input/arith/overflow_in_a_loop.foo`,
  `.../foop/37/w01_call_in_an_argument_in_a_loop.foo` and `.../misc/concat_sf_f_more.foo` [ran: text scan; the
  count is approximate, I did not run each program under the changed rule since the rule does not exist].
  The ladder programs would stop giving their checked answers silently, because a stale `na` from the previous
  round would be read instead: a worse trap than the one being fixed [inference].
- helper statements read by later argument lines, in `problems2/16_modular_inverse.foo` (`q`),
  `problems4/17_adapter_array.foo` and `problems4/33_egyptian_fractions.foo` (`t`) [read: those files].
- partial application and parameters supplied from the argument side, if their arguments read each other.

*Which rulings it touches.* The README sentence "Statements resolve inside the joined brane" (README section
"Calls and Marks") and FOOP-37 section 7 (human, 2026-12-15). The human's own example survives:
`{a=1, {a=-1}{b=2, c=a}}` gives `c = -1` because the reader `c = a` is in the LAST constituent, which would still
resolve inside the joined brane [inference; `.../input/foop/37/u10d_resolves_in_joined_brane.foo` should be
unchanged]. What reverses is the ruling for everything written in the earlier constituents. A join is written
the same way whether it is a call or not (`{3} inc`, `{a = 1} {b = 2}`), so "the argument" must be defined as
"every constituent but the last", which is a new rule [inference].

*Implementation sketch.* The same flag as B, set by the compiler on every statement of a non-final constituent
(`compiler.rs`, `build_concat_element`), plus a way for the temporaries idiom to keep working or be retired.
Cost: the flag is small; re-signing about 135 checked cases and rewriting the ladder programs is not.

### 2D. Positional arguments only (already supported)

```foolish
go = {@a = #-3; @b = #-3; @k = #-3; r = @rows~key=({k, 0, 'eq}$)&#1};
... ({b, a + b, k - 1} go)$                       !! f12 = 144
```

Unnamed statements cannot hide a name, so `a + b` reads the caller's `a`. Fibonacci gives 144; gcd
(`({y, x - x / y * y} gcd)$`, `gcd = {@x = #-2; @y = #-2; ...}`) gives 6, 1, 21; Collatz
(`({@next~key=(...)&#1, steps + 1} go)$`, `go = {@n = #-2; @steps = #-2; ...}`) gives 8, 0, 6 [ran: all three].
A mixed form where one update reads only itself stays named (`({b, a + b, k = k - 1} go)$` gives 144 [ran]).

Why it is not the answer for named state: every call must pass all the state, in the callee's order; the callee
needs one `@name = #-N` line per name, with N counting lines (so a named line in the argument changes every
index after it, which is how the mixed form works only by luck of order); the first call `({0, 1, 12} go)$`
loses the names that make it readable; and a program with seven names (`problems4/18_adapter_arrangements.foo`)
has seven positions to keep straight [inference]. It is a good tool for two or three values and is the honest
alternative if the owner wants no new power.

## 3. Recommendation

1. **Add nothing to the language for now; document A1 and A2** in the README's "Calls and Marks" section as
   the way to write a state update, with the warning that the natural form can give a silent wrong value
   (Fibonacci 2048). The ladders are the evidence that the idiom is enough: 419 temporary pairs become 25.
2. **If the owner still wants a power, take B1 (the per-statement arrow `←`).** It is the smallest change that
   fixes the silent wrong value, it moves no existing result, and it is opt-in so Q2's "no skipping" concern is
   met by the writer's explicit mark. Do not take C: it moves about 135 checked cases and makes the temporaries
   idiom a silent trap.
3. **Independently of the choice, consider a cheap alarm instead of a power**: warn when an argument statement
   reads a name that an EARLIER line of the same argument brane defines and the caller also defines. That would
   turn the silent wrong value into a message, and costs no syntax [inference; not designed or measured].

## 4. Questions for the owner

1. Should the README teach the order-and-one-temporary idiom (2A) as the standard way to update several names, and
   close this item? Example: `foolish-ubca2/einmo_suite/input/problems2/03_fibonacci.foo` would shrink from
   three temporaries to one (`{t = a + b; a = b; b = t; k = k - 1}`).
2. If a power is wanted, do you prefer it per statement (`a ← b`, B1) or per brane (B2)? Example of why this
   matters: `foolish-ubca2/einmo_suite/input/problems4/33_egyptian_fractions.foo` mixes a helper (`t`, an
   ordinary line that later lines read) with updates, which B1 handles in one brane and B2 cannot.
3. Is a statement that skips the earlier lines of its own brane, only when it carries the marker, consistent with
   your Q2 ruling ("without skipping parents", `docs/todo/async-fvm/design-iteration-1.md`)? Example: B1 on
   `euler/c01_gcd.foo` reads `y` from the caller, not from the argument brane above it.
4. Would you accept changing the join (C) so that arguments resolve in the caller, knowing it reverses the
   README sentence "statements resolve inside the joined brane" for argument branes and silently changes about
   135 checked cases? Example it keeps: `.../input/foop/37/u10d_resolves_in_joined_brane.foo`; examples it
   changes: `.../input/misc/concat_sf_f_more.foo` (`f1`'s `a` reads its sibling `b`).
5. Should the ergonomics files be corrected to say "35 of 132 programs give a wrong answer without the
   temporaries, 97 do not need them", so the next ranking uses need and not text? Example: Collatz
   (`problems2/10_collatz_steps.foo`) is counted today and does not need its temporaries.
6. Does the "ready by dependency, not by position" ruling (async-fvm Q1) change what an earlier line means
   for a later one? If it does, A1 as written stops being safe, and B1's wording ("skip the earlier lines")
   needs to be restated as "do not depend on siblings".

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: First version: the awkwardness measured over 146 ladder programs, four designs with runs, a recommendation and six owner questions.
