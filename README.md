# Foolish Programming Language

*Where proximity meets computation, and containment creates clarity*

[![License](https://img.shields.io/badge/license-Open%20Source-blue.svg)](#)
[![Status](https://img.shields.io/badge/status-Active%20Development-green.svg)](#)
[![Einmo Output](https://github.com/frcusaca/foolish/actions/workflows/einmo-gate-output.yml/badge.svg)](https://github.com/frcusaca/foolish/actions/workflows/einmo-gate-output.yml)
[![Einmo Checked](https://github.com/frcusaca/foolish/actions/workflows/einmo-gate-checked.yml/badge.svg)](https://github.com/frcusaca/foolish/actions/workflows/einmo-gate-checked.yml)
[![Einmo Verified](https://github.com/frcusaca/foolish/actions/workflows/einmo-gate-verified.yml/badge.svg)](https://github.com/frcusaca/foolish/actions/workflows/einmo-gate-verified.yml)

## Welcome to the Future of Programming

Foolish is a revolutionary programming language that reimagines how humans interface with computers.
Built from the ground up for the 21st century, Foolish combines functional programming elegance with
intuitive natural metaphors to create a uniquely expressive and powerful development experience.

### Why Foolish?

- **Nature- and Life-Inspired Design**: Programming concepts mirror natural processes like cellular
  organization and proximity-based interactions found throughout living systems
- **High Semantic Throughput**: Express complex ideas with minimal cognitive overhead and remarkably
  low temporal latency
- **Advanced Search Capabilities**: Revolutionary brane search system for navigating and querying
  code structures with unprecedented flexibility
- **Compositional Architecture**: Functions, objects, and data structures unify seamlessly through
  elegant concatenation patterns
- **Concise and Sweet Syntax**: Extensive syntactical sugaring focuses your attention on logic
  rather than ceremony

### Our Vision and Goals

Foolish aspires to become the natural way anyone thinks about interacting with computers. We are
building toward a future where programming is:

- **Maximally Human**: Accessible, ergonomic, and adaptable design that is precise and
  high-functioning for human use
- **Safe and Precise**: Side-effect-free abstract functional programming foundation ensures
  reliability and predictability
- **Completely Transparent**: Full code transparency enables unprecedented understanding and
  debugging capabilities
- **Automatically Enhanced**: Built-in hooks support automatic programming, formal proofs,
  verification, and computing with uncertainty
- **Bidirectionally Communicative**: The system maximizes both human-to-computer and
  computer-to-human communication efficiency
- **Grounded in Reality**: Built-in methods seamlessly connect abstract thought to real-world
  implementations

A Foolisher might say the variable is *nye* (says 'nigh', any pre-constanic state) when they
encounter a FIR that has not reached constanic, or that it's *constanic* (says 'cons-TAN-nic',
constant in context) when it has reached a terminal evaluation state — one of WOCONSTANIC,
ECONSTANIC, CONSTANT, INDEPENDENT, or NK — and no further stepping is needed in the current
context. We say "that's a no-no" when we see `???` (NK). Fully evaluated expressions are values
that have achieved CONSTANT.

---

## Running the Rust Implementation

Requires Rust (cargo) installed.

```bash
cargo build --package foolish-cli --release
```

**Run a `.foo` file:**

```bash
cargo run --package foolish-cli -- run path/to/program.foo
```

**Debug with step-by-step evaluation:**

```bash
cargo run --package foolish-cli -- step path/to/program.foo
```

**Interactive REPL:**

```bash
cargo run --package foolish-cli -- repl
```

Type `{` to start a brane — the REPL accumulates lines until braces balance, then compiles, evaluates, and prints the result. Press `^D` to exit.

**Run all tests:**

```bash
cargo test --workspace                                   # all unit tests, all crates
cargo test -p foolish-ubca2 --lib -- einmo_gate_checked   # einmo approval gate (output == checked)
```

**Approval tests (einmo) — the three gates:**

```bash
cargo test -p foolish-ubca2 --lib -- einmo_gate_output    # every input evaluates + self-verifies in output/
cargo test -p foolish-ubca2 --lib -- einmo_gate_checked   # output matches the signed checked/ baseline
cargo test -p foolish-ubca2 --lib -- einmo_gate_verified  # checked matches the human-signed verified/

# Review and promote:
einmo compare output checked foolish-ubca2/einmo_suite    # see what changed
einmo promote output to checked foolish-ubca2/einmo_suite # promote (ONLY after the Promotion Review Gate — see foop.md)
poor_einmo.sh foolish-ubca2/einmo_suite                   # interactive review
```

**Snapshot workflow**: Run a test → if output differs, einmo reports the divergent sections →
review with `einmo compare` → promote with `einmo promote output to checked`.
Use `poor_einmo.sh` for the interactive review loop (vim-based).

Foolish programs use the `.foo` extension and embrace a philosophy where **proximity creates
combination** and **containment enables organization**. The language provides rigorous abstraction
capabilities while maintaining interfaces that ground your computations to the physical and
biological realities you want to model.

## Running specific tests

**The central reference for running ONE test case or a SUBSET of cases** — the fast-iteration
loop while developing a feature. FOOP plan checkboxes link here and name their cases; the
command forms live ONLY in this section, so when the tooling changes (the einmo CLI is still
evolving), this one section is what gets updated.

A subset run is a development-loop ANALYSIS tool — it never replaces the full suite. At every
sub-section and phase boundary, the canonical judgment is:

```bash
cargo test --workspace                                   # all unit tests
cargo test -p foolish-ubca2 --lib -- einmo_gate_checked   # einmo approval gate
```

### Unit tests — select by name filter

`cargo test` selects tests by name filter after `--` (substring match on the full test path):

```bash
# One test group (every test whose full path contains "step_until"):
cargo test -p foolish-ubca2 --lib -- step_until

# Batch — several filters in ONE invocation; a test matching ANY filter runs:
cargo test -p foolish-ubca2 --lib -- step_until creation_viewed_from value_search

# Exactly one test, by full path (no substring matching):
cargo test -p foolish-ubca2 --lib -- --exact \
    fvm_storage::tests::step_until_line_number_finds_line

# Discover test names to filter on:
cargo test -p foolish-ubca2 --lib -- --list value_search
```

### Einmo cases — select with `--filter` and file arguments

The einmo GATE tests (`einmo_gate_output|checked|verified`) always evaluate the WHOLE suite —
they have no case selection. Case selection lives in the einmo CLI and works on the throwaway
`output/` stage only: a subset run never touches `checked/` or `verified/`.

The evaluator command below pipes each case's source through the Foolish CLI via `/dev/stdin`;
`head -c -1` strips the trailing newline so the result matches the gate byte-for-byte. Run from
the repository root and build the binaries first: `cargo build -p foolish-cli -p einmo` (then
use `einmo` from your PATH, or `./target/debug/einmo`).

```bash
# Re-evaluate ONE case, then compare it against the signed checked/ baseline:
einmo evaluate foolish-ubca2/einmo_suite \
    --command "sh -c './target/debug/foolish-cli run /dev/stdin | head -c -1'" \
    --filter "foop/23/name_value_atomic"
einmo compare output checked foolish-ubca2/einmo_suite \
    foop/23/name_value_atomic.foo.einmo

# Batch — the filter is a substring of the case path, so a shared prefix selects
# many cases at once (here: every foop/23 case). Cases sharing no substring need
# one invocation per group:
einmo evaluate foolish-ubca2/einmo_suite \
    --command "sh -c './target/debug/foolish-cli run /dev/stdin | head -c -1'" \
    --filter "foop/23"

# Compare several SPECIFIC cases in one invocation (mirror-relative paths):
einmo compare output checked foolish-ubca2/einmo_suite \
    foop/23/name_value_atomic.foo.einmo \
    foop/23/comprehensive.foo.einmo \
    misc/simple_addition.foo.einmo

# Which cases exist / currently differ:
einmo list foolish-ubca2/einmo_suite --filter "foop/23" --differing
```

Note: einmo skips re-writing an output file whose evaluated body is unchanged; a file it DOES
rewrite gets einmo's default `①` envelope separator rather than the suite's `!!` Foolish
separator. That is framing only — the gate compares section bodies — but do not commit the
churn: `git checkout -- foolish-ubca2/einmo_suite/output/` restores the gate-written framing.

If a subset run reveals a divergence, that is broken code, not a stale baseline — fix the code;
never `einmo promote` to make the diff go away (see `rust_instructions.md` §"Phase-by-phase
testing discipline").

---

## Documentation Layout

- **ubc1** — `docs/ubc1/` — current development version based on message-passing infrastructure
- **ubc0_1** — `docs/ubc0_1/` — reimplementation of ubc0 semantics using clarified microstates from ubc1 design
- **ubc0 (legacy)** — `docs/vintage_legacy/` — original UBC implementation, legacy reference

### Shared Documentation

The following documentation applies across all versions and remains at `docs/`:

- **why/** - Design philosophy and motivations (version-agnostic)
- **howto/** - Literate programming tutorials
- **styleguide.md** - Code style and formatting conventions
- **DOC_AGENTS.md** - Guidance for AI agents working on the codebase

## For AI Agents and Contributors

**AI coding assistants** (Claude Code, GitHub Copilot, Cursor, and others) should consult
**[AGENTS.md](AGENTS.md)** for comprehensive development guidance including:

- Environment detection
- Build requirements (Rust)
- Build commands
- Project structure (the Rust workspace)
- The Unicellular Brane Computer (UBC) implementation details
- Testing workflows (unit tests, approval tests)
- Git workflow and branch naming conventions for AI agents
- Common development tasks with complete examples

`AGENTS.md` is specifically written to enable AI agents to effectively contribute to the Foolish
project with minimal friction.

### Working with FOOPs (Foolish Optimization Process)

Language design proposals are tracked as FOOPs in `docs/foop/`. FOOP
filenames use a little-endian numbering convention — the digits in
`FOOP-XY.md` are written front-to-back, so `FOOP-31.md` is the FOOP
*after* `FOOP-21.md` (chronological order is recovered by reversing the
digits). The filename digits are the identifier; do not use the
frontmatter `foop:` sort key as the identifier in prose.

When creating a new FOOP or auditing the directory, use the helper
script — it handles the encoding for you:

```bash
python3 docs/foop/scripts/foop_check.py check      # verify no numbering gaps
python3 docs/foop/scripts/foop_check.py gen_next   # filename for the next FOOP
python3 docs/foop/scripts/foop_check.py list       # all FOOPs in chronological order
python3 docs/foop/scripts/foop_check.py get_last   # most-recently-created FOOP
```

See [foop.md](foop.md) for the full FOOP specification — the numbering
convention, the two-file (`FOOP-#.md` spec / `FOOP-#.plan.md` plan) layout,
plan construction, and the checkbox lifecycle. `AGENTS.md` carries only a
short summary and likewise points to `foop.md`.

## Key Features That Set Foolish Apart

### 🧬 Bio-Inspired Programming Model

Unlike traditional languages that force you to think in terms of machines, Foolish lets you think in
terms of natural systems. Branes mirror cellular organization, proximity drives interaction, and
containment enables natural hierarchies.

### 🔍 Revolutionary Search as First-Class Citizen

Stop scrolling through endless files. Foolish's integrated search system lets you query your code
from within the language itself. Find code by variable name, by value, or by association.

### 🎯 Functional Purity with Real-World Grounding

Enjoy the safety and predictability of pure functional programming while maintaining seamless
interfaces to the messy, stateful real world. The best of both paradigms, unified.

### 🔗 Natural Composition Through Proximity

Functions, data, and objects combine simply by being placed near each other. No complex import
systems, no verbose inheritance hierarchies—just natural, intuitive composition that mirrors how
ideas naturally combine in human thought.

### 🍯 Sweetened Syntax, Powerful Semantics

Extensive syntactical sugar means you write what you mean, not what the compiler wants. Focus on
your logic while Foolish handles the ceremony.

### 🤖 Built for the AI Age

Native support for uncertainty, automatic program generation, formal verification, and human-AI
collaborative programming. Foolish doesn't just run on computers—it bridges human and computational
intelligence.

### 👼 Built for Good

As we stand at the precipice of evolution, we must imbue our creations with all the best that we
have come to know. Foolish aims to be built for good, not evil.

---

## Table of Contents

- [Branes: The Foundation](#branes-the-foundation)
- [Sizes](#sizes)
- [Comments](#comments)
  - [Line Comments](#line-comments)
  - [Block Comments](#block-comments)
- [Expressions and Values](#expressions-and-values)
- [Names and Scope](#names-and-scope)
- [The Unknown](#the-unknown)
- [Renaming](#renaming)
- [Calls and Marks](#calls-and-marks)
  - [A call is a concatenation](#a-call-is-a-concatenation)
  - [The two marks](#the-two-marks)
  - [When a mark comes off](#when-a-mark-comes-off)
  - [Taking every mark off at the place of use: UFM (DRAFT)](#taking-every-mark-off-at-the-place-of-use-ufm-draft)
  - [Search to value and search to reference](#search-to-value-and-search-to-reference)
  - [Choosing: a table and a selection](#choosing-a-table-and-a-selection)
  - [Recursion](#recursion)
  - [Updating the state of a loop](#updating-the-state-of-a-loop)
  - [What is settled and what is draft](#what-is-settled-and-what-is-draft)
  - [Limits today](#limits-today)
  - [Open questions you may hit](#open-questions-you-may-hit)
- [Names, Searches, and Bounds](docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md) - Comprehensive guide to naming, search system, and detachment
  - [Names and Ordinates](docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md#names-and-ordinates)
  - [Scope and Name Resolution](docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md#scope-and-name-resolution)
  - [The Search System](docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md#the-search-system)
  - [Detachment Branes](docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md#detachment-branes-controlling-scope-boundaries)
  - [Search Paths](docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md#search-paths)
- [Advanced Features](docs/vintage_legacy/ADVANCED_FEATURES.md)
  - [Brane Operations](docs/vintage_legacy/ADVANCED_FEATURES.md#brane-operations)
  - [Control Flow](docs/vintage_legacy/ADVANCED_FEATURES.md#control-flow)
  - [Recursion](docs/vintage_legacy/ADVANCED_FEATURES.md#recursion)
- [Ecosystem](docs/vintage_legacy/ECOSYSTEM.md)
  - [Computer Reading Branes](docs/vintage_legacy/ECOSYSTEM.md#computer-reading-branes)
  - [The Unicellular Brane Computer (UBC)](docs/vintage_legacy/ECOSYSTEM.md#the-unicellular-brane-computer-ubc)
  - [The Multicellular Brane Computer](docs/vintage_legacy/ECOSYSTEM.md#the-multicellular-brane-computer)
  - [Typing](docs/vintage_legacy/ECOSYSTEM.md#typing)
  - [Relational Coordinates](docs/vintage_legacy/RELATIONAL_COORDINATES.md)
- [Development Notes](docs/vintage_legacy/DEVELOPMENT_NOTES.md)
- [TODO Items](docs/vintage_legacy/000-TODO_FEATURES.md)
- [Appendix](docs/vintage_legacy/APPENDIX.md)
  - [Styles](docs/vintage_legacy/STYLES.md)
  - [Keyboard Aid](docs/vintage_legacy/APPENDIX.md#keyboard-aid)
  - [Documentation Contributors](docs/vintage_legacy/APPENDIX.md#documentation-contributors)

---

## Branes: The Foundation

The Foolish language is in its most primitive form a containment and organization of values. We
contain values in something called a *brane*. The brane brings to mind concepts such as cell or
nucleus mem*brane*. The Foolish brane resembles traditional mathematical and programmatic concepts
such as sets, lists, maps or associative arrays, structs, enums or records. Foolish uses curly
braces to enclose values `{}`:

```foolish
{}                    !! Empty brane
{{}}                  !! Brane containing an empty brane
{{};{{}};{{{}}};}     !! Complex nested structure with multiple branes
{🌌={};}              !! Supports customizable alphabet
{愚=↑;}
{👶=👍;}
```

This ability to create containment will ultimately help us organize ideas. Branes can be nested
arbitrarily deep, allowing for sophisticated hierarchical data structures that mirror how we
naturally think about complex systems. Just as biological cells contain organelles, which contain
molecules, which contain atoms, Foolish branes can contain other branes in a natural, intuitive
manner.

## Sizes

In the physical world, containment membranes and units of organization tend to have observably
limited size. Cells can only be so big before they split or die. Atomic and subatomic objects have
to be so close, or otherwise the forces that keep them together stop working. Therefore, the Foolish
brane is also limited in size. The Foolish brane certainly should have finite size, and depending on
the computer, it may have a specified limit on the number of entries.

Inside the brane, it is a one-dimensional object. Its entries line up one after another. The true
dimension of entries are computational dependencies. So depending on the code inside, the actual
dependency axis could have smaller dimensions best visualized as a dependency DAG. The dependency
DAG and its subdimensions branch out and progress forward in their own time dimensions. Sometimes
more than one timeline merges together by being involved in an expression that refers to all of
them. Overall, the brane's fracturing timelines can be linearized, by stringing them into the
sequence of code as they originally appear inside the Foolish code, into a single time dimension.

## Comments

Comments in Foolish are expressions that contain unparsed Foolish. They are generally escaped using
multiple exclamation marks. Comments are part of the program that have no expressive effect on the
evaluation of the program.

### Line Comments

Line comments are like those from standard languages. The marking that begins the line comment is a
double exclamation mark `!!`.

```foolish
{
	!! This is a comment inside the brane
	!! This is another comment inside the brane.
	!! We can even exclaim inside a comment !!!
	!! Or simulate a banner !!
	!! - [ ] TODO: Check that this is possible ----^^^
}
```

### Block Comments

Block comments are enclosed by a pair of consecutive triple exclamation marks:

```foolish
{
	!!! Move along nothing to see here.

	     ##
	    ###
	     ##
	                #
	    ###################
	    #####################
	                #    ## #
	                    #####

	        ####
	      #########
	     ##       ##
	    #           #
	    #          ##
	     ##       ##
	      #########
	        ####
	        ####
	      #########
	     ##       ##
	    #           #
	    #          ##
	     ##       ##
	      #########
	        ####
	!!!
}
```

## Expressions and Values

Aside from comments, branes may contain expressions. Expressions are symbols that follow Foolish
rules and should be evaluable to a fixed value. Here are a few integer expressions inside a brane:

```foolish
{
	1;    !! This is the number 1
	2;    !! This is the number 2
	3.14; !! Floating point numbers work too
	"hello"; !! Strings are also expressions
}
```

A brane written in Foolish is itself an expression.

## Names and Scope

One very powerful concept we have for abstracting thoughts and thinking of complex matter with
complex properties and interactions is the substitution of the statement or object of consideration
with a name. Names such as `x`, `y`, `foolish`, `programming language`. This is an important
concept in Foolish—we are able to **identify** value expressions with names using the identification
operator `=`:

```foolish
{
	a = 1;                                    !! Identify 1 as 'a'
	point = {x=10; y=20;};                   !! Nested brane with ordinates
	x_coord = point.x;                        !! Accessing an ordinate: x_coord = 10
	calculation = a + point.x;                !! Using names in expressions
}
```

When these assignments are evaluated in a brane, each identified expression becomes **ordinated** to
that brane—the brane gains **ordinates** (named axes/dimensions). Names (also called *ordinates* or
*coordinates*) serve as navigational reference points within branes. Basic access uses `.` for
dereferencing: `brane.name` retrieves the value. Names are scoped to "before the current
expression"—references look backwards in the current brane, then search upward through parent branes
if needed.

For comprehensive documentation on names, the search system (including contextless
`.` `?` `~` `#` `^` `$`, value search `~=` `?=`, contexted `&`-searches `&?` `&~` `&#` `&^` `&$`
`&~=` `&?=`, and cursor movements), and how detachment branes `[...]` control scope boundaries, see
[Names, Searches, and Bounds](docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md) and
[FOOP-23](docs/foop/FOOP-23.md) for the authoritative operator specification.

Also checkout the syntactic sugar for accessing computing results: 'A =$ B' means 'A = B$', and
sequencer verses it. The '=$' call the reader/coder's attention to the fact that we're extracting
computation result and not recording an entire Foolish subtree.

## The Unknown

The ***NK*** (*Not Knowable*, pronounced "no-no") is of paramount importance to us, therefore we
dedicate a symbol to express the *NK* state in Foolish `???`. Here we declare we do not know the
answer:

```foolish
{
	answer=???;
}
```

In fact every unnamed expression is an assignment to an *NK* name:

```foolish
{1;2;3;}
```

is shorthand to

```foolish
{
	???=1;
	???=2;
	???=3;
}
```

### NK from a search

A **search** settling NK is the narrow, exceptional outcome — not the default. NK from a
search means "provably not there," and is reserved for specific cases:

- an **anchored** contextless search (`a?name`) that finds nothing settles **NK**
- an anchored search whose **anchor is itself still waiting** (`a` is not yet found, or not yet a
  brane) has not missed — its scan never ran — and settles **WOCONSTANIC**, not NK
- an **unanchored** search (`?name`) that finds nothing settles **ECONSTANIC** instead — it
  may still gain a value later via recoordination
- an unanchored `#-N` that runs off the front of its brane has missed in the same way and settles
  **ECONSTANIC**, not NK; it counts again when its brane is joined behind another (FOOP-37 ruling R7)
- a value search (`=`) whose pattern is itself `???`/NK, or whose anchor is NK, settles NK

Most searches are constanic, not NK — treat an unexplained `NK` on a search as something to
investigate, not the expected shape of a miss. See
[FOOP-23](docs/foop/FOOP-23.md#specification) for the authoritative, in-force specification
of search outcomes (the "NK vs ECONSTANIC miss outcomes" rule and the full operator family).

### NK from arithmetic

An operator whose result cannot be an integer settles NK, and the brane keeps stepping; nothing wraps and
nothing aborts. Foolish integers are `i64`. Division and remainder by zero settle NK with the reason
"division by zero"; a result outside `i64` (addition, subtraction, multiplication, negation, or
`i64::MIN / -1`) settles NK with the reason "integer overflow". An integer literal above
`9223372036854775807` settles NK with the reason "integer literal out of range" (so `i64::MIN` cannot be
written as a literal). `foolish-cli run` on

```foolish
{
	big = 1099511627776;
	product = big * big;
	max = 9223372036854775807;
	sum = max + 1;
	fine = max - 1 + 1;
	huge = 9223372036854775808;
	after = 7;
}
```

prints `product`, `sum` and `huge` as NK (`!! NK: integer overflow`, `!! NK: integer overflow`,
`!! NK: integer literal out of range`), and `fine = 9223372036854775807` and `after = 7` as values. There
is no arbitrary-precision integer; whether Foolish should have one is an open question
(`docs/todo/arithmetic/README.md`), so until it is answered `2^40 * 2^40` and any factorial past 20 are NK.

## Renaming

Foolish permits reusing names with static single assignment semantics. Each reference captures the
value at the time of use:

```foolish
{a=1; b=a; a=2; c=a;}  !! b=1, c=2 (each 'a' reference uses the current value)
```

For details on scope resolution and name reuse, see [Names, Searches, and Bounds](docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md).

### Named creations cannot be renamed

A `⬤`/`{*}` [creation](docs/why/creation_postulate.md) that is the entire right-hand side of a
**null-characterized** statement (`'name = ⬤`) is a **named creation**; the null-characterized
name is that creation's **original name** — a name that uniquely and durably identifies the one
creation it names, e.g. `'True`/`'False` in `system.foo`.

Giving an already-named creation a *second*, *different* null-characterized name is forbidden:

```foolish
{
	'a = ⬤;
	'a = 'a;   !! permitted -- re-states 'a's OWN existing name, not a rename
	'b = 'a;   !! FORBIDDEN -- 'a already has an original name; 'b='a would rename it
}
```

`'b = 'a` settles NF ("Named creations cannot be renamed") — the same not-foolish mechanism as
the null-characterized name constant rule. This applies transitively: reaching the same creation
through an intermediate plain (non-null-characterized) reference still counts as a rename attempt,
because a creation's identity — and its original name — survives being passed around. A creation
reached only through a plain name, or one that is merely an operand of a larger expression, has no
original name and may be given a null-characterized name for the first time freely.


## Calls and Marks

Foolish has no function definitions and no `if`. It has branes, concatenation, searches, and **marks** that
say *not here*. Together those give functions, conditionals and recursion.
[FOOP-37](docs/foop/FOOP-37.md) is the specification, and its test cases are in
`foolish-ubca2/einmo_suite/input/foop/37/`. Every program below was run with `foolish-cli run file.foo` and
gives the result its comments state. (The printer shows an underscore in a name as `ˍ`, so these examples
avoid underscores.) Everything below is implemented; what is still **DRAFT** is labelled as such, and the
last three subsections collect what is settled, what is draft, and where the edges are today.

### A call is a concatenation

Writing two branes side by side joins them into one. A *function* is a brane that expects something in
front of it, and a *call* puts the arguments there:

```foolish
{
	inc = {r = <<#-1>> + 1};
	add = {r = <<#-2>> + <<#-1>>};
	four = ({3} inc)$;               !! 4
	seven = ({3, 4} add)$;           !! 7
}
```

`<<#-1>>` is a **positional parameter**: "the statement one before me". `{3} inc` is the brane
`{3; r = 3 + 1}`, `{3, 4} add` is `{3; 4; r = 3 + 4}`, and `$` takes the last statement. A parameter can
also be **named**, and then the argument supplies the name:

```foolish
{
	add = {r = <<p>> + <<q>>};
	seven = ({p = 3, q = 4} add)$;   !! 7
}
```

Statements resolve **inside the joined brane**. In `{a = 1, {a = -1} {b = 2, c = a}}`, `c` is `-1`: it
finds the `a` it was joined behind, not the one outside.

### The two marks

A mark says that an expression is not to be evaluated where it is written, but where the brane that holds
it is *used*: joined by a call, or read by a search. Both marks act only on **unanchored** searches: a bare
name, `?pattern`, and `#-N`. An anchored search (`tbl.x`, `tbl$`, `tbl~key=(c)`) steps normally, and if its
anchor is a quoted name it simply waits for it.

- **`<<…>>` (SFF) is a quote.** Like `'stuff'` in a shell, what is inside is carried as written. Everything
  beneath it still steps, but an unanchored search beneath it is not looked up: it settles ECONSTANIC and
  waits, so `<<p>>` in a function does not go looking for a `p` where the function is defined.
- **`<…>` (SF) is shipping in suspension.** Picture one component built on top of Everest and another at the
  bottom of the ocean, two completely different environments, both shipped to the moon: each arrives exactly
  as it was constructed, and nothing happens until they are assembled there. Beneath an SF everything steps
  and every search looks things up, but the constanic copy a search takes of what it found is verbatim, with
  every state kept and every mark in it carried whole; the moon is the joined brane of a concatenation.
  `alias = <inc>` hands the function on intact.
- **`<<<…>>>` (UFM) undoes both — DRAFT, see below.**

A plain reference to a function also passes it along: after `alias = inc`, `({3} alias)$` is `4` as well.
That is not what ruling R2 expected, and the human has not yet said whether it should stay (Q2); writing
`<inc>` says what is meant and is the safe spelling.

### When a mark comes off

A quote is removed when the statement it is written in is **used**, and is then evaluated *there*:

```foolish
{
	a = 1; b = 2;
	c = <<a + b>>;      !! not evaluated here
	a = 10;
	r = c;              !! evaluated here: 12
}
```

A quote written **inside a nested brane** waits for *that* brane to be used. Passing the outer brane along
does not disturb it (the human accepted this rule on 2026-12-18, FOOP-37 Q4):

```foolish
{
	boom = 9;
	tbl = {key = 'True; value = 0; key = 'False; value = <<boom>>};
	t2 = tbl;           !! the last row of t2 is still <<boom>>
	boom = 1;
	v = t2.value;       !! the row is read here: 1
}
```

A positional parameter that runs off the front of its brane has **missed**: it waits (ECONSTANIC), as an
unfound name does, and counts again when its brane is joined behind another. It is not NK (ruling R7).
So `inc = {1} add`, with `add = {r = <<#-2>> + <<#-1>>}`, leaves `#-2` waiting, and `({5} inc)$` is `6`.
The one argument is taken by whichever parameter's index reaches it; names say which is meant:
`inc = {p = 1} add`.

### Taking every mark off at the place of use: UFM (DRAFT)

> **DRAFT.** Implemented, but its names and semantics may still change (FOOP-37 Part V).

SFF belongs to the brane it is written in, so copying that brane does not remove it. **UFM `<<<…>>>`** is
written where a thing is *used*. It takes a constanic copy of what its content resolved to, with every SF,
SFF and UFM mark removed at every depth and every state reset, and steps that copy where the UFM stands.
Side by side, for a plain name and for a UFM (an SFF written directly in the statement read is removed by
both; one inside a nested brane only by the UFM):

```foolish
{
	boom = 9;
	inner = {v = <<boom>>};
	plain = inner;
	unstayed = <<<inner>>>;
	boom = 1;
	a = plain.v;        !! 1: the mark stayed, so `v` ran where it was read
	b = unstayed.v;     !! 9: no mark left, so `v` ran where the UFM stands
}
```

Where the UFM is written matters when a function returns a brane of marked members:

```foolish
{
	n = 100;
	f = {out = {a = <<n>>; b = @a * 2}};
	plain = ({n = 3} f)$;
	whole = (<<<{n = 3} f>>>)$;
	pa = plain.a;       !! 100: the call kept the mark, and `n = 3` is out of reach by the time it runs
	wa = whole.a;       !! 3: the marks came off in the joined brane, where `n = 3` is in reach
	wb = whole.b;       !! 6
}
```

Around the function alone (`({n = 3} <<<f>>>)$`) the marks come off *before* the join, and the result is
`100`, `200`: not the spelling to use. The one-line contrasts, each a case in
`foolish-ubca2/einmo_suite/input/foop/37/`:

| Case | Contrast | Result |
|---|---|---|
| `s01_unstay_copies_a_brane_without_its_marks` | a plain copy of a brane keeps a nested quote; UFM removes it | `1` against `9` |
| `s02_unstay_around_a_call` | UFM around the whole call, against around the function alone | `3` against `100` |
| `s03_unstay_on_a_directly_marked_statement` | a quote written directly in the statement read: plain name and UFM agree | `1` and `1` |
| `s04_unstay_with_the_other_marks` | beneath an SF a copy keeps state; a UFM inside it resets the copy | `kept` and `rerun` both read `5`; `kept` has not concluded, `rerun` has |

A UFM does not survive a copy: once it has a value, a copy carries the value. Nested marks whose openers
would touch need a space (`<<< <<q>> >>>`), and four or more `<` in a row is rejected.

### Search to value and search to reference

Every search before FOOP-37 is a **search to value (STV)**: on finding a statement it takes a constanic
copy of the statement's body, and whatever in that copy is still waiting *runs again where the reader is*.
That is usually right, and it is the cause of two classic surprises, both silent:

```foolish
{
	f = {p = <<q>>; q = 99; r = p};
	y = ({q = 1} f)$;                                       !! 99, not 1
	add = {p1 = <<#-2>>, p2 = <<#-2>>; <p1> + <p2>};
	z = ({3, 4} add)$;                                      !! 6, not 7
}
```

After the call `p` is `1`, but `r = p` copies `p`'s waiting `<<q>>` and runs it beside `r`, where the
nearest `q` is `99`. In the second, both reads were counted again from the sum's line, and the two
parameters collapsed into one. A **search to reference (STR)** takes no copy: it holds the found statement
itself, and nothing runs again at the reader. It is written with `@`, in three places:

- **`@x` at the read**: `r = @p` reads `p` itself. `@` is a prefix that binds tight: `@p1 + @p2` marks both
  reads, `@(p1 + p2)` marks a group.
- **`a =@ e` for a whole right-hand side**: `sum =@ p1 + p2` is `sum = @(p1 + p2)`. There is **no space**
  between `=` and `@`, as with `=$` and `=^`; with a space, `sum = @p1 + p2`, only `p1` is marked.
- **`@name = e` at the definition**: every search that finds `name` reads it by reference, whatever the
  reader wrote.

```foolish
{
	f = {p = <<q>>; q = 99; r = @p};
	g = {@p = <<q>>; q = 99; r = p};
	add = {p1 = <<#-2>>, p2 = <<#-2>>; sum =@ p1 + p2};
	y1 = ({q = 1} f)$;     !! 1
	y2 = ({q = 1} g)$;     !! 1
	z = ({3, 4} add)$;     !! 7
}
```

A read by reference of a statement that has not concluded *waits*; it never yields a wrong value and never
NK for want of a label. `@` may stand in front of a mark (`@<<q>>` and `<<@q>>` are the same program), and
searches beneath an `@` that are anchored (`tbl.x`) still read by value (open question Q13).

With references, positional parameters need no mark at all. The plain, unmarked form works, and so does
partial application:

```foolish
{
	add = {p1 = #-2; p2 = #-2; r = p1 + p2};
	seven = ({3, 4} add)$;    !! 7
	one = {1} add;
	three = ({2} one)$;       !! 3
}
```

Here `#-2` runs off the front of `add`, so it misses and waits (ECONSTANIC), and counts again once `add` is
joined behind the arguments. A sibling that reads a still-unresolved positional parameter reads it by
reference, so `p1 + p2` sees each parameter at its own line. A reader in a **nested** brane is the
exception, and takes a copy: with `r = {s = p1 + p2}` the `s` still waits after the call. Write
`@p1 = #-2; @p2 = #-2` there (case `r10_positional_parameter_nested_reader`).

### Choosing: a table and a selection

A conditional is a **lookup table** (also called a pattern matching table) and a search that selects one
row. A table is a brane of `key`/`value` rows, **`key` first**; `rows~key=(c)` finds the statement
`key = c`, and `&#1` steps to the statement after it, the `value`. The test `{n, 0, 'eq}$` yields `'True`
or `'False` (`'lt` is less-than), so the keys are the answers to the question being asked.

The short way keeps the table outside the function and reads it by reference. A call then copies no row,
and the value search copies out only the selected row, so only that row ever runs:

```foolish
{
	rows = {key = 'True; value = 0; key = 'False; value = 7};
	pick = {r = @rows~key=({n, 0, 'eq}$)&#1};
	zero = ({n = 0} pick)$;     !! 0
	seven = ({n = 3} pick)$;    !! 7
}
```

The same selection with the table kept inside the function takes a quote, because a call would otherwise
evaluate the selection where the function is defined:

```foolish
{
	pick = {
		tbl = {key = 'True; value = 0; key = 'False; value = 7};
		r = <<tbl~key=({n, 0, 'eq}$)&#1>>
	};
	zero = ({n = 0} pick)$;     !! 0
	seven = ({n = 3} pick)$;    !! 7
}
```

Two pitfalls, both silent: rows written `value` first and then `key` select the wrong statement (the table
`{value = 10; key = 1; value = 20; key = 2}` answers `20` for key `1`), and with a duplicate key `~` takes
the first row (`{key = 1; value = 10; key = 1; value = 11}` answers `10`).

**Works today as ordinary Foolish, not yet in `system.foo`.** Two one-line snippets, in the shape of the
comparison idiom `{a, b, 'eq}$`. `'cond` takes a table whose keys are conditions and selects the first row
whose key is `'True`; `'mod` is the remainder, there being no `%` operator (it is from
`future_exercise_inputs/project_euler/e1_cond2.foo`; `'cond` is from
[the lookup-ergonomics study](docs/todo/lookup-ergonomics/proposal.md), option B):

```foolish
{
	'cond = <<#-1~key=('True)&#1>>;
	'mod = <<#-2 - #-2 / #-1 * #-1>>;
	sign = {
		r = <<{{
			key = {n, 0, 'lt}$; value = 0 - 1;
			key = {n, 0, 'eq}$; value = 0;
			key = 'True;        value = 1          !! the default
		}, 'cond}$>>
	};
	neg = ({n = 0 - 5} sign)$;       !! -1
	zero = ({n = 0} sign)$;          !! 0
	pos = ({n = 9} sign)$;           !! 1
	rem = {17, 5, 'mod}$;            !! 2
}
```

If `system.foo` later defines these names, a program that defines its own would halt, as it does for `'eq`.

### Recursion

Put the recursive call in a row. With the table outside the function and read by reference, nothing needs
a mark: the selection copies out one row, so at the base case the recursion is never started. Counting
down, the sum of 1..n, and Fibonacci:

```foolish
{
	downrows = {
		key = 'True; value = 0;
		key = 'False; value = ({n = n - 1} down)$
	};
	down = {r = @downrows~key=({n, 0, 'eq}$)&#1};
	zero = ({n = 5} down)$;      !! 0

	sumrows = {
		key = 'True; value = 0;
		key = 'False; value = n + ({n = n - 1} sum)$
	};
	sum = {r = @sumrows~key=({n, 0, 'eq}$)&#1};
	ten = ({n = 4} sum)$;        !! 10

	fibrows = {
		key = 'True; value = n;
		key = 'False; value = ({n = n - 1} fib)$ + ({n = n - 2} fib)$
	};
	fib = {r = @fibrows~key=({n, 2, 'lt}$)&#1};
	five = ({n = 5} fib)$;       !! 5
	eight = ({n = 6} fib)$;      !! 8
}
```

(This is case `r16_recursion_without_marks`.) The older way keeps the table inside the function and quotes
each row and the selection; a quoted row is evaluated only when it is the row selected:

```foolish
{
	fib = {
		tbl = {
			key = 'True; value = <<n>>;
			key = 'False; value = <<({n = n - 1} fib)$ + ({n = n - 2} fib)$>>
		};
		r = <<tbl~key=({n, 2, 'lt}$)&#1>>
	};
	five = ({n = 5} fib)$;      !! 5
}
```

Foolish does not detect cycles: a recursion with no row that stops it runs until the step limit.

### Updating the state of a loop

A loop carries its state in names (`a`, `b`, `k`) and each round calls the function with new values. The
natural way to write the call is a trap, because the argument statements resolve **inside the joined brane,
in order**, so `{a = b; b = a + b} go` reads the *already updated* `a` in its second line. With this
Fibonacci loop the natural call gives a wrong value and no alarm:

```foolish
{
	rows = {
		key = 'True; value = a;
		key = 'False; value = ({a = b; b = a + b; k = k - 1} go)$     !! natural form
	};
	go = {r = @rows~key=({k, 0, 'eq}$)&#1};
	f12 = ({k = 12; a = 0; b = 1} go)$;        !! prints 2048; the right answer is 144
}
```

(Run with `foolish-cli run`.) It is a **silent wrong value**, not an error. Marks do not fix it:
`{a = @b; b = @a + @b}` also prints 2048, as do the `<b>`, `<<b>>` and `<<<b>>>` forms, because a mark
changes *when* a name is looked up, not *where* the search starts. Two idioms work today.

**Idiom 1: order the updates, with one temporary per cycle.** Rewrite each name only after everything that
reads its old value; only a cycle (`a` and `b` read each other) needs a temporary. Same program, new call:

```foolish
f12 = ({k = 12; a = 0; b = 1} go)$;     !! rows' call is ({t = a + b; a = b; b = t; k = k - 1} go)$
                                        !! f12 = 144 (run)
```

For gcd the call is `({t = x - x / y * y; x = y; y = t} gcd)$`, and the three checks of
`foolish-ubca2/einmo_suite/input/euler/c01_gcd.foo` print 6, 1 and 21 (run). The wrong order is silent
too: `{b = a + b; a = b; k = k - 1}` prints 2048 (run), so check the order by eye.

**Idiom 2: snapshot the old state in the function.** Keep a copy of the state in `go` and read it in the
call. The argument lines come before `old` in the joined brane, so they find the previous round's `old`:

```foolish
go = {old = {a = a; b = b; k = k}; r = @rows~key=({k, 0, 'eq}$)&#1};
!! and in rows: ({a = old.b; b = old.a + old.b; k = old.k - 1} go)$       f12 = 144 (run)
```

For gcd, `gcd = {old = {x = x; y = y}; r = ...}` with the call
`({x = old.y; y = old.x - old.x / old.y * old.y} gcd)$` prints 6, 1, 21 (run).

**Always correct, never short:** one temporary per name, `{na = b; nb = a + b; nk = k - 1; a = na; b = nb;
k = nk}`, prints 144 (run). **Positional arguments** also work (`({b, a + b, k - 1} go)$` with
`go = {@a = #-3; @b = #-3; @k = #-3; ...}` and `({0, 1, 12} go)$`, 144 (run)), but need one
`@name = #-N` parameter per name, in order.

A per-statement "old value" form was proposed and is **not built**; see
[the proposal](docs/todo/powers/simultaneous-update.md). The idioms above are the current answer.

### What is settled and what is draft

- **Settled, ruled by the human:** a call as a concatenation; SFF and SF as described above, including that
  a quote inside a nested brane waits for that brane (Q4); an unanchored `#-N` that misses is ECONSTANIC
  (R7); the syntax of `@` (prefix, `=@`, `@name =`); and the outcome for references, that a read stays
  constanic and is never a wrong value or NK for want of a label.
- **Implemented and checked by the agent, awaiting the human:** every case under `foop/37/` is in
  `checked/`, and `einmo_gate_checked` passes; `verified/`, the human's own signature, is still to come, so
  `einmo_gate_verified` is red for these cases. The copy rule for references and the same-brane rule for
  positional parameters were the agent's choice (Q27, Q29).
- **DRAFT:** UFM `<<<…>>>`, in every detail. Not in the language at all yet: `'cond` and `'mod` as system
  names, and any sugar for writing a lookup table.

### Limits today

- **Loops stop after about 15 iterations.** The stepper has a step limit of 10 000 (not printed: the alarm
  says only `step budget exhausted`) and a depth limit of 100: a recursion nests each call inside the last, and the stepper declines to
  descend past 100 levels. Measured on the programs above: counting down from 16 finishes and from 17
  reports `ALARM: step budget exhausted`; Fibonacci with the table by reference reaches `fib(8) = 21` and
  stops at `fib(9)`; with quoted rows inside the function it stops at `fib(7)`. Project Euler 1 computes
  `233168` only with both guards raised (FOOP-37 §11: 286 seconds); within the defaults it reaches the
  bound 10. Raising the guards is not a fix; see
  [the async FVM study](docs/todo/async-fvm/README.md) for the work this needs.
- **Source nested more than 128 levels deep is refused.** Braces, parentheses, `<…>` marks, `@` and `if`
  count one level each, and the syntax tree of one construct may be at most 384 nodes tall, so a chain of
  more than about 380 links (`1 + 1 + …`, `a.b.c…`) is refused too. The program is then not run:
  `foolish run` prints `Error: Compilation failed: syntax error at line L, column C: nesting too deep (limit
  128 levels of braces, parentheses and marks)` and exits with status 1. (Before this, such a program aborted
  the process.) The largest program in this repository nests 11 levels. Below the limits the depth limit of
  100 above still answers `ALARM` for a deep recursion or nest.
- **Positional partial application binds the last parameter first.** With `sub = {p1 = #-2; p2 = #-2;
  r = p1 - p2}`, `({10, 3} sub)$` is `7`, but applying one argument at a time, `part = {10} sub` and then
  `({3} part)$`, gives `-7`: the `10` went to `p2`. Named parameters (`inc = {p = 1} add` above) say which
  is meant.
- **No modulo operator** and no `if`; use `'mod` and tables as above.

### Open questions you may hit

These are the human's to decide, and are listed in full under *Open Questions* in
[FOOP-37](docs/foop/FOOP-37.md). The ones a user is likely to meet:

- **Q2** — a plain `alias = inc` passes a function along as well as `<inc>` does. Keep it?
- **Q13** — an anchored search under `@` reads by value. Intended?
- **Q27, Q29** — the copy rule for references, and the rule that a same-brane reader of a positional
  parameter reads by reference, are the agent's design, not yet confirmed.
- **Q30** — how an unconcluded result that found a brane is printed: as written, or as found so far.
- **Q31** — whether the lookup table gets an easier trigger (`'lookup`, `'cond`) and sugar for its rows.
- **Q32, Q33** — whether `(<<<{…} f>>>)$` is the right spelling for a call that runs its nested marked
  statements with the argument; a call through a UFM that never concludes runs to the step limit.
- **Q34** — an SF around a concluded brane still renders with its mark (`rerun = <{v = 5}>`).
- **Q35, Q37** — whether a function name in call position binds where the call is written or where it is
  used, and a reference out of a concatenation's constituent that keeps waiting.

---

## Documentation

See [Documentation Layout](#documentation-layout) above for an overview of ubc0, ubc0_1, and ubc1.

### Documentation Organization

- **`docs/why/`** - "Philosophy of Foolish" - origins, inspirations, and design philosophy
- **`docs/howto/`** - "How to Express it in Foolish" - literate programming tutorials as .foo files
- **`docs/ubc1/how/`** - Engineering documentation for ubc1 (message-passing infrastructure)
- **`docs/ubc1/todo/`** - Active project tracking for ubc1 development
- **`docs/ubc0_1/how/`** - Engineering documentation for ubc0_1 (ubc0 semantics with ubc1 microstates)
- **`docs/ubc0_1/todo/`** - Project tracking for ubc0_1 development
- **`docs/vintage_legacy/`** - Legacy ubc0 documentation (historical reference)

### Legacy References (ubc0)

The following documents in `docs/vintage_legacy/` document the original ubc0 implementation:

- **[Names, Searches, and Bounds](docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md)** - Comprehensive guide to naming
  systems, the search operators (`.`, `?`, `??`, `?*`, cursor movements), and how detachment
  branes `[...]` control scope boundaries for globalized searches
  *(Note: value search notation `?=`, `?=*`, `doc:4` in this vintage doc is superseded by
  FOOP-23's `~=`/`?=` family and contexted `&`-searches.)*
- **[Advanced Features](docs/vintage_legacy/ADVANCED_FEATURES.md)** - Brane operations (concatenation, proximity
  is combination), control flow, and recursion
- **[Ecosystem](docs/vintage_legacy/ECOSYSTEM.md)** - Implementation details including the original UBC, typing systems, and relational coordinates
- **[Symbol Table](docs/ubc1/how/SYMBOL_TABLE.md)** - Reference table of Foolish symbols and Unicode mappings

---

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Limits today: source nested past 128 levels or 384 tree levels is refused by the parser instead of aborting. See `git log` for earlier entries.
