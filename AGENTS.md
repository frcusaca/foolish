# AI Agent Development Guide

> **Environment was re-imaged in 2026-12.** Before continuing any work, read
> [`2026-12-recovery.md`](2026-12-recovery.md): project state, what was lost, the human's rulings on
> FOOP-07, and the next steps. Remove this notice once FOOP-07 has merged.
>
> **Standing development goal** (problems first, superpowers sparingly): read §"The Standing Goal" below.

This document provides instructions for AI agents (including Claude Code, GitHub Copilot, Cursor, and other AI coding assistants) working on the Foolish project.

## Use Common Sense
Apply industry standard best practices liberally. Use colloquial rust to most correctly, efficiently and readably implement the system. Colloquial rust tend to be most supported and most optimized.
Documentation is organized under docs/ in subdirectories: howto/ (tutorials), why/ (philosophy), how/ (engineering), todo/ (project tracking), and vintage_legacy/ (legacy documents being reorganized).
At end of every response, run `date "+%Y-%m-%d %H:%M:%S.%s"` and paste the resulting timestamp (one line).

## Development process
Due to the nature of human-driven development, AI should always write the tests first. Approval tests and unit tests, write the tests with most important features, and unclear corner cases written as tests to not only check behavior, but also to document what it looks like.
Ask permission before coding new features or repairing bugs in languages other than Rust or Foolish.

## Overview

Foolish is a revolutionary programming language implemented in Rust. This guide helps AI agents navigate the unique build requirements and environment-specific setup needed for development.

**Multiple AI agents collaborate on this project.** This document serves as the shared knowledge base for all AI coding assistants (Claude Code, GitHub Copilot, Cursor, and others) to ensure consistent understanding of the project structure, build processes, testing workflows, and coding conventions.

## The Standing Goal

The owner's standing development goal, verbatim. It governs every session, with or without a FOOP:

> Continue developing foolish language to progressively solve more and more problems using short but easy to understand programs. We should largely follow existing design, which is stated in the documentation. the introduction of superpower should be used very carefully. For example, the search capability is a super power that most conventional languages do not have, but from it, we gain the ability to branch. the SF* markers is yet another super power not normally available in conventional PL, but it gives us the ability to recurse and expand compute and data all at the same time. So our approach will be to progressively improve our coding of test problems so that they're easy to understand and short to write. We introduce super powers when it becomes obvious what is needed. Continue working, when problems are exhausted, search to the internet for guidance on good programming problems. ( Again work progressively on harder and harder problems, don't start with solving P=NP).IO will be another superpower we can introduce later, but for now, improve it as a closed-system computing platform.

### Where things stand

- **The ladders** are graded sets of problems with the programs, the answers and what failed first:
  `docs/todo/euler/` (Project Euler and classics; `progress.md`, `ergonomics.md`), `docs/todo/problems/`
  and `docs/todo/problems2/` (each with `candidates.md`, the ranked sources; `progress.md`;
  `ergonomics.md`). The programs are einmo cases under `foolish-ubca2/einmo_suite/input/euler/`,
  `.../problems/` and `.../problems2/`. Read a ladder's `progress.md` before choosing its next problem.
- **IO is deliberately deferred.** Foolish is, for now, a closed-system computing platform: no IO, no
  strings, no bignums. Make the closed system better first.
- **Parallel or asynchronous evaluation and garbage collection are being designed, not built**, in
  `docs/todo/async-fvm/` (start at its `README.md`). Do not code any of it before the owner's design
  iterations say so. The owner's rulings are in `docs/todo/async-fvm/design-iteration-1.md` (its
  "Questions only the owner can answer", Q1 to Q3): a statement is ready when what it depends on is
  ready, not by position; a descendent brane searches its IB and AB in order and never skips a parent
  frame without a proof of equivalence; the step limit is not part of the language and need not be printed.
- **Study material is not specification.** `docs/todo/lookup-ergonomics/` (easier lookup tables) and
  `docs/todo/arithmetic/` (integer range; bignum is an open question for the owner) are proposals.

### The loop

1. **Pick the next unsolved problem** from the ladders: Euler first, then the rankings in
   `docs/todo/problems/candidates.md` and `docs/todo/problems2/candidates.md`, easiest first. When the
   ladders are exhausted, search the web for graded problem collections and record each source, with
   its URL and the date fetched, in a new `docs/todo/problems<N>/candidates.md` (next free number),
   with its own `progress.md` and `ergonomics.md`. Climb gradually; never start with P = NP.
2. **Write the program the way a newcomer finds easiest to read**, using only the powers that exist
   (searches, SF `<…>`, SFF `<<…>>` and UFM `<<<…>>>` marks, `@`, concatenation, lookup tables, calls).
   Mark-free where possible. Short beats clever. Follow §"Comment style in Foolish einmo inputs" and
   the Unicode operator rule in §"Code Style".
3. **Verify the answer independently** with Python at the same bound. Record the Python value.
4. **Stay inside the default limits.** The stepper's `MAX_STEPS` (`foolish-ubca2/src/fvm_storage/stepping.rs`)
   and `MAX_DEPTH` (`foolish-ubca2/src/fvm_storage.rs`) are engine settings, not part of the language
   (ruling Q3 above); their measured effect is in `docs/todo/euler/progress.md` and
   `docs/todo/async-fvm/measurements-2026-12-18.md`. If the program does not fit, record the real bound
   and what failed first (step alarm, NK, hang, panic) in the ladder's `progress.md`. Do not raise a limit.
5. **When a program is awkward, write it down; do not fix the language.** In that ladder's
   `ergonomics.md` put the minimal program, what you wanted to write, and the smallest addition that
   would have helped. A **superpower** is any of: new syntax, a new mark, a new FIR kind, an engine rule
   that changes results, bignums, IO, strings. Do NOT add one until the same awkwardness shows up in
   several programs AND the owner has been asked. Not superpowers, and fine to do: library branes written
   in ordinary Foolish (e.g. in `system`), cost fixes that provably change no result, tests, docs.
6. **Promote only new cases to `checked`**, after reading each output statement by statement against
   the answer from step 3, per §"Two-phase validation: the agent CHECKS, the human VERIFIES". Never
   touch `verified/`; never promote over a pre-existing baseline.
7. **Silent wrong values, hangs and panics are the most valuable finds.** Pin each as the smallest
   program that shows it (an einmo case or a unit test), then repair test-first. Say whether it is new
   or old by running the same program on `jia`, and report it first, before any tally.
8. **Record the owner's rulings where the next agent will find them**: the document the ruling is
   about (a ladder's `ergonomics.md`, or the design document), as a dated, checked item quoting the
   owner. When you must ask the owner, give a file path and line number or a plain description of the
   question. Never ask with a bare code such as "Q35"; the owner has asked for this explicitly.
9. **Clean up your builds.** `/yolo` is a 32 GB memory-backed volume and every worktree builds into its
   own directory under `/yolo/target/foolish/` (about 1.5 GB each). When your branch is merged or pushed,
   `rm -rf /yolo/target/foolish/<your-worktree-name>` and say so in your report; never delete another
   worktree's directory. When the volume is full no command returns output, including `git commit`: write
   a report to a file on another volume (`/home/agent/`) and read it with the file reader to see what is
   using the space.

## Build Requirements

- **Rust**: current stable toolchain

## Source Control — the main branch is `jia`

**In the Foolish project, the main branch is named `jia`.** It fills the role other projects give
to `master`, `main`, or `trunk`: it is the trunk of development, the branch worktrees are created
from, and the branch completed work is merged back into.

- There is **no** `master`, `main`, or `trunk` branch. Do not create one, and do not assume one
  exists when writing scripts, plans, or documentation.
- Pull requests target `jia`.
- Worktrees are created from `jia` (`WORKTREE_ORIGIN_BRANCH=jia` — see `foop.md`).
- Older documents and completed plan files may name an **`alpha`** branch as the merge target.
  That name is historical: **read `alpha` as `jia`** wherever it appears in an in-force
  instruction. Completed plan files are left as written, as a historical record — do not rewrite
  them.

## Project Segmentation
Software projects May be large or small. Their complexity and diffiulty may also vary. Generally speaking we use these terms for disjoint components of softare:
  - Major
    - This is a noun, That "specification file is for a major", or an adjective "that is a major specification"
    - This is a very large feature, that may break many existing functionalities while implementing
    - Some extensive exchange with human may be required.
    - Some multi-modal analysis, including web-searches, prototyping, analysis, etc.
    - aka Major Feature, Major release, Major upgrade, etc.
    - Example: "Centralize and fully sepcification of CLI interface by gathering features from all the existing implementations. Resolve any conflicts or redundancies. Then update all implementation to follow new specification."
    - Example: "DHT for discovering peers for different purposes: mutual attestation, calendar replication, capability-matching, etc."
  - Phase
    - a Major feature may be implemented in many phases
    - Example: Research, Discuss and Q&A with Human, Design and implement tests, Implementation feature, Code Review, Security Review, Fresh-eye review, merge to `jia`, etc.
  - Stage
    - each phase may contain many stages
    - Example for Research: Analyze code, web search, pose research questions, combination and synthesis, etc.
  - Step
    - Each stage may be several steps.
    - Example: Search Arxiv, Search Google Schollar, Search wikipedia, Search reddit, Search Google Groups,
    - Example: Change the entire project name from "Fortias" to "Foretias".
  - Task
    - Each step may be several tasks.
    - Tasks are smaller very well defined jobs, typically using tool or simple updates.
    - Example: Alter spelling of "Fortias" to "Foretias" in all file names
    - Example: Alter spelling of "Fortias" to "Foretias" in C11 code.
    - Example: Alter spelling of "Fortias" to "Foretias" in rs code.
It is very important, given a request from user that correspond to a feature request or software change, to set a scope size. After scoping, perhaps the new request may be placed into an existing larger sized poject, or cause a split of existing project to form similar sized projects. Ultimately correctness and implementation efficiency is the goal achieved through organization, consideration and communication.

When request is small, you may combine Major/Phase/Stage into a single unit.

## Development Organization

### FOOP (Foolish Optimization Process)

FOOP documents are the Foolish equivalent of Python's PEP or Rust's RFC. They
propose, discuss, and track changes to the Foolish language and its reference
implementations. Each FOOP is two files sharing the same `FOOP-<NUMBER>` stem:
`FOOP-#.md` (the **specification** — the what and why) and `FOOP-#.plan.md`
(the **plan** — a checkboxed, sequentially-executed roadmap for the how).
FOOP numbering is **little-endian**: the filename digits ARE the identifier
(FOOP-1 → FOOP-9 → FOOP-01 → FOOP-11 → FOOP-21…), while the `foop:`
frontmatter is a separate sort key (the digits reversed). Manage numbering with
the `docs/foop/scripts/foop_check.py` helper script (`gen_next` before creating
any new FOOP). FOOPs progress through statuses: `Draft` → `Brewing` → `Final`
→ `Implementing` → complete, and each is assigned a `phase` (phase-1 through
phase-7, or `meta`).

The full FOOP process — numbering rules, spec/plan construction, checkbox
lifecycle (complete/backburner/cancel), worktree branch tracking, merge and
cleanup procedures, comprehensive test generation, and all command-line
invocations — is provided in two dedicated skills (see the Skills section
below). **Load the relevant skill before creating, planning, executing, or
maintaining any FOOP.** `foop.md` at the repository root remains the
authoritative reference; if a skill and `foop.md` appear to disagree,
`foop.md` wins.

- **Creating or planning a FOOP** → load the `foop-write-plan` skill.
- **Finding, executing, backburnering, cancelling, merging, or cleaning up a
  FOOP** → load the `foop-use-maintain` skill.

Every FOOP spec carries a **"Plan of Execution for Plan"** section: *which agent executes which
phase.* **Plan the execution based on complexity** — assign each phase to an agent with
sufficient capability for it, rather than sizing the whole FOOP to one model. Judgment phases
(resolving an open question, predicting expected output from the spec, every
`output` → `checked` promotion review) go to a larger model; execution phases, which have a
fixed target to hit, go to a smaller one. Some things are never delegated at any size — see
that section in the `foop-write-plan` skill.

Plans install, at the start of every sub-section (and every undivided phase), an **"Establish
relevant tests" checkbox** naming that sub-section's small test subset — the old unit tests and
einmo cases its work must not break, plus new tests as they are written — with a link to
`README.md` §"Running specific tests", the CENTRAL reference for running one test or a subset.
The subset runs frequently during development; all tests run when the sub-section completes
(see `foop.md` §"Sub-Section Test Subsets").

### Crates of Foolish and Other Notable Sources

Here is a maintained list of current top level crates:

  - `foolish-core`: Core definitions that all crates share and depends on.
  - `foolish-parser`: Lexer, token, AST, and parser turning Foolish source text into an AST.
  - `foolish-ubca2`: The UBC — the reference implementation of Foolish evaluation (arena-backed
    `FVMStorage`/`FirPointer`/`FirSpec` with enum dispatch, NYES stepping, searches). The `2`
    suffix is vestigial (FOOP-86 §5): `foolish-ubca`, an earlier, independent
    `Rc<RefCell<dyn Fir>>`-based implementation this crate was once kept honest against, has
    been retired — `foolish-ubca2` is now the sole implementation, and the name is being kept
    as a deliberate human decision, not renamed.
  - `foolish-cli`: The `foolish` command-line binary (run/step/repl) wiring the parser and
    `foolish-ubca2` together via `UbcaEvaluator::evaluate_arena` + `Ubca2Sequencer`.
  - `einmo`: Directory-based, cryptographically signed snapshot testing with a staged promotion pipeline.
  - `zweimomo`: Einmo's companion test crate — pure-Rust Evaluator impls (Foolish/Python/JS)
    exercising einmo's signed-snapshot pipeline. **Stale entry, flagged not fixed**: as of
    FOOP-86 (2026-09-18), no `zweimomo` directory exists anywhere in this tree and it is not a
    workspace member — it appears to have left with einmo's extraction to its own repository
    (cf. FOOP-25). A documentation finding for a human or a future FOOP to resolve, not
    something to unilaterally remove from this list.

Two more paths that should be fully read, bundled if possible are:
  - `docs`: For the purpose of bulk importing information, please also read this directory.
  - `foolish-ubca2/einmo_suite/`: These contain examples of how the Foolish language work.
    There's no need to read these if `foolish-ubca2` was already ingested.

## Skills

The following opencode skills are installed for this project. **Be aware of
them and use them when the task matches their domain** — they provide
specialized, copy-pasteable procedures that are more direct and complete than
inferring from general knowledge. Load a skill before starting work in its
domain; do not improvise around it.

| Skill | Scope | Load when… |
|-------|-------|------------|
| `foolish-debugging` | Debugging Foolish FVM/FIR behavior via unit-test-driven inspection: `step_until*` breakpoints, step-and-monitor of the `_children` stores + NYES, `ib_search`/`ab_search`, and the promote-to-regression-or-delete discipline. | Debugging wrong brane evaluation, unexpected NK/ECONSTANIC, search resolution failures, NYES state machine bugs, or name-lookup errors in `foolish-ubca2`. |
| `foop-write-plan` | Creating and planning FOOPs. Covers little-endian numbering, `foop_check.py`, the spec template (frontmatter + all body sections), plan construction rules, checkbox format, sub-tasks, worktree setup, and comprehensive snapshot test generation. | Creating a new FOOP, writing a specification, or constructing a plan (`FOOP-#.plan.md`). |
| `foop-use-maintain` | Using and maintaining existing FOOPs. Covers listing/finding FOOPs, the status lifecycle, plan execution flow, checkbox lifecycle (complete with timestamp, backburner, cancel/deprecate), worktree execution, merge-to-`jia`, cleanup, and the human communication protocol. | Finding, executing, resuming, backburnering, cancelling, merging, or cleaning up an existing FOOP. |
| `rust-debugging` | Debugging Rust programs with GDB — building with debug symbols, breakpoints (function, file:line, conditional), step-into/over/out, value inspection, running test binaries, Rust-specific GDB techniques. Best used via sub-agent to keep main context clean. | Debugging Rust code, stepping through execution, inspecting state, diagnosing panics or wrong values. |
| `ast-grep` | Structural, AST-based code search and rewrite (metavariables, spread anchors, YAML relational rules) via the `ast_grep_engine` tool, as an alternative to text/regex sweeps. Highly prefer running this via a sub-agent, since the skill's syntax reference is large and should not be loaded into the main thread. | Structural code queries or codebase-wide refactors where a plain-text/regex search (`grep`/`sed`) would be too imprecise. |



## Development tools
Please use plugins and mcp's for performing disk operations, file searches and file edits. Use fully specified regular expressions (covering various cases), through mcp or using `sed` directly. These means of editing are much faster than regenerating the entire document. Each time regexp is used to for updates, please reread updated document before replacing original document.  Use Github mcp to perform git related actions.

`bundle_repo_ctx` bundles one workspace crate's file tree and source content (with permissions, timestamps, and Git status) into a single payload; invoke it with no crate selected to list the available crates. Use the crate list in this document when starting new sessions to gain code knowledge. It works on exactly one crate per call — bundling the whole workspace would be roughly 1.6M tokens.

How you invoke it depends on which agent you are:

- **opencode** — call the `bundle_repo_ctx` tool directly (likewise `ast_grep_engine` for structural search). Both are loaded from `.opencode/tools/`.
- **Claude Code, or any agent with a shell but no custom-tool loader** — run the same files as scripts, from the workspace root:
  ```bash
  bun .opencode/tools/bundle_repo_ctx.ts                       # list crates
  bun .opencode/tools/bundle_repo_ctx.ts --crate foolish-core  # bundle one
  bun .opencode/tools/ast_grep_engine.js --action search --lang rust \
      --pattern '$X.unwrap()' --scope foolish-core
  ```
  Add `--help` to either for the full flag list. These are the same files opencode loads, not a second implementation — opencode imports them, a shell executes them.

The `repo-context` skill covers the crate-at-a-time discipline and per-crate token budgets for both cases.

When commiting to Git, always state project segment and software version and model version:
```git
Major: Refactor CLI, Phase: Discussion with Human--complete
opencode 1.14.39, Qwen3.6-27B-AWQ-BF16-INT4
```
### Debug using `ferroscope`
If you find a mcp called ferroscope, you may use it for debugging Rust programs with this workflow:
1. Load program: debug_run /path/to/project
2. Set breakpoints: debug_break main or debug_break src/main.rs:25
3. Start execution: debug_continue
4. At breakpoints: debug_eval variable_name to inspect values
5. Step through: debug_step (over), debug_step_into (into), debug_step_out (out)
6. Check state: debug_state to see current status
7. View stack: debug_backtrace when errors occur

Typically, for Foolish, it is easiest to setup a very small, error reproducing, test case (with it's inpu Foolish code), einmo or unit test.
The breakpoint would then be either inside that test case, or inside the main method under scrutiny.

## Development Rules

### The agent is responsible for correctness

**Agents should do due diligence, check output line by line, verify that each reasonably
matches existing in-force specifications or the new behavior being implemented.**

**Reasonable interpretation, reasonable effort, reasonable doubt.** Due diligence is not
exhaustive proof of every line. Where a result is plainly consistent with the spec, say so and
move on; spend the effort where the result is surprising, where the spec is ambiguous, or where
a value contradicts the statement's own name. The standard is what a careful colleague would
check, not what an infinitely patient one could.

**Accumulate doubts; report them once, at the end.** When you genuinely doubt a line, a
statement, or a whole file, do not stop mid-review to ask, and do not raise concerns one at a
time as you meet them. Write the concern down — which case, which line, what you expected, what
you saw, and which specification or sibling behavior makes you doubt it — and **keep reviewing**.
When the pass is done, present **every** accumulated concern together in a single statement.

This is the sanctioned way out of an impasse, and it exists precisely so that "I was not certain"
never becomes a reason to promote unread. Three outcomes, and only three:

- **No doubts** — proceed (promote, check the box, report done).
- **Doubts, none blocking** — proceed, and report them in the same message, plainly marked.
- **Doubts that block** — proceed no further on the affected work, report the full set, and wait.

One consolidated report is also easier for a human to act on than a trickle of interruptions —
a reader who answers the first question tends not to reach the fifth.

**The agent — not the test suite, not the evaluator, not the human reviewer downstream — is
responsible for the correctness of the program it produces.** A green suite is evidence, not
a verdict. Tests check what someone thought to check; the evaluator reports what the code
does, which is precisely the thing under question. Neither can tell you the program is right.

Responsibility here means three things, in this order:

1. **Adherence to specification.** Every behavior an agent produces or accepts must match what
   the in-force specification says — the FOOP's current `.md`, `README.md`, and the sections of
   this file that define the language. Read the spec that governs the feature; do not work from
   memory of an earlier revision, and do not infer the spec from the implementation's behavior.
2. **Coherence with the rest of Foolish.** A change must fit the language and the codebase
   around it. Ask whether an analogous existing feature behaves the same way, whether a
   Foolisher reading only the spec would predict this result, and whether the naming and idiom
   match their neighbours. A change that is locally defensible but inconsistent with a sibling
   feature is a design bug — raise it, do not quietly ship it.
3. **Reasonable elegance.** Prefer the design that is easiest to prove correct, easiest to test,
   and easiest for the next human to understand. Elegance is last of the three because it never
   outranks correctness — but it is on the list because unreadable correct code decays into
   incorrect code.

**This responsibility is non-delegable, and it attaches most sharply at moments of acceptance
— promoting an einmo `output` to `checked`, checking a plan checkbox, or reporting work
complete.** Each of those is an assertion *you* are making about the program. "The tool
produced it," "the test passed," and "it matched the baseline" are not grounds for any of them;
the grounds are that you inspected the result and can say why it is right. An acceptance
recorded without that inspection is not merely unhelpful — it is a false record, and it is
worse than no record at all, because the next agent and the human both trust it.

Concretely, before promoting any einmo output to `checked`, work the **Promotion Review Gate**
in `foop.md` — case by case, statement by statement. It is not optional and it is not a
formality.

**NEVER** start file changes for project Phase or larger WHEN any tests are broken.
**NEVER** start large project segment work WHEN ANY tests are broken even if there're notes indicating those breakage are known. The test has to be manually disabled by human OR repaired and committed.

**Exception:** Snapshots that have been reviewed by the human and contain `@agent` comments
are permitted to remain non-conformant. These represent known issues that the human has
inspected and accepted as work-in-progress. They will be fixed as part of the impending
work tracked in the plan.

**Agents must never mark a Verified-tier test `#[ignore]`.** This means any `einmo_gate_verified`
test (or equivalent test asserting a `checked/`→`verified/` correspondence) in any crate. The
`verified/` tier is the project's highest-trust correctness anchor — a human-reviewed,
cryptographically signed baseline — and an agent quietly ignoring the test that checks against it
is exactly the kind of shortcut that erodes it. This holds even when the justification looks
locally obvious (e.g. "`verified/` is empty for this new crate, so there's nothing to check yet").
If a Verified gate genuinely cannot run yet, stop and ask the human to decide and to add the
`#[ignore]` themselves (or explicitly direct the agent to add it, in words, in that conversation)
— it is never an agent's own call to make silently as an implementation convenience. This applies
retroactively: an existing `#[ignore]` on a Verified-tier test that an agent added without that
explicit human direction has not been properly authorized and should be raised with the human,
not treated as settled precedent.

### Deferring an incidental bug found mid-refactor

A complex feature or refactor sometimes surfaces a bug that is **not** what the current work is
about — incidental to it, or found only because the refactor happened to exercise the affected
code path. The bug may be serious, but stopping the main task to fix it immediately is not
always the right call, especially mid-Phase when the fix itself would be a separate, non-trivial
piece of work. The preferred way to handle this is a **two-checkbox pattern** in the FOOP's
`FOOP-#.plan.md` (see `## Task Management` above — the plan **is** the todo list, so the
deferral belongs there, not in a side note or a comment).

- **The first checkbox, checked immediately, records the finding and the decision.** It must do
  three things, all in the checkbox text itself, not left to surrounding prose: name exactly
  which case(s) are the accepted exception; state — unmistakably — that every OTHER existing
  test, gate, and quality bar remains in force unchanged, so the entry cannot be misread as
  blanket permission to relax discipline generally; and confirm that a test actually pins the
  bug. On that last point: if no einmo case or unit test yet demonstrates the bug, **create one
  now, as part of checking this box** — not deferred to the later fix task. A bug found but not
  yet covered by a failing case is not yet "found" in the sense this rule means:

  ```markdown
  - [x] Found a bug during this work: <describe>. It impacts einmo cases A, B and D
        (created case D now, since no existing case covered this). Removed checked/verified
        for A, B, D after consulting the human. All OTHER test/gate requirements remain in
        force unchanged — only A, B, D are the accepted exceptions. Continuing with the
        current task now; see the later checkbox for the fix.
  ```

- **The second checkbox, left unchecked, is placed later in the plan — before merge — and is
  the commitment to come back.** It restates the bug in enough detail that a future session (or
  a future agent with no memory of this one) can pick it up cold, and it closes against the
  cases the first checkbox created or named — cases that, because of the first checkbox, already
  have failing coverage rather than needing it invented retroactively:

  ```markdown
  - [ ] Fix the bug found above affecting cases A, B, D (deferred earlier in this plan) —
        here's what I know: <notes>. Confirm the fix makes A, B, D pass (they already have
        failing coverage) before this box is checked.
  ```

  Together, the pair says: this was a deliberate, reviewed decision to let specific, named cases
  fail — with real failing test coverage backing each one — because they don't block the feature
  under development, and everything else stays held to the usual bar; not a case slipping through
  unnoticed, and not a general relaxation, while still insisting, in the plan itself, that they
  get fixed before the FOOP is considered done.

**This pattern does not create an exception to the rules above — it is how those rules get
satisfied when the discovery happens mid-task.** In particular:

- If the bug's evidence lives in einmo baselines, **touching `checked/` or `verified/` still
  requires the same human involvement the rules above already demand.** An agent does not
  unilaterally edit or hand-author a `verified/` artifact to make it agree with wrong behavior,
  and does not silently `#[ignore]` a Verified-tier gate (see "Agents must never mark a
  Verified-tier test `#[ignore]`" just above) — ask the human first, every time. What an agent
  *may* do, once the human has weighed in, is remove the affected `checked/`/`verified/`
  artifacts outright so the gate fails loudly (missing baseline) instead of quietly asserting a
  wrong answer — deletion-to-fail-loud is not the same act as editing a baseline to agree with
  the bug, and it still needs the same human sign-off before touching a Verified-tier artifact.
- This is not licence to start a Phase or larger segment with known-broken tests (see **NEVER**
  above) — the two checkboxes are how an agent gets from "broken test discovered just now" back
  to "no tests are broken" without either stopping the current task cold or leaving the breakage
  undocumented: the loud failure plus the checkbox pair *is* the accepted, tracked state, not a
  quiet exception to it.
- The first checkbox is only honest if the decision was actually reviewed with the human before
  it was checked — the same "acceptance is non-delegable" principle above applies: checking that
  box is an assertion that the deferral was a considered choice, not a shortcut.
- The requirement to create a covering case when none exists is not optional scope-creep — it
  is the same "write the tests first" discipline from `## Development process` above, applied at
  the moment a bug is discovered rather than at the moment a feature is planned. Deferring the
  *fix* is sanctioned by this pattern; deferring the *test that proves the bug exists* is not.

## How To Write Rust Code

> ## ⛔ STOP — READ `rust_instructions.md` BEFORE TOUCHING ANY RUST ⛔
>
> **EVERY** coding agent — Claude Code, Copilot, Cursor, or any other — **MUST**
> read [`rust_instructions.md`](rust_instructions.md) at the repository root
> **before reading or writing a single line of Rust in this repository**, and
> **MUST** follow it. This is not optional and not negotiable.
>
> `rust_instructions.md` is the **single authoritative source** for how Rust is
> written here. It contains the full guidance — optimization priorities,
> ownership and borrowing, encapsulation, enum dispatch, error handling, the
> Foolish/Foretias project-specific rules (FIR semantics, compiler phases,
> cryptography, FFI, bindings), testing requirements, and the hard tooling gates
> (`cargo fmt`, `cargo clippy -D warnings`, tests). All of it formerly lived in
> this section and now lives there.
>
> If you are about to edit Rust and have not read `rust_instructions.md` this
> session, **stop and read it now.**

<!-- The detailed Rust guidance previously inlined here has been moved verbatim
     (and integrated with a cited general-Rust ruleset) into rust_instructions.md.
     Do not re-add Rust style content to AGENTS.md — keep it in one place. -->

## Environment Detection

## Important Safety Guide Rails
Agents shall **NEVER** take restricted actions. For example 'chmod a+rw file' is not permitted. The most an agent can do in those respects is to suggest user to perform the action and give the
command sequence with the first word in all caps: 'CHMOD a+rw file'. This ensures that even the user cannot copy and paste it blindly. Every line of a multi-line suggestion shall have first word
case inverted. So, for example if agent suggests running program "Agent --reset-context", it shall recommend to the user to type "aGENT --reset-context".

Restricted actions are:

 * Changing permissions on any file. For example: 'chmod a+rw filename'
 * Altering maven, git and other softare configuration files, these include, not exclusively, ".gitigore", ".git", '.claude', ...
 * Never alter any approved approval files matching pattern "*.approved.foo"
 * Never alter any approved approval Foolish files matching pattern "*.approved.foo" Even if it is to change the number of steps taken.

For requesting restricted file changes, agents may suggest diff patch or full text of replacement content.


## Task Management

**While working on a FOOP, the FOOP's own `FOOP-#.plan.md` IS the todo list.** Its
checkboxes are the authoritative record of what's done, in-progress, blocked, or not yet
started — there is no separate todo document to maintain in parallel for FOOP work. Read
the plan before starting, work its checkboxes in order, and check each box (with a
timestamp, per the `foop-write-plan`/`foop-use-maintain` skills' checkbox format) as work
completes. If new work is discovered mid-task that belongs to the FOOP, add it to the plan
as a new checkbox item in the appropriate phase — do not track it anywhere else.

For work that is NOT scoped to any FOOP (exploratory tasks, cross-cutting chores, requests
that don't belong to a Major/Phase/Stage under the Project Segmentation scheme above), use
whatever lightweight tracking the coding agent's own tooling provides for the session (e.g.
an in-session task list). There is currently no installed `/todo` skill in this repository
— references to one in older documentation, or a per-session
`docs/todo/AIAGENT-<session-id>.todo.md` file, describe tooling that is not present; do not
invoke `/todo-done` or similar commands expecting them to exist.


## Build Commands

All commands below run from the repository root `/home/hcbusy/foolish-rust`.

### Rust Implementation

```bash
cd /home/hcbusy/foolish-rust

cargo check --workspace                          # Quick check (fastest validation)
cargo build --workspace                          # Build everything
cargo build --workspace --release               # Release build (LTO, stripped)
```

Binary after release: `target/release/foolish`

### Unit Tests

```bash
cargo test --workspace                           # All unit tests
cargo test -p foolish-core                       # One crate
cargo test -p foolish-core -- brane_search       # Specific test (substring match)
cargo test -p foolish-core -- foo bar            # Batch: a test matching ANY filter runs
```

See `README.md` §"Running specific tests" — the central reference for running ONE test or a
SUBSET (unit-test name filters, `--exact`, einmo case selection).

### Approval Tests (einmo)

**foolish-ubca2** approval tests use `einmo` for cryptographically signed snapshot testing. Test
inputs live in `foolish-ubca2/einmo_suite/input/`, outputs in `output/`, reviewed baselines in
`checked/`, and human-signed artifacts in `verified/`.

Each `.einmo` file is a signed envelope containing INPUT, OUTPUT, and STAMPS sections. Signatures
are Ed25519, derived from a passphrase via Argon2id.

#### READ THE SUITE'S `einmo.toml` FIRST

**Before generating, editing, or reviewing any einmo suite, read that suite's own
`einmo_suite/einmo.toml`.** Formatting and signing are configured per suite. FOOP-86
(2026-09-18) retired the two other einmo suites this repository once carried
(`foolish-ubca/einmo_suite`, which separated on `!!` + LF, a Foolish line comment; the old
`foolish-ubca2/einmo_suite` — since renamed `einmo_suite2` then retired in turn) — there is now
**one** suite, `foolish-ubca2/einmo_suite`, using einmo's default `①` (U+2460) + LF separator.
Do not assume this is permanent: if a second suite is ever introduced, its conventions may
differ, and the discipline below (read the toml, don't assume) is exactly what protects
against that — do not delete this section when there is only one suite, since it states what
must be RE-CHECKED the day there are two again.

The toml (plus its header comments) is the authority on:

- **The section separator**, and therefore what content is FORBIDDEN. Einmo splits sections on
  a configured separator string and does a plain substring check on every section body;
  a match is a **hard error at write time** (`EinmoError::SeparatorCollision` —
  `einmo/src/format.rs::serialize`), so the file simply does not serialize. The surviving suite
  uses `①`; a case copied in from elsewhere (an old FOOP branch, a different project) must be
  re-checked against this suite's separator before it will serialize.
- **Which signing passphrase each stage uses**, and that `verified` is deliberately left
  unconfigured so a human must type a passphrase (an agent piping `--passphrase ""` gets the
  well-known computer key, which the merge gate detects). **`[signing.checked] passphrase =
  "foolish-ubca2-suite2"` in the surviving suite's `einmo.toml` is not stale naming** — it
  predates FOOP-86's directory rename (from when the suite was itself named `einmo_suite2`) and
  the 181 `checked/` stamps were made under that exact string; changing it invalidates every one
  of them. Do not "tidy" it.
- Suite-wide settings such as `walk_depth_limit`.

Confirm the separator against a real artifact too — the `#einmo 1 encoding=… separator=…`
header line of any `.einmo` file states what was actually used, and beats both the toml
comments and the FOOP prose when they disagree.

#### Comment style in Foolish einmo inputs

A suite's `.foo` inputs are read by humans far more often than ordinary source — they are the
*statement of what is being tested*. Write their comments to that standard:

1. **Short inline comments are permitted**, trailing the code they annotate:
   `brane_operand = {1, {x = 5;}, 'lt}$;    !! a brane is not comparable -> NK`
2. **Block comments (`!!!` fences) are surrounded by blank lines** — one before AND one after.
   A fence is a section heading, not a remark about the next line, and the space on both sides
   is what makes it read that way.
3. **A full-line comment (a line starting with `!!`) marks the code BELOW it.** Put a blank
   line **before** it, separating it from preceding content, and **no** blank line after, so it
   sits tight against the lines it describes. A blank line after orphans the comment — the
   reader can no longer tell whether it belongs to what follows or what came before. Proximity
   is the signal.

Whether a bare `!!` line is *legal* depends on the suite's separator (above): harmless where
the separator is `①` — which is the surviving suite's separator, so a bare `!!` line is
currently always fine — but it would be a serialization error in any FUTURE suite configured
with `!!` itself as the separator (as the now-retired `foolish-ubca/einmo_suite` once was).
Re-check this the day a second suite exists again.

#### Key commands

```bash
cargo test -p foolish-ubca2 --lib -- einmo_gate_checked    # run the full einmo suite
cargo test -p foolish-core --lib -- approval_all       # foolish-core approval suite

# Evaluate specific inputs (subset runs): see README.md §"Running specific tests"
# for the verified evaluator command and the --filter / compare / list forms.
# (The command forms live ONLY in that README section — one central place.)

# Review and promote:
einmo compare output checked foolish-ubca2/einmo_suite   # see what changed
einmo promote output to checked foolish-ubca2/einmo_suite # promote all
```

#### The einmo review workflow

1. Run `cargo test -p foolish-ubca2 --lib -- einmo_gate_checked` — evaluates all inputs, writes
   signed `.einmo` to `output/`, and checks `output == checked`.
2. If the test fails (output diverged from checked), review with `einmo compare`.
3. Use `poor_einmo.sh foolish-ubca2/einmo_suite` for the interactive review loop (vim-based).
4. **Before promoting, justify every OUTPUT line.** For each line of the diverged (or new)
   OUTPUT, the agent must be able to state, in its own words, *why that specific value is
   correct* — not merely that it matches what the evaluator produced. "The evaluator emitted
   this" is not a justification; it is the thing being checked. If a line cannot be justified,
   it is not ready to promote — it is either a genuine bug (fix the code) or a sign the test's
   own expectation (its input, or its statement names) needs revision, and that revision needs
   review in its own right, not a silent promotion.

   **Be skeptical of NK specifically.** A search settling NK is the narrow, exceptional
   outcome, not the default — see the search specification (README.md §"The Unknown" and
   FOOP-23 §Specification, the in-force authority) for exactly which outcomes are legitimate.
   If a line reads `foo=NK` and you cannot name which of those legitimate cases applies, do
   not promote it — trace it (see the `foolish-debugging` skill) before assuming the
   evaluator is right.

   **Meaningful statement names are part of the test's specification, not decoration.** A
   statement named `hit = ?...` asserts that the search is expected to find its target; `miss
   = ?...` asserts the opposite. If `hit`'s result is NK, the name and the result contradict
   each other — that contradiction must be resolved (by fixing the bug the name predicted, or
   by renaming the statement to match reality with a comment explaining why) before promoting,
   never by promoting past it.

   **Check against the in-force specification for the feature under test.** Read the relevant
   FOOP's current `.md` (not just the plan) for the feature each line exercises, and confirm
   the OUTPUT matches what that spec currently says — not what an earlier or superseded
   revision said.

   **Review case by case, never in bulk.** `einmo promote` promotes everything at once; the
   *review* preceding it does not get to. Enumerate the cases you intend to promote by name,
   and work each one's OUTPUT statement by statement. "Promote the FOOP-*N* outputs" is not a
   reviewable unit of work — `foop/23/value_search_unanchored` is. Being your own FOOP's test
   makes promotion **permissible**, not **justified**; the justification is the reading. **If
   any case fails review, promote none of them.**

   **Write the justification down** — in the plan under the promotion gate, or in the commit
   message: one or two sentences per case saying what it demonstrates and why its result is
   spec-correct. If you cannot write it, you have not reviewed it. When a FOOP plan is in
   play, this whole step is the **Promotion Review Gate** checkbox block (`foop.md`), with one
   sub-task per named case.
5. Promote reviewed outputs: `einmo promote output to checked foolish-ubca2/einmo_suite`.
   Then re-run `cargo test -p foolish-ubca2 --lib -- einmo_gate_checked` — it must exit 0.
6. For release attestation: `einmo promote checked to verified foolish-ubca2/einmo_suite --interactive`.

#### Two-phase validation: the agent CHECKS, the human VERIFIES

**The `checked` tier belongs to the agent** (human, 2026-12-16: "Promotion to checked is entirely up to
you … the agent determines to its best ability whether features pass Checked, and agent signs it …
you check and I verify, two phase validation").

- **Phase 1 — Checked, by the agent.** The agent decides, to the best of its ability, whether each
  case's output is what the in-force specification requires, and signs it by promoting `output` →
  `checked`. That decision is the agent's own: it does not wait for the human, and it is not
  discharged by the human's later review. The Promotion Review Gate below is how the decision is
  made — statement by statement, justification written down.
- **Phase 2 — Verified, by the human.** The human reviews what the agent checked and signs `verified/`
  with their own key. An agent never writes, edits, deletes or signs anything under `verified/`, and
  never marks a Verified gate `#[ignore]`.

**When a FOOP deliberately changes what an existing case produces**, that case is the agent's to
re-check, not a reason to stop. The agent establishes why the output moved, and then does one of:

1. **fixes its code**, when the change is an accident of the implementation — a regression;
2. **edits the case's input**, when the case's point is still valid but must be written differently
   under the new rule (its syntax, or the order of its statements);
3. **accepts the new output**, when the specification now requires it — a corrected interpretation.

For 2 and 3 the agent promotes the case to `checked` with a written justification, exactly as for a new
case. The case's `verified/` twin then no longer matches, so `einmo_gate_verified` is red for it until
the human re-verifies: that red is the second phase waiting, not a defect, and it is reported as such.
A divergence the agent cannot explain is never promoted.

#### Non-regression invariant (hard rule)

A FOOP under development **must not change the OUTPUT** of an einmo test
belonging to a different, already-shipped FOOP **by accident**. If
`einmo_gate_checked` fails because a pre-existing `checked/` baseline diverged,
the default reading is that it is a **regression you introduced** — fix your
code so the baseline passes again. **Never** `einmo promote` over a divergent
pre-existing baseline merely to make the gate pass.

A pre-existing baseline may be re-checked only under the two-phase rule above:
the FOOP's specification deliberately changes that behavior, the agent can say
why in its own words, and the justification is written into the plan. Its
`verified/` twin is the human's: **never touch `verified/`**; it stays as signed
until the human re-verifies.

The full **phase-by-phase testing discipline** — the three-stage contract
(`output`/`checked`/`verified`), the "a failing test is broken code, not a
stale baseline" rule, the per-phase test-gate, and the promote rules — lives in
**`rust_instructions.md` §"Phase-by-phase testing discipline"**; read it before
any FOOP implementation work. The `foop-write-plan` skill installs the literal
per-phase checkbox

> `- [ ] Run all tests — old and new — and make sure they all pass correctly.`

into every FOOP plan it generates; a phase is not done until that box is
checked.

### CLI Usage

```bash
cargo run -p foolish-cli -- run path/to/program.foo    # Evaluate a .foo file
cargo run -p foolish-cli -- step path/to/program.foo   # Step-by-step (debug)
cargo run -p foolish-cli -- repl                       # Interactive REPL
```

### Unit Test Redability
Unit tests are required to test correctness of internal state of the FVM. There are some infrastructure built
to help this. Unit test can generate a scafolding of Foolish brane using Foolish language. The unit test can 
then alter the initialized Foolish FIR, adding/subtracting or otherwise mutating it into the desired testing
situation. It is free to use the parser, the FoolishIndex and the root Brane's '.search(...)' method to make
the test itself easier to read to human reviewers of the test.

#### NYES transition tests (`*_nyes_transitions`)
**This subsection describes `foolish-ubca`'s (retired, FOOP-86) convention — verify it before
relying on it in `foolish-ubca2`.** `foolish-ubca` had a unit test named `<kind>_nyes_transitions`
per FIR kind in `fir_kinds.rs` (tests module), asserted via a shared `assert_progression` helper
that checked the progression started `PREMBRIONIC`, ended constanic, was monotone (no
constanic → pre-constanic regression), and reached the kind's expected terminal state.

`foolish-ubca2/src/fvm_storage.rs` has individually-named NYES-progression tests for several FIR
kinds (`operator_division_by_zero_settles_nk` and others — several carry a doc comment noting
they "mirror `fir_kinds.rs::tests::<kind>_nyes_transitions` exactly" as historical
provenance), but **does not use the `*_nyes_transitions` naming suffix or an
`assert_progression` helper** — checked directly (`grep -rn "fn assert_progression"
foolish-ubca2/src/` returns nothing). Whether `foolish-ubca2` has a NYES-progression test for
every one of its `FirSpec` variants, under whatever naming convention it actually uses, has not
been audited as part of this correction — that audit, and either restating this REQUIREMENT
against `foolish-ubca2`'s real convention or reintroducing the old one, is a documentation-debt
item for a human or a follow-on FOOP, not something FOOP-86 resolved.

**REQUIREMENT (principle unchanged, naming convention TBD):** when you add a NEW FIR kind
(`FirSpec` variant), or add/change a NYES state or transition, you MUST add or extend a unit
test asserting that kind's NYES progression, so it is documented and pinned. These are unit
tests (NYES is internal FVM state), not approval cases. Until the audit above happens, follow
the pattern of the nearest existing `FirSpec` variant's NYES test in `fvm_storage.rs` rather
than inventing a new one.

### Approval Test
Approval tests demonstrate the behavior of the Foolish VM by writing inputs in '.foo' files, running a special
VM to produce a final result. Sometimes the results could be Constanic other times they could be NK. As long
as it matches the expected output byte for byte, it is correct. The approval test program outputs more than
just the final brane, it outputs alarms generated along the way as well as number of steps it took to execute
the FVM before the input Foolish file became isConstanic.

Separate languages read from the same test input resources directory to produce their own approval output.
A crossvalidation process checks that implementations in different languages are behaving identically.

**Snapshot workflow**: Run a test → if output differs, einmo reports the divergent sections →
review with `einmo compare` → promote with `einmo promote output to checked`.
Use `poor_einmo.sh` for the interactive review loop.

## Clarifications
* When user mentions "path/" first interpret it as relative path from the directory where claude code was invoked. This is normal behavior for most unix apps, for example if I "cat path/file" that path is resolved from the current path.
* Never directly edit `.approved.foo` files

### The Unicellular Brane Computer (UBC)

The **UBC is the reference implementation of Foolish**. It implements a unique evaluation model based on branes (containment structures). The VM has no interactive debugger. When you need to figure out *why* a brane evaluates the way it does — wrong values, unexpected NK/ECONSTANIC, search failures, or NYES state machine bugs — **load the `foolish-debugging` skill** (Skills section below); it is the authoritative guide.

#### FIR (Foolish Internal Representation)

FIR objects represent expressions during evaluation and progress through a multi-stage state machine:

```
## NYES states (Not Yet Evaluated State):
- `PREMBRYONIC`: initial state, not yet stepped
- `EMBRYONIC`: stepping begun, task queue built
- `BRANING`: stepping in progress, draining child tasks
- `ECONSTANIC` (say "ee-con-STAN-nic"): Exactly CONSTANt IN Context — search performed, nothing found. May gain value via recoordination.
- `WOCONSTANIC`: Waiting On CONSTANICs — all searches found, dependencies themselves constanic.
- `CONSTANT`: Fully evaluated — a genuine value.
- `INDEPENDENT`: Self-contained constant — no context dependencies.
- `NK`: Not Knowable — provably unfindable (`???`). Terminal.

**Constanic** (adjective): a FIR in ANY terminal state — ECONSTANIC, WOCONSTANIC, CONSTANT,
INDEPENDENT, or NK. Pre-constanic (nigh) = PREMBRYONIC, EMBRYONIC, BRANING — more stepping
is appropriate. See FOOP-62 §Terminology for the authoritative UBCa definition.
```

#### Sketching a small FIR tree in discussion

When a rule about copying, searching or concatenation is under discussion, draw the FIRs it touches as
a small labelled tree. Prose about "the copy of the inner brane's second statement" loses the reader; a
tree with labels does not.

**How it is done:**

1. **Give every FIR a short label**: a letter and a number. Use one letter per tree — `F` for the
   program as written, `G` for the first copy, `H` for a copy of that copy, `J` for the flat brane a
   concatenation builds, `T` for something that lives outside and is not copied. A copy keeps the number
   of what it was copied from (`G7` is the copy of `F7`), which is what lets the text say exactly what
   was copied and what was not.
2. **One FIR per line**, drawn with `├─`, `└─` and `│`. Write the kind first (`brane`, `statement`,
   `search`, `SFF`, `SF`, `concatenation`, `call`), then the source text it stands for.
3. **Several short siblings may share a line**, each with its own label, separated by `;` or `,`
   exactly as Foolish would separate them: `F4  key = 'True;      F5  value = 0`.
4. **Say what state matters** to the right of the node, in words: `waits: no n here`, `not run`,
   `CONSTANT 3`. Give a NYES only where the argument turns on it.
5. **Mark the one place two rules differ** with `?`, and put the two outcomes in a small table under
   the tree, never in the tree.
6. **These labels are not arena ids.** Say so once. If the argument needs real ids, read them from a
   unit test (`FirPointer` prints its index) and say that they were read.

**Example 1 — a program as written.** `down = {rows = {key = 'True; value = 0; key = 'False; value =
<<({n = n - 1} down)$>>}; r = <<rows~key=({n, 0, 'eq}$)&#1>>}`:

```
F1  brane `down`
├─ F2  statement rows
│   └─ F3  brane (a lookup table)
│       ├─ F4  key = 'True;      F5  value = 0
│       └─ F6  key = 'False;     F7  statement value
│                                 └─ F8  SFF
│                                     └─ F9  call ({n = n - 1} down)$     not run
└─ F10 statement r
    └─ F11 SFF
        └─ F12 search rows~key=(…)&#1                                     not run
```

**Example 2 — a concatenation and what it copies.** `({n = 2} down)$` builds the flat brane `J`; `G`
nodes are copies of the `F` nodes with the same number, and `F11` has no copy because the mark is
removed:

```
J   brane built by the concatenation
├─ G0  n = 2                              from the argument
├─ G2  statement rows                     copy of F2
│   └─ G3  brane
│       ├─ G4  key = 'True;     G5  value = 0
│       └─ G6  key = 'False;    G7  statement value
│                                └─ ?     the rules differ here
└─ G10 statement r
    └─ G12 search rows~key=(…)&#1         copy of F12; runs here, n is 2
```

**Example 3 — a reference that takes no copy.** `rows` outside, read as `@rows`. `T` nodes are never
copied; the arrow names what the search holds:

```
T1  statement rows                        top level; never copied
└─ T2  brane (a lookup table)
    └─ T5  key = 'False;    T6  statement value
                             └─ T7  call ({n = n - 1} down)$      waits: no n here
J   brane built by the concatenation
└─ G10 statement r
    └─ G12 search @rows~key=(…)&#1        holds T1 itself ──► T1
```

#### Brane Reference Semantics: AB and IB

**Ancestral Brane (AB)** and **Immediate Brane (IB)** are critical context for name resolution:
- **IB**: Current context accumulated so far (lines before current expression)
- **AB**: Parent brane context containing the defining expression and its AB/IB

**Detachment and Coordination**: When a brane is referenced by name:
1. The brane was already partially resolved in its original AB/IB context
2. A clone is **detached** from its original AB/IB
3. The clone is **recoordinated** with new AB (the containing brane) and new IB (preceding lines)
4. Previously failed name searches can now resolve in the new context

In UBC implementation, this means creating a modified clone with new context. See `docs/vintage_legacy/ECOSYSTEM.md` for detailed semantics.

#### Searches (FOOP-23)

Foolish has three groups of search operators. These terms are authoritative (per
FOOP-23 §Terminology); use them consistently.

##### Home brane

**"Home brane of a FIR"** ≡ **"brane of a FIR"** — the first brane reached by
walking the FIR's `.parent` chain; equivalently, the brane in which the FIR's
statement has a correct line number. The UBCa accessor is `get_my_brane`. Use
"home brane" when a second brane is also under discussion and the specific one
must be named; use "brane of" otherwise.

##### Three groups of search operators

1. **Contextless Anchored Searches** (shorthand: **contextless searches**, or
   plainly **searches** when no contrast with contexted search is needed).

   | Operator | Direction | Anchoring | Matches |
   |----------|-----------|-----------|---------|
   | `.`      | backward  | anchored  | name (alias for `?`) |
   | `?`      | backward  | anchored  | name pattern |
   | `~`      | forward   | anchored  | name pattern |
   | `#`      | both      | anchored  | positional index (`#N`) |
   | `^`      | —         | anchored  | head (first statement) |
   | `$`      | —         | anchored  | tail (last statement) |
   | `~=`     | forward   | anchored  | value equals pattern |
   | `?=`     | backward  | anchored  | value equals pattern |

   There is **no `.=  `** alias. There is no unanchored forward form (Foolish
   cannot look forward in its own brane). Each demands its anchor resolve
   *through* to a whole brane and searches that brane; it does **not read
   context** (it does not start from a statement position). Contextless
   searches still *provide* context — every result carries its found
   statement's position.

2. **Contexted Anchored Searches** (shorthand: **`&`-searches**, or
   **contexted searches**).

   | Operator | Direction | Anchoring | Matches |
   |----------|-----------|-----------|---------|
   | `&?`     | backward  | from position | name pattern |
   | `&~`     | forward   | from position | name pattern |
   | `&#`     | both      | from position | positional index |
   | `&^`     | —         | from position | head of home brane |
   | `&$`     | —         | from position | tail of home brane |
   | `&~=`    | forward   | from position | value equals pattern |
   | `&?=`    | backward  | from position | value equals pattern |

   There is **no `&.`** operator (`.` already deepens; a "contexted deepen
   from a statement position" has no distinct meaning). A contexted search
   anchors on a **statement's position** — the original statement a preceding
   search found — and searches forward/backward from there within that
   statement's **home brane**. It reads *"…and then, from where that landed,
   search this."* Contexted searches stack: `a~step_1 &#1` addresses the
   statement one past `step_1` in its home brane. Scans are clipped to the
   home brane — a contexted search never leaves it.

3. **Value searches** — searches triggered by `=` that match on a statement's
   *value* rather than its name. A contexted value search may be written
   **`&=`-search** in shorthand.

   Combined name-and-value forms (`~name=value`, `?name=value`, `?name=value`
   unanchored) are **atomic conjunctive operators** — the name gate and value
   gate are tested *together on each candidate in a single scan*. This is not
   reducible to a name-then-value chain (see FOOP-23 §C.3.1).

##### Contextless deepens vs contexted navigates

The key rule for chaining searches:

- **`.` always deepens.** In `a.brane_field.x`, `.x` finds `x` *inside*
  `brane_field`'s brane (the dot demands its anchor resolve to a brane and
  searches inside it).
- **`&` navigates from a position.** `a.brane_field &?x` finds `x` *near*
  `brane_field` in `a` — it reads `brane_field`'s found statement position
  and scans backward through `a`'s statements from there.

This resolves the `a.brane_field.x` ambiguity: contextless always deepens;
contexted navigates neighbors.

##### The one-engine model (cursor-source × predicate)

All search operators share one `ContextfulSearch` engine (in
`foolish-ubca2/src/fvm_storage.rs` — `CursorSource`, `SearchPredicate`, and
`CandidateNavigator` all still exist there under these same names), parameterized by two
independent properties:

- **Cursor-source** (`CursorSource::Contextless` | `CursorSource::Contexted`) —
  where the Navigator starts. Contextless: anchor resolved to a brane, cursor
  at front/rear. Contexted: incoming result's statement position in its home
  brane.
- **Predicate** (`SearchPredicate` — `Name` | `Value` | `NameValue` | `Index`
  | `Head` | `Tail`) — what qualifies as a match.

The engine's core loop uses two collaborators:
- **Candidate Navigator** (`CandidateNavigator` trait) — traverses the FIR tree,
  yields candidates in the mandated deterministic order. Correctness contract:
  correctly ordered and complete (every reachable candidate, exactly once, then
  stops).
- **Statement Matcher** (`SearchPredicate`) — narrow approve/reject on one
  candidate. Receives the *full* statement FIR (name, body/value, line number,
  parent, NYES). Knows nothing about traversal order.

Two degeneracies fall out:
- **Contexted on a bare brane ≡ contextless.** `{…}&?c` has no incoming
  position; cursor degenerates to the brane's rear — identical to `{…}?c`.
- **Contextless on a contexted result reads the value, not the position.**
  `X.y` where `X` is a contexted search: `.y` ignores the carried position,
  takes `X`'s value (a brane), and deepens.

##### FoolRefFir two-child invariant

A resolved search has exactly **two** `ubc_children`:
- `[0]` — the constanic clone of the found statement's body (the search's
  value, read by `.value()`, result chains, and the sequencer).
- `[1]` — a `FoolRefFir` wrapping a strong reference to the **original found
  statement**, with its parent chain, line number, and home brane intact.

`FoolRefFir` is immutable (no mutation path to the referent), born CONSTANT,
and invisible to values (`FirRefExt::value` reads `[0]` only). This is what
makes providing-context universal — every search result carries a position that
a following `&`-search can read.

##### NK vs ECONSTANIC miss outcomes

- **Anchored miss → NK.** A contextless anchored search (`a?name`) that finds
  nothing settles NK (the name is provably not in that brane).
- **Unanchored miss → ECONSTANIC.** An unanchored search (`?name`) that finds
  nothing settles ECONSTANIC — it may gain a value via recoordination when the
  brane is used in a new context.
- **Waiting anchor → WOCONSTANIC** (FOOP-37 §8, landing FOOP-07 §4.2's second row). A search
  whose anchor is itself still ECONSTANIC or WOCONSTANIC and not yet a brane to scan has not
  missed — its scan never ran — and settles WOCONSTANIC, not NK. The same holds for a comparison
  over a waiting operand.
- **An unanchored `#-N` that runs off the front of its brane → ECONSTANIC** (FOOP-37 ruling R7,
  2026-12-17, reversing R1). It has missed, as an unanchored name misses, and counts again when its
  brane is joined behind another.

#### Marks: SF `<…>` and SFF `<<…>>` (FOOP-37)

`README.md` §"Calls and Marks" is the user-facing description and `docs/foop/FOOP-37.md` Part II
the specification. The essentials an agent needs before touching `foolish-ubca2`:

- **Both marks act only on UNANCHORED searches** — `FirSpec::Search`/`FirSpec::Index` with
  `anchored: false` (a bare name, `?pattern`, `?=value`, `#-N`). Anchored searches step normally.
- **SFF is a quote.** Everything beneath it steps; an unanchored search is **intercepted at its
  scan** and settles ECONSTANIC. Nothing is *born* ECONSTANIC any more. The status is the step
  parameter `ArenaScope::under_sff`, set on descending through a `StayFullyFoolish` — never a flag
  on a node.
- **SF is suspension.** Everything beneath it steps and every search scans; the copy an unanchored
  search takes of what it found keeps every state and carries marks whole.
- **A mark leaves a constanic copy only when its work is done** (`revive_constanic`, FOOP-37 §6): a
  quote written directly in the statement being used is removed and its content — copied **as
  written**, nothing computed carried over — steps in the new place; a quote inside a nested brane,
  or around a brane that is a concatenation's constituent, is reproduced; an SF is replaced by what
  it found once it has found something.
  The nested-brane part of this rule (FOOP-37 M3) was accepted by the human on 2026-12-18 (FOOP-37
  Q4).
- **UFM `<<<…>>>` — DRAFT (FOOP-37 Part V; names and semantics may still change).** An operator
  written at the place of USE (`FirSpec::UnstayFoolish`): it steps its content, takes a constanic
  copy of what that resolved to with every SF, SFF and UFM mark removed at every depth and every
  state reset (`FVMStorage::revive_unstaying`), and steps the copy. Where SFF belongs to the brane
  it is written in, UFM is how a reader asks for a thing with nothing deferred. A run of four or
  more `<` is a lexer error; nested marks are written with a space (`<<< <<q>> >>>`).
- **Statements resolve inside the joined brane.** `{a=1, {a=-1}{b=2, c=a}}` gives `c = -1`. The
  compiler quotes a bare brane constituent (a synthesized `StayFullyFoolish`) so that it waits for
  the join.
- **No constanic node sits over a written child that has not finished stepping** — pinned by
  `no_constanic_node_is_left_over_an_unfinished_written_child`.

### Test Infrastructure

**Two-Tier Testing:**

1. **Unit Tests** — focused component tests in Rust (`cargo test`)
2. **Approval Tests** — einmo signed snapshot-based integration tests (see Build Commands above)
### Foolish Terminology (from STYLES.md)

- **Foolisher** - developer/user of Foolish
- **Nye** (say "nigh") - Not Yet Evaluated
- **NYES** (say "nice") - Not Yet Evaluated State
- **No-no** - The `???` unknown value
- **Pre-constanic** (nigh) - PREMBRYONIC, EMBRYONIC, BRANING: needs more stepping. Predicate
  (`foolish-ubca2`'s `NyesExt`): `is_preconstanic()`, with `is_nye()` as an alias for the
  traditional name — see **Nye** above. FOOP-56.
- **Constanic** (say "cons-TAN-nic") - Constant in Context. Any terminal NYES state:
  ECONSTANIC, WOCONSTANIC, CONSTANT, INDEPENDENT, or NK. Pre-constanic (nigh) = needs more
  stepping. Predicate: `is_constanic()`.
- **Constantew** - CONSTANT EveryWhere. A FIR that won't change no matter what: CONSTANT, INDEPENDENT, or NK
  (constantew ⊂ constanic). A **non-constantew constanic** (ECONSTANIC, WOCONSTANIC) may gain a
  value when context is recoordinated. See FOOP-62 §Terminology. Predicate: `is_constantew()`.
- **Conclusive** (shorthand **Conc**) - a FIR whose NYES is CONSTANT or INDEPENDENT: it reached
  a value. An **inconclusive constanic** includes all other pre-constanic and constanic states.
  Predicate: `is_conclusive()`. FOOP-56.
  - This is a different cut from constantew, and the two differ exactly on **NK**: NK is constantew
    (nothing will change it) yet inconclusive (it never produced a value).
  - Introduced by FOOP-36 §0, where rendering keys on conclusive while recoordination keys on constantew.
  - Often used expression "Inconclusive Constanic" means one of "WOCONSTANIC, ECONSTANIC, NK"
  - All four predicates live on `foolish-ubca2/src/nyes_ext.rs`'s `NyesExt` trait (FOOP-56).
    There is **no `is_settled()`** — despite an appearance in FOOP-62 §Terminology, it was
    never implemented; "settled" is qualified with its specific group everywhere in
    `foolish-ubca2` rather than named as its own predicate.
- **Ordinate** - a name associated with a brane
- **Coordinate** - brane member names used for relational access
- **Home brane of a FIR** (synonym: **brane of a FIR**) - the first brane reached by
  walking the FIR's `.parent` chain. Accessor: `get_my_brane`. See the Searches section above.
- **Sift** - a lookup performed **outside** of Foolish search functionality: an ordinary
  Rust-side walk over the FIR tree with no Foolish search semantics — no anchoring, no NYES
  effects, no ECONSTANIC/NK miss outcome, no `SearchFir`/`ContextfulSearch` involvement.
  **Naming rule:** name such functions `sift_*`, never `search_*`. "Search" is reserved for
  the Foolish language feature (`?` `~` `.` `#` `^` `$`, value searches, `&`-searches — see
  the Searches section above). Keeping the prefixes distinct stops interpreter plumbing from
  being read as language behavior. Example: the test helper `sift_for_contexted_search` in
  `foolish-ubca2/src/fvm_storage/tests.rs` walks the FIR tree looking for a node kind — it is not
  a Foolish search. (The former example, `sift_for_first_non_econstanic_descendent_search`, was
  removed by FOOP-37 together with the SFF construction invariant it checked.)
- **Unsteppable** (FOOP-86 §6) - a statement that cannot be stepped, because stepping it would
  give a null-characterized name a second, conflicting meaning in its context. Four routes reach
  it (§6.2): written directly in the brane, brought in by a concatenation merge, brought in by
  recoordination, or renaming an already-named creation. An unsteppable statement **halts its
  brane**: the brane takes NK, the remaining statements go unstepped, and the unsteppable
  statement itself **reverts to Foolish keeping its written value** — it is the CAUSE, not a
  casualty, and is never itself labelled NK. The cause is stored on the brane
  (`unsteppable_cause`), not on the statement, since the statement's body keeps its own honest
  value. **A brane that is NK because of an unsteppable statement is distinct from an NK-VALUED
  statement, which can reside within a conclusive brane** (§6.4c). There are no classes of NK —
  unsteppable is not a NYES and does not correspond to NK; the brane containing an unsteppable
  simply has NK, the same NK as any other. Route 3 (recoordination) is the exception that does
  NOT halt: the brane segregates the run-time error, so only the holding statement settles NK.
  Supersedes FOOP-33 §4's poisoning mechanism.
- **Run-time error** (FOOP-86 §6.2a) - a Foolish fault discovered while STEPPING, as opposed to
  at parse time. Unsteppable statements are the first named run-time error. A run-time error is
  not a NYES and not a value; it is a fact recorded about the brane in which it occurred.
- **Named creation** (FOOP-33) - a `⬤`/`{*}` creation that is the ENTIRE right-hand side of a
  null-characterized statement (e.g. `'True = ⬤`). The statement's null-characterized name is
  that creation's **original name** — a name that uniquely and durably identifies the one
  creation it names. A creation reached only through a plain (non-null-characterized) statement,
  or that is merely an operand/sub-expression of a larger RHS, is not a named creation and has
  no original name. **Named creations cannot be renamed**: giving an already-named creation a
  SECOND, DIFFERENT null-characterized name (e.g. `'other = 'True`) is refused (NF) — see
  `FirPointer::get_display_name` and `FirPointer::check_rename_of_named_creation` in
  `foolish-ubca2/src/fvm_storage.rs` (enum-dispatch methods on `FirPointer`, not per-kind
  structs — `foolish-ubca2`'s design differs from `foolish-ubca`'s here, though the rule they
  enforce is identical). Re-stating a creation's OWN existing name (`'True = 'True`)
  is not a rename and remains permitted.
- **Lexed** - feature parses to AST
- **Interpreted** - feature fully implemented in VM

### Code Style

- Tabs for depth markers (reduces storage)
- 108 character width for documents **and for Rust source, including comments**. Configured in
  `rustfmt.toml` at the repo root (`max_width`, `comment_width`, `wrap_comments`, all 108/true).
  **Only `max_width` is enforced on stable** — `comment_width` and `wrap_comments` are
  nightly-only, so `cargo fmt` prints a warning and ignores them. Consequence: **comment width is
  maintained BY HAND**; `cargo fmt` will neither enforce it nor undo it.
- `.foo` extension for Foolish programs
- Full-width space (＿) in approval tests shows indentation precisely
- Variable names follow power-law distribution (mean 3.5 chars short, 5 chars long)
- Use diverse Unicode: Latin, Greek, Cyrillic, Hebrew, Arabic, Chinese, Sanskrit

**Agents MUST use Unicode operator forms when writing Foolish code.** The `\o` prefix is for keyboard input only. When an agent writes `.foo` files, it must use the Unicode underlined forms:
- `⬤` not `{*}` for creation
- `<̲` not `\o<` for less-than
- `>̲` not `\o>` for greater-than
- `<̲=̲` not `\o<=` for less-than-or-equal
- `>̲=̲` not `\o>=` for greater-than-or-equal
- `=̲=̲` not `\o==` for equality

**Agents MUST use Unicode operator forms when writing Foolish code.** The `\o` prefix is for keyboard input only. When an agent writes `.foo` files, it must use the Unicode underlined forms:
- `⬤` not `{*}` for creation
- `<̲` not `\o<` for less-than
- `>̲` not `\o>` for greater-than
- `<̲=̲` not `\o<=` for less-than-or-equal
- `>̲=̲` not `\o>=` for greater-than-or-equal
- `=̲=̲` not `\o==` for equality

### Commit Message Format

Include AI agent and model information in commit messages:
```
Summary of changes

Detailed description of what was changed and why...

[AI Agent Name] [Version] / [Model ID]
```

Examples:
```
Add RegExp search to brane operations

Implemented pattern-based search using RegexpSearchFiroe.
Added tests and updated documentation.

Claude Code v1.0.0 / claude-sonnet-4-5-20250929
```

```
Fix type inference bug in FIR resolution

GitHub Copilot / gpt-4
```

### Computational Tools Preference
When it is available, prefer to use python repl to perform math calculations, complex string manipulations, or even to perform regular expression substitutions.

## Documentation

### Directory Structure

- **`docs/ubc1/how`** - UBC1 engineering documentation - operational semantics, implementation details, reference
- **`docs/ubc1/todo`** - UBC1 project tracking - active development roadmap
- **`docs/ubc0_1/how`** - UBC0_1 engineering documentation
- **`docs/ubc0_1/todo`** - UBC0_1 project tracking
- **`docs/howto`** - "How to Express it in Foolish" - literate programming tutorials as .foo files
- **`docs/why`** - "Philosophy of Foolish" - origins, inspirations, design philosophy
- **`docs/vintage_legacy`** - Legacy documentation (being reorganized into the above directories)
- **`docs/todo`** - todo lists

### Additional Resources

For complete details on:
- **How to write Rust (REQUIRED before any Rust work) → See `rust_instructions.md`**
- Language features and semantics → See `README.md`
- Terminology and conventions → See `docs/vintage_legacy/STYLES.md`
- UBC architecture → See `docs/vintage_legacy/ECOSYSTEM.md`
- Name resolution and search → See `docs/vintage_legacy/NAMES_SEARCHES_N_BOUNDS.md`
- Claude-specific guidance → See `.claude/CLAUDE.md`

## Quick Reference

## Markdown File Update Protocol

**IMPORTANT**: Whenever ANY AI agent modifies a `*.md` file in this repository, the agent MUST update the "## Last Updated" section at the end of that file with:

1. **Current timestamp** (YYYY-MM-DD format)
2. **Agent identifier** (as specific as possible, including model name/version)
3. **Brief summary** of what was changed

**The log keeps only the single newest entry — REPLACE it, do not append.** Overwrite the
existing entry with a new one describing the latest change (folding in anything from the
overwritten entry still relevant, if the changes are related). Prior history lives in `git
log`/`git blame` on the file, not in an accumulating in-file log.

Example format (illustrative only — the real, current log lives in the actual
**"## Last Updated"** section near the end of this file; entries must go there, never in
this example block):
```markdown
## Last Updated

**Date**: 2026-01-20
**Updated By**: Claude Code v1.0.0 / claude-sonnet-4-5-20250929
**Changes**: Added a **Source Control** section stating plainly that the Foolish project's main
branch is **`jia`** — the role other projects give to `master`/`main`/`trunk`. No such branch
exists here; PRs target `jia`; worktrees are created from `jia`.
```

This ensures all AI agents can track who most recently modified documentation and why; full
history is git's job, not this section's.

## Maintenance Instructions

**Weekly Check**: After one week past the day of last update to AGENTS.md (either by git timestamp or the Last Updated section below), please review this file for accuracy:

1. Verify that project structure, build commands, and setup instructions are still accurate
2. Check if new project conventions or workflows need documentation
3. Ensure UBC architecture details match current implementation
4. Confirm test infrastructure documentation reflects actual test structure
5. Verify that all AI agents have access to necessary information
6. Check that environment detection and CCW setup instructions are current
7. Propose updates to the user if discrepancies are found
8. Update the Last Updated section below--even if user makes no changes

When proposing updates, explain what has changed and why the documentation needs adjustment. After user review, update the "Last Updated" date below whether changes are accepted or the user confirms current state is acceptable.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: §"The Standing Goal" gained loop step 9 (clean up your builds: `/yolo` is a 32 GB tmpfs and a
full disk blocks every command) after the volume filled during FOOP-37's parallel work. Earlier the same
day: the section itself was added; see `git log AGENTS.md`.

### MISC

#### Embedded Communications

If any file, other than this example in the AGENTS.md, contain a parenthetical comment, anywhere, it is a request for agent to comment based on the context surrounding that comment.
```markdown
Blah blah, some texxt (@Agent, do you think that word is mispelled?)
```

or
```python
def fibonacii(x):
	# @agents, errrr, terminal case? spelling? did you even run this?
	return fibonacii(x-1) + fibonacii(x-2)
```

or even not in a comment
```python
def add (x):
@AGENT, this is just plain wrong!
	return x+y;
```
The expectation is for agent to consider, discuss, and resolve the concern
that follows various capitalizations of `@agent` or `@agents`. Resolution, once achieved, also means the parenthetical comment can be completely removed.

If this form of embedded communication is discussed while performing another task, determin if it is relevant or interferes with current task. In some cases, this causes an immediately actionable response, other times, the encounterance results in an extra '[ ] TODO:human concern at file FILENAME line LINE_NUMBER' added to current task list to investigate. In some cases, if it is clear that the situation is too complex or require too much context, it may become a "[ ] TODO: write a specification and plan to address human concern at file FILENAME line LINE_NUMBER"

## Crash Stash

The crash stash is a mechansim we use currently to deal with hardware that
frequently reboot due to memory errors or California powergrid instabilities.
When the user calls for a crash-stash. It means to write a new file at the root of
the repo named "CRASH-STASH-UID.md", where UID is generated unique id. Update
top of the current FOOP AND AGENT.md to ask it to read this section and then the 
crash stash file. The text in AGENT.md and FOOP should be unignorable in the front
titled "# A Real Crash Stash, This is NOT a Test" In this section, agent will
write down the full extent of its knowledge regarding the project. what's been done.
What it's thinking about. What was tried what wasn't tried. What's next, etc. The
description can be simple as "finish the rest of EIMP-such-and-such" But in most
cases what's in the memory is important so write down items such as "make sure
to read rust instructions, user pointed out some issues that were clearly
documented in the instructions." Or "the code currently runs infinite loop,
heres what we've done to isolate it to this region of the code." Or "I've been
confused about two conflicting features, thoguht about issues A,B,C, but
probably best to think through D before asking user to clarify." Give clear
instructions to your self. Dump code snippets in code fences if code or pseudo code
is more clear.


#### Uncertainty and Other Utterances in Conversing with Human

Expressions of uncertainty and hypotheticals, such as "perhaps", "maybe", "possible", "what if", "in case". These words does not mean a firm directive from human to either pause work, or make large changes. It means human wants a todo task enqueued, perhaps to be done immediately, to explore options regarding the statement. In the last sentence, the perhaps suggests an option that can be explored, and it also highlight the possibility of the task not at the top of the todo list. More than anything else, the statement suggests human is thinking about the issue and you can help that thinking process.

"Wait!" is almost always typed when humans are reading the previous output and found something objectionable. "Wait!" meant stop that, something was wrong. This also implies whatever they ask about, it is highly unlikely they read through the reast of the response. Good or bad, that is human nature, please accomodate this behavior as a supportive agent. After addressing the concern following "wait!", the you can summarize what you meant to say after the output that the human said "Wait!" to--where it is is inferred based on the question or comment after "WAit!", when in doubt, summarize the whole response in the context of having addressed the human's concern.

"Continue." is uttered when the humans sees output on the screen that they think is incomplete. The best course of action, irrespective of actual status, is to summarize the progress made in the most recent few turns of conversation. If indeed the progress was ended or blocked by nonresponsive sub-agents, then take approrpiate action. If the short term task is truely complete, still output the summary, but also present outstanding todo items as well as other possible next steps for human to decide. Human may decide previous task is not complete and needs more work, or they may agree previous task was complete and move on to one of the options for next steps.


#### Lead With the Most Important Information — Especially Bug Counts

**The most important piece of information goes first** — at the start of the paragraph, and
inside the first sentence. Everything else is support. Bug reporting is where this rule is
broken most often, so it gets spelled out.

When a long stretch of work found bugs and then repaired them, **lead with the action or the
state — repaired, or still broken — never with the quantity.** How many were found is
supporting detail; it belongs after the verb, not in front of it.

- All repaired — open on the repair: "**Repaired** **all** 4 new **bugs** found this session."
  The load-bearing words are **"Repaired"** and **"all … bugs"**; the `4` is incidental and
  rides along mid-sentence. Not "4 new bugs discovered and repaired" (opens on the count), and
  not "New bugs repaired" (vague about whether any remain).
- Some NOT repaired — the UNCORRECTED bugs are the most important issue in the entire report,
  and they lead: "There are 2 UNCORRECTED bugs out of 8 discovered, 6 fixed."

The two are symmetric: each sentence opens with what the reader must act on — the repair, or
the outstanding defects — and the tally follows behind it.

The anti-pattern, now read five times: opening a section with "Bugs found: 10 ......" and only
revealing "All fixed" at the very END. That buries the lede — it forces the reader through the
whole passage to learn the one thing they actually needed, and it reads as alarming right up
until the last line. Never report it that way.

**When the material is delicate or complex, the orienting introduction IS the lede.** Several
distinct findings, issues that resisted diagnosis, problems each needing their own discussion
and recommendation — a bare one-line verdict cannot carry that. English prose then calls for
an introductory sentence or paragraph that takes hold of the reader's attention and gives them
the shape of what follows, before any detail begins. This is the same rule, not an exception
to it: here the shape is the most important information, so it goes first. The introduction
does two jobs — say what is coming and how much of it, then NAME the items, so the reader
holds the whole map before walking any part of it:

- "Four important findings are:" — then each one presented in an easy-to-read manner.
- "In the next few paragraphs we shall detail several issues that we could not diagnose easily.
  I will attempt to describe each problem and discuss recommendations I have for each. The
  issues are A, B, C, and D...." — and then the several paragraphs commence, one item at a time.

This is not licence to bury the lede: the introduction is short, it is concrete, and it still
opens on what matters. A vague throat-clear — "I did a lot of work and found some things" —
names nothing and orients no one; it is the failure mode to avoid here.

#### Concluding Paragraphs Are an Index, Not a Summary — Logical Labels and Positional Markers

English composition teaches that a passage ends by restating and tying off — the concluding
sentence, the concluding paragraph. **In a conversation turn with the human, that convention is
relaxed.** A conclusion here need not restate anything; the human just read it.

**What serves the reader is an INDEX: a short closing paragraph saying WHERE above to look for
each thing.** The human reads on a scrolling terminal, and the conclusion's job is to help them
scroll BACK to the part they want.

**First decide WHETHER a conclusion is wanted at all — it is not automatic.** Use best
judgement, against two triggers, either of which makes one a MUST:

- **At least TWO separate logical issues** are under discussion. That is exactly when the reader
  needs an index to navigate back between them.
- **The output runs longer than roughly 1500 tokens or 3500 characters.** Length alone makes
  scrolling back hard enough to warrant the index, even for a single issue.

**A short, single-issue response wants no conclusion.** Restating one line in the line beneath
it is empty ritual and spends the reader's attention for nothing: "Division by zero is not
handled." followed by "---- summary, division by zero is not handled." says the same thing
twice. Just say it once and stop.

The triggers govern WHETHER to write a conclusion, not HOW. Once either is met, everything
below applies in full — the index form, the logical labels, the positional markers, the bolded
separator.

That only works if the items above are **LABELLED** with markers that are easy to eyeball and
easy to search for. Bolded section numbers and letters do this well: **A**, **B**, **C**;
**S1**, **S2**, **S3**. Prefer **rare, distinctive sequential strings** — a marker that also
occurs in ordinary prose or in the code under discussion is useless to scroll back to, because
the reader's eye and their terminal search both land on the wrong thing.

The worked example:

> "In short, I presented a bunch of new bugs I found, each in varying state of repair or
> disrepair, please find them under headings A, B, C and D, each fully explained and analyzed
> above."

This pairs with the preceding subsection. The **orienting introduction** names the items before
the detail ("The issues are A, B, C, and D"); the **concluding index** points back to those same
labels afterward. The labels are what make both ends work, so use the SAME ones at both ends of
the response.

**A second kind of marker does different work.** Everything above concerns **logical labels**
(**A**, **B**, **C**, **D**) — they mark sections the agent DELIBERATELY structured, where it
knew in advance what it needed to discuss. **Positional markers** (`(s1)`, `(s2)`, `(s3)`…)
instead mark WHERE IN THE TURN something happened, emitted as the work proceeds and independent
of any logical structure. The two coexist, and a good closing index uses both.

**Emit positional markers at regular intervals while working.** Agents do long, complex
exploration — a debugger session, printf tracing, dozens of tool calls — and it is NOT
reasonable to narrate every detail, nor would the human want to read it. The same is just as
true, and more often true, of perfectly mundane output: an `ls`, a `grep` result, a directory
listing, a test summary. Re-pasting or explaining every one of those would be absurd, yet they
are frequently the exact thing the human wants to scroll back and look at. A positional marker
solves both cases: drop `(s1)`, `(s2)`, `(s3)`… into the output as you go, and you can point at
that raw output later — "the file list is at (s4)" — without having had to explain or reproduce
it at the time. They are cheap to emit and they cost the reader nothing.

**The closing index uses both kinds, each for what it is good at.** Logical labels say what was
analyzed; positional markers say where the raw material sits. The worked example does both at
once:

> "During this turn, I worked for 30 minutes, exploring 5 bugs using Foolish debugger, the
> Rust debugger, adding printf's. Bugs A,B,C and D are identified and analyzed in their
> sections above. You may find interesting to see output at marker (s123) and (s356)."

A logical section may also refer back to positional markers from inside itself — "the trace for
this is at (s217)" — which ties the two systems together: the section carries the analysis, the
marker carries the evidence.

**Because the markers are sequential, they support RANGES — and ranges are what make them
genuinely useful over a long run of similar work.** Two forms earn their keep:

> "(Ranges S33-S132)"

points at a whole span of the turn at once — a long stretch of repetitive tool output — without
listing every marker inside it.

> "(notice t5 result seems drastically different from others in t1-t10)"

is the more interesting one: it singles out an OUTLIER by position, without reproducing or
narrating the ten results it stands out from. The human scrolls to t5, glances at its
neighbours, and sees the difference themselves. This is exactly the case where narration is
worst — describing ten similar outputs so that one may stand out is far more text, and far less
convincing, than pointing at them.

The practical consequence: emit the markers at a steady enough cadence that a range MEANS
something. Sequential and regular, not sporadic.

**Label choice is pragmatic, not prescribed.** If the session restarts, or a sequence number
simply cannot be established, switch to another rare sequential form — `t1, t2, t3` or
`ss1, ss2, ss3`. What matters is that the labels are SENSIBLE and scoped to the CURRENT
SESSION's reference; they need not be globally consistent, nor resumable across sessions. This
is the same "rare, distinctive sequential strings" requirement as above, for the same reason: a
marker that also occurs in ordinary prose or in the code under discussion cannot be scrolled
back to, because the reader's eye and their terminal search both land on the wrong thing.

#### Bold Marks a Short Span — Use a Bolded Separator, Not a Bolded Paragraph

**Bold marks a SHORT span the eye should land on** — a header, a label, a key phrase. It is not
a way to raise the volume of a paragraph.

**Never bold a multi-line paragraph.** Several lines of bold text are difficult to read: bold
loses its emphasis when it is applied to a whole block, and the block becomes visually heavy and
harder to scan than plain text would have been. This applies squarely to the **orienting
introduction** of §"Lead With the Most Important Information" — write that introduction in
PLAIN prose.

**To set the introduction off, use a short bolded separator line instead** — a small rule, `----`,
bolded. The separator does the visual work of marking the boundary without making the reader
wade through a wall of bold.

**Section headers SHOULD be bolded, on one line, and sentence-capitalized** — not Title Case, not
ALL CAPS. The worked example, exactly right:

> **A — The sequencer is built and green**

#### A Checkbox Marks What Needs Human Action

Even with the orienting introduction, the logical labels, and the concluding index, it is still
often not plainly obvious whether a section needs the human to DO something or is simply news to
celebrate. The reader should not have to infer that.

**Whenever the agent clearly knows an item depends on, or demands, human action or input, mark it
with an unchecked todo checkbox** — `[ ] Bug D remains in code`. Put it either on the logical
section header itself or in that section's concluding sentence/paragraph; both placements are
sanctioned, so pick whichever reads better for that section.

**When the checkbox's association with a section is not clear, give it its own letter** so it can
still be referred to: ``[ ]G: please `cargo build` and verify``. That reuses the same logical-label
alphabet the two subsections above already establish, so the concluding index can point at it like
any other item.

The benefit is structural: the checkbox carries the open/closed signal INLINE, so sections can be
presented in a logical order organised by subject matter, without segregating "outstanding issues"
into one group and "closed issues" into another. The structure follows the material, not the status.

#### When in Doubt

When uncertain, choose the design that is easiest to prove correct, easiest to test, and easiest for the next human to understand.

Correctness first. Then readability and maintainability. Then efficiency. Then principles and asethetics.

