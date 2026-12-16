# 2026-12 Recovery — transition document

> **Status as of 2026-12-16 — parts of this document are out of date.** Work resumed on 2026-12-15 and
> took a different route from §E/§G: **FOOP-37** (`docs/foop/FOOP-37.md`, branch
> `claude/foop-37-deferral-by-use-case-1346c51b`) was written and implemented ahead of FOOP-07. It
> makes the recursion programs run. §C is also wrong on one point: FOOP-26 and FOOP-46 **do** have plan
> files on `jia` (commit `03e0bea0`). Read FOOP-37 and `docs/foop/INDEX.md` §"Track 6" before acting on
> anything below.

Written 2026-12-09 because the development environment is being re-imaged: every Claude Code session,
its conversation history, its private memory directory, the scratchpad and any un-pushed git state will
be gone. This file, on `jia`, is what a fresh agent (or human) needs to continue to completion.

**Read order for a fresh agent:** `AGENTS.md` (= `CLAUDE.md`, a symlink) → `rust_instructions.md` →
`foop.md` → this file → `docs/foop/INDEX.md` §"Track 6" → `docs/foop/FOOP-07.md` and
`docs/foop/FOOP-07.plan.md`.

## A — State in one paragraph

Nothing is broken and no code work is in flight. `jia` at `e9ba3ee5` (2026-10-16) passed
`cargo test --workspace` with 0 failures when measured on 2026-10-16 (not re-run since). The last sessions
(2026-10-16/17) produced only documents: the FOOP-27 specification commits already on `jia`, and — committed
together with this file — a new plan `docs/foop/FOOP-07.plan.md` plus two human rulings folded into
`docs/foop/FOOP-07.md`. **FOOP-07 has not begun**: no worktree, no branch, no Rust changed, spec still
`status: Draft`, `begun: [ ]`. The next action is to finish iterating the FOOP-07 plan, then execute it.

## B — Where the project is going (the sequencing)

The goal the current chain serves is **Project Euler 1 and fibonacci running on `foolish-ubca2`**. The
order is `docs/foop/INDEX.md` Track 6 (authoritative; re-read it, this is a summary as of 2026-10-17):

| # | FOOP | State (2026-10-17) | Notes |
|---|---|---|---|
| 1 | FOOP-56 NYES groups | landed per INDEX; its own frontmatter still says `Draft` | stale frontmatter — confirm with the human, do not "fix" silently |
| 2 | FOOP-36 Foolish-rendering sequencer | Complete | |
| 3 | FOOP-86 retire UBCa | Complete, merged 2026-09-21 | `foolish-ubca2` is the sole evaluator |
| 4 | FOOP-96 split `fvm_storage.rs` | merged (`dee80c72`); status still `Implementing`, close-out boxes open (9 unchecked) | small close-out task |
| 5 | **FOOP-07** `.` vs `?`, miss outcomes | Draft; plan written, not begun | **next to execute** |
| 6 | FOOP-26 ∥ FOOP-46 (marks/UFM/three-beat; `BraneConcatOp`) | both Draft | the human leans 46 → 26 sequential, pending FOOP-46's H1. Together they are what make Euler-1 run; re-enabling `future_exercise_inputs/project_euler/1.foo.disabled` is their acceptance test. FOOP-26 says Euler 1 still needs a brane-depth mark remover (its own, unwritten FOOP). |
| 7 | FOOP-27 Equivalences (absorbed FOOP-76) | Draft; spec written 2026-10-16, plan has 0 boxes checked | CODE phase runs immediately after FOOP-26. Its Phases 1–3 (design, illustrations, planning) may run in parallel now, under its §D.4 concurrent-efforts rule. Phase 1 needs the human's answers to Q-A1–A5, Q-E3a–d, Q-C1, Q-C2. |
| 8 | FOOP-17 FOOP attachments | Draft | blocks nothing |

Also `Implementing` but off this chain: FOOP-55 (Project Euler 1 on the RETIRED `foolish-ubca`; see
Appendix M — treat its branch as a design source only), FOOP-33 (13 unchecked boxes).

## C — What is LOST and cannot be recovered from this repository

- **The earlier drafted plans for FOOP-07, FOOP-46 and FOOP-26.** `FOOP-27.md` §D.4 cites them on branches
  `worktree-agent-a5e87dc31591ca72a` (`2b0aec55`), `worktree-agent-ae848d2712c666948` (`c1bc7930`) and
  `worktree-agent-ad3e1d633707bbe7f` (`d4bb0d51`, `cfe0cd27`). None of those branches or commits exists in
  this clone or on `origin` (checked 2026-10-16 and 2026-12-09). Their open questions (FOOP-07 Q1–Q7,
  FOOP-46 H1–H6, FOOP-26 Q-A–Q-C) are therefore not recoverable. FOOP-07's plan was rewritten from its spec.
  FOOP-46 and FOOP-26 have NO plan file; they must be planned afresh from their specs.
- **The "other instance implementing FOOP-46".** On 2026-10-17 the human said another instance was
  implementing FOOP-46 elsewhere. Nothing of it is visible from this repository. [ ] Human: say whether
  that work exists anywhere, and push it if so; otherwise FOOP-46 starts from its spec.
- Everything local was verified pushed on 2026-12-09: no local branch has commits missing from `origin`,
  no stash, no worktrees.

## D — FOOP-07: decisions already made by the human (do not re-ask)

1. **Plan source (2026-10-16):** write the plan from the spec. Done: `docs/foop/FOOP-07.plan.md`.
2. **Baseline strategy (2026-10-16), verbatim:** "let's copy the tests to a .pre-07.foo, run the einmo tests
   to create "Checked" old outputs. Then we do code changes and einmo tests until new einmo tests behave
   correctly (and all old tests fail). Human signs new files having both new and old outputs, Then we
   delete .pre-07.foo inputs and outputs as a final step." This is encoded in the plan as an accepted,
   named exception to the non-regression rule. The agent's reading of "human signs…" — agent prepares
   old/new side-by-sides, the human signs with their own key, the agent never writes `verified/` — was
   stated to the human and not contradicted, but also not explicitly confirmed.
3. **Coordination with FOOP-46:** FOOP-07 works in its own worktree and merges first; the 46 work then
   merges `jia`.
4. **Ruling A (2026-10-17), verbatim "4.x is NK of course":** a CONSTANT/INDEPENDENT anchor that is not a
   brane (`4.x`, `4#0`) settles NK, reason `<value> is not a brane`. WOCONSTANIC is ONLY for an
   ECONSTANIC/WOCONSTANIC anchor. In the spec §4.2.
5. **Ruling B (2026-10-17, "SGTM"):** annotations — `.`: `!! NK: <name> is not in <anchor>`;
   `#N`/`^`/`$`: `!! NK: no statement at index <N> in <anchor>`; NK anchor: `!! NK: due to NK anchor.`
6. **Process ruling (2026-10-17):** FOOP spec/plan files are iterated until "a fresh and cheaper agent" can
   read the plan and implement the feature fully from it. That is the acceptance bar for a plan.

## E — FOOP-07: what is NOT done, in order

- [ ] **E1 — Finish making the plan cheap-agent-executable.** Phases 1–3 carry inline facts (command forms,
      test templates, a table of the 8 settle sites S1–S8 with before/after, a `MissCause` /
      `settle_search_miss` design, stop conditions). Phases 4 and 5 are still loose: no script for creating
      the `.pre-07` twins, no format for the old/new side-by-side review, no content spec for
      `foop/07/comprehensive.foo`. The proposed (not yet approved or run) method: have a fresh cheaper model
      cold-read the plan READ-ONLY and list every step it cannot execute without guessing; fix; repeat
      until it finds none.
- [ ] **E2 — Re-verify the plan's facts.** Every line number and count was read at `e9ba3ee5`. If `jia`
      has moved, re-check them (`git log --oneline e9ba3ee5..jia`). The plan's expanded paths assume the
      repository at `/yolo/foolish` and a worktree at `/yolo/foolish_worktrees/foop-07-direct-access-search`;
      **re-expand them for the new environment before starting.**
- [ ] **E3 — Phase 0 human gates:** the human sets `status: Final` then `Implementing`, `begun: [x]`.
      Two spec Open Questions remain and are answered by the plan's own phases (do `&`-forms inherit
      their group — Phase 2 tests; does any einmo case reveal a design conflict — Phase 4 list).
- [ ] **E4 — Execute Phases 1–5** of the plan.

Known unknowns flagged in the plan (verify early, they could change the design):
- Nobody has verified that recoordination revives a WOCONSTANIC *search*; the spec's row-2 example
  (`{hit = later.x; later = {x=42};}` gaining a value) assumes it. Stop condition in Phase 3b.
- What `contexted_search_from_anchor` returning `None` means (scan miss vs anchor has no position).
- `einmo_gate_verified` requires output == checked == verified for EVERY input, and all 183 cases have
  `verified/` twins. New unsigned cases (`.pre-07` twins, `foop/07/*`) should turn that gate red from
  Phase 1 until the human signs. This was read from `einmo_gates.rs`, NOT observed; Phase 1 starts with
  a one-file probe. **Never add `#[ignore]` to that gate.**
- The two checked Phase-0 boxes in the plan carry the timestamp `15:45`; the real time was about 15:41.

## F — Environment to rebuild

- Rust stable (was `rustc 1.99.1`), `cargo fmt`, `cargo clippy`. Edition 2024.
- `bun` (for `.opencode/tools/bundle_repo_ctx.ts` and `ast_grep_engine.js`), `ast-grep`, optionally
  `ferroscope`, `rust-gdb`.
- `einmo` CLI was NOT on `PATH` in the old environment; README.md §"Running specific tests" says
  `cargo build -p foolish-cli -p einmo` and use `./target/debug/einmo` — verify that still builds (AGENTS.md
  notes einmo was extracted to its own repository; this was not checked).
- If `CARGO_TARGET_DIR` is set, the README's `./target/debug/foolish-cli` evaluator command silently yields
  EMPTY outputs that `einmo evaluate` accepts.
- The human's einmo `verified` signing passphrase is not in the repository by design. The `checked`
  passphrase `foolish-ubca2-suite2` in `einmo.toml` must not be changed.
- Remote: `git@github.com:frcusaca/foolish.git`; main branch is `jia`. Claude Code branches must be named
  `claude/<name>-<session-id>` to push.
- First action in the new environment: `cargo test --workspace` and confirm 0 failures before any Phase work.
- Root files `crash-log.md` and `session-ses_0d93.md` (2026-09-01) are old session records, not
  instructions.

## G — Recommendations for progressing faster (the agent's, NOT decided — each needs the human's yes)

These come from retracing the history with the code and all the specs in view. None is a ruling.

**G1 — The critical path contains an unwritten FOOP.** The chain's stated goal is Euler-1 running, but
FOOP-26 itself says Euler 1 stays blocked after it for want of a **brane-depth mark remover**, "left to
its own FOOP". That FOOP does not exist. If it is not specified while 07/46/26 are in flight, the chain
ends with the goal still unmet. Recommendation: write its spec now (design only, a larger model, no code)
and give it a place in INDEX Track 6. Source material: FOOP-26 §"Change 1" and the FOOP-55 branch
(`worktree-foop-55-event-handlers`, on `origin`) as a DESIGN source only (Appendix M).

**G2 — Three cheap spikes before FOOP-07's plan is finalized.** Each is under an hour on a throwaway
branch that is never merged, and each replaces a guess in the plan with a measurement:
1. *How many einmo cases move?* Apply the settle rule crudely at sites S3 and S6 only and run
   `einmo_gate_checked`. Whether the answer is 5 or 150 decides how Phase 4 must be organized.
2. *Does recoordination revive a WOCONSTANIC search?* Run `{hit = later.x; later = {x=42};}` and a
   detached-and-recoordinated variant with the anchor arm forced to WOCONSTANIC. If it does not revive,
   the spec's §3 promise needs evaluator work the plan does not contain — a scope change to raise.
3. *What exactly does `einmo_gate_verified` do with an input that has no `verified/` twin?* One copied
   file, one gate run.

**G3 — Land FOOP-07 in two merges, not one.** Stage 1: the `direct_access` marker plus "`.` renders as
`.`" — no behaviour change, so every moved baseline differs ONLY by `?` → `.` at written-dot sites, which a
script can verify mechanically (rewrite the old output, diff against the new). The human signs a
machine-checked, render-only batch. Stage 2: the settle rule and the NK annotations — the semantic change,
with a much shorter list for real statement-by-statement review. This separates the large boring diff from
the small important one, and gives FOOP-46 a stable `.`/`?` distinction sooner.

**G4 — The human's answers are the bottleneck; batch them.** Four FOOPs are each waiting on questions,
and a reader who answers the first question tends not to reach the fifth. Have one agent collect a single
questionnaire, with a recommendation per item, from: FOOP-27 Phase 1 (Q-A1–A5, Q-E3a–d, Q-C1, Q-C2,
Appendix 1 §X1.3), FOOP-46 §Open Questions (the lost H1–H6 must be re-derived from the spec), FOOP-26
§Open Questions (likewise Q-A–Q-C), the 46 → 26 ordering, and the housekeeping items in G7.

**G5 — Decide the signing cadence once.** All 183 cases have human-signed `verified/` twins, and FOOP-07,
46, 26 and 27 EACH move rendering. Under the present rules that is four rounds of human re-signing with
`einmo_gate_verified` red in between. Options for the human: (a) sign per FOOP (safest, slowest);
(b) keep `checked/` reviewed per FOOP by the agent and re-sign `verified/` once when 26 lands, accepting a
red Verified gate for the duration (the `.pre-07` method generalizes: `.pre-46`, `.pre-26`). Whichever is
chosen, build the old/new side-by-side review generator ONCE in FOOP-07 Phase 4 as a reusable script, not
as a one-off.

**G6 — Run work in parallel by kind, not by FOOP.** The files overlap (`search_dispatch.rs`,
`sequencer.rs`), so two CODE efforts in parallel will conflict; but code, planning and specification do
not. While a cheaper agent executes FOOP-07: a larger model re-plans FOOP-46 and FOOP-26 from their specs
(their plans are lost, §C), writes G1's spec, and carries FOOP-27 Phases 1–2. FOOP-46/26 plans should be
written against FOOP-07's SPEC (the miss rule is decided), then have their line-number facts re-verified
after 07 merges.

**G7 — Small things to clear first (each validates the new environment).**
- FOOP-96 close-out: merged at `dee80c72`, 9 boxes still open, status still `Implementing`.
- FOOP-56 frontmatter says `Draft` though INDEX says it landed.
- INDEX.md's table lists FOOP-55 as `Draft` while its frontmatter says `Implementing`.
- `.claude/skills/foop-use-maintain` and `foop-write-plan` still give commands for the retired crate
  (`cargo test -p foolish-ubca …`, `foolish-ubca/einmo_suite`); `rust_instructions.md` §"Phase-by-phase
  testing discipline" does too. The live crate is `foolish-ubca2`. `.claude/` is a restricted path for
  agents (AGENTS.md "Important Safety Guide Rails") — the human applies that edit.
- AGENTS.md already flags: the stale `zweimomo` crate entry, and the un-audited NYES-transition test
  convention in `foolish-ubca2`.

**G8 — Keep Euler-1 as a measured, non-gating signal.** At the end of every FOOP on the chain, run
`future_exercise_inputs/project_euler/1.foo.disabled` (and FOOP-26's `foop/55/euler_small`) and record the
result in that FOOP's plan. "Measured, not gated" is FOOP-26's own phrase; recording it each time shows
whether the chain is converging on the goal or merely completing FOOPs.

**G9 — Plan acceptance test.** Adopt the cold-read (§E1) as a standing step for every plan on this
chain: a fresh cheaper model, read-only, lists what it cannot execute without guessing; the plan is done
when that list is empty. Record the result at the top of the plan so the next session does not repeat it.

**Suggested order in the new environment:** `cargo test --workspace` → G7 close-outs → G2 spikes → G3
decision → finish and cold-read the FOOP-07 plan → execute FOOP-07 (cheaper agent) while G1, G4 and the
46/26 plans proceed (larger model) → FOOP-46 / FOOP-26 → FOOP-27 code phase.

## M — Appendix: the agent's private memory, preserved

These files lived in `~/.claude/projects/-yolo-foolish/memory/` and are lost with the image. They are
notes an earlier agent kept; each reflects what was true when written (dates inside) — verify before
relying on one. To restore, recreate them in the new memory directory. Known staleness: the FOOP-36 and
FOOP-55 notes predate FOOP-86 (UBCa retired, one einmo suite, 183 verified cases).

### `MEMORY.md`

````markdown
- [Atlas = human](project_atlas_is_human.md) — in FOOP docs "Atlas" means the human reviewer; say "human" to the user
- [Test-failure triage discipline](feedback_test_failure_triage.md) — never resolve a broken test by deleting/weakening it; inspect against spec+name first
- [Delegate small tasks](feedback_delegate_small_tasks.md) — use a Sonnet 5 sub-agent for small/mechanical coding work
- [FOOP-55 → ubca2 port](project_foop55_ubca2_port.md) — abandoned euler/fib branch; design is the asset, code is not
- [UBC lineage names](project_ubc_lineage_names.md) — UBCa/b/c/d are evaluator implementations, not language versions
- [foolish-core clippy debt](project_core_clippy_debt.md) — 4 pre-existing sequencer.rs errors break the workspace -D warnings gate
- [Spec text lags commits](feedback_spec_text_lags_commits.md) — on FOOP branches, check git log after the doc's Last Updated date
- [Rendering vs identity accessors](feedback_rendering_vs_identity_accessors.md) — don't narrow a shared identity accessor for a rendering rule; check at the call site

````

### `feedback_delegate_small_tasks.md`

````markdown
---
name: feedback-delegate-small-tasks
description: "Delegate small, well-defined coding tasks (searching for a symbol, removing it, mechanical edits) to sub-agents using the Sonnet 5 model"
metadata: 
  node_type: memory
  type: feedback
  originSessionId: a369473a-c0bc-498d-b60b-523b8027b779
  modified: 2026-08-18T08:08:35.872Z
---

For small, mechanical coding tasks — searching a codebase for a symbol, removing/renaming
something across files, other well-scoped low-complexity work — use the Agent tool with a
Sonnet 5 model sub-agent rather than doing it inline in the main thread.

**Why:** User (dlf 3-0) said explicitly (2026-08-18), giving "searching for extremum and
removing them" as the example of what counts as small enough to delegate.

**How to apply:** When a task is (a) small in scope, (b) mechanical/well-defined (not requiring
deep judgment calls that benefit from the main thread's accumulated context), delegate it via
Agent with `model: "sonnet"` rather than doing the grep/edit cycle inline. Reserve inline work
in the main thread for tasks needing the full conversation context or careful multi-step
judgment (e.g. diagnosing why a test fails against spec intent).

````

### `feedback_rendering_vs_identity_accessors.md`

````markdown
---
name: feedback_rendering_vs_identity_accessors
description: "Don't narrow a shared identity accessor to satisfy a rendering rule — check at the call site instead"
metadata: 
  node_type: memory
  type: feedback
  originSessionId: 34ba3b11-b68e-4f5f-9d45-c8eb5a6561e0
  modified: 2026-09-07T23:36:18.395Z
---

When a rendering rule needs "may I spell it this way HERE?", do not add that condition to the
accessor that answers "what IS this thing's name/identity?". Add it at the rendering call site.

**Why:** In FOOP-36 §N4.b I added an in-context check to `FirPointer::get_display_name`
(`foolish-ubca2/src/fvm_storage.rs`). That method is also the identity oracle for FOOP-33's
no-rename rule (`check_rename_of_named_creation`), so narrowing it silently disabled a language
rule — an NF refusal became a plain `⬤` — and moved a `verified/`-backed `einmo_suite`
baseline. Rendering permission and object identity are different questions that happened to
share one accessor.

**How to apply:** Before editing a shared accessor, `grep` its call sites. If any caller uses it
for semantics rather than display, the new condition belongs in the display caller. The einmo
gates catch this: an unexpected diff in a suite your change should not touch (especially one
with a `verified/` twin) means you changed meaning, not formatting. See
[[feedback_test_failure_triage]].

````

### `feedback_spec_text_lags_commits.md`

````markdown
---
name: feedback_spec_text_lags_commits
description: On the FOOP-55 branch, spec prose lags later commits — check git log after the doc's Last Updated date
metadata:
  type: feedback
---

When mining an in-progress FOOP branch for design decisions, the `.md` body can be
STALE relative to commits that came after its "## Last Updated" date. Verify any
"DECIDED" item against `git log` before treating it as settled.

**Why:** concretely burned once. FOOP-55 §3's UFM angle-run rule reads "a run of 4+ is
ILLEGAL", and I carried that into a new spec as a blocker requiring the human's key to
respell a verified-twinned baseline. Commit `e18c31dd`, made AFTER the spec's last
update, records the human correcting exactly that: the rule is **asymmetric** — openers
strict (4+ `<` illegal) *precisely so that* closers can be greedy — so `<<a+<<b>>>>`
parses unchanged and no baseline is touched. I had invented a blocker that had already
been retired.

**How to apply:** for each carried decision, run
`git log --oneline --since=<doc Last Updated date>` on that branch and read the bodies —
commit messages there carry human corrections verbatim and are more current than the
prose. Related: [[project_foop55_ubca2_port]]

````

### `feedback_test_failure_triage.md`

````markdown
---
name: feedback-test-failure-triage
description: "When encountering broken/failing tests during FOOP-55 work, inspect adherence to spec and test intent — never resolve by deleting, disabling, or weakening the test"
metadata: 
  node_type: memory
  type: feedback
  originSessionId: a369473a-c0bc-498d-b60b-523b8027b779
  modified: 2026-08-18T08:07:28.099Z
---

When a test fails during implementation work (e.g. FOOP-55's strip-budget / concatenation
ergonomics changes breaking older tests), the correct response is to **really inspect** whether
the new/changed behavior adheres to the current specification, and whether the failing test's
own name and documentation describe a purpose that's still valid — not to mark the test useless,
delete it, or remove/soften its assertions to make it pass.

**Why:** User (dlf 3-0) said explicitly (2026-08-18): breaking some older tests is *expected*
when strip-budget/concatenation-ergonomics semantics change, but resolving that must go through
real specification-adherence review, "not by marking them useless or removing offending tests."
This mirrors AGENTS.md's Promotion Review Gate philosophy (justify every line, never promote
past a contradiction) but applies it to unit test failures too, not just einmo output.

**How to apply:**
1. Read the failing test's name and any doc comment — what is it claiming to pin?
2. Re-read the current in-force FOOP spec section governing that behavior.
3. Decide: is the test's expectation still correct (→ fix the implementation), or did the
   spec legitimately change this behavior (→ update the test's expectation, with a comment
   citing the FOOP section, and say so explicitly when reporting)?
4. Never resolve by deleting the test, disabling it, or loosening its assertion just to get
   green — that's the same failure mode AGENTS.md calls out for a test wrapped in `if let` that
   can't fail (see FOOP-55 §3A's own history: a vacuous test was treated as a *defect to fix*,
   not a target to preserve).
5. When genuinely unsure whether a divergence is a regression or an intended spec change,
   accumulate the doubt and report it rather than silently picking one path.

````

### `project_atlas_is_human.md`

````markdown
---
name: project-atlas-is-human
description: "In FOOP docs, \"Atlas\" refers to the human reviewer/decision-maker — not an agent or tool"
metadata: 
  node_type: memory
  type: project
  originSessionId: a369473a-c0bc-498d-b60b-523b8027b779
  modified: 2026-08-18T08:07:11.830Z
---

In the foolish project's FOOP documents (e.g. FOOP-55), "Atlas" is the name used for the human
who reviews decisions, gives direction, and signs off on promotions. It is not a bot, agent, or
external system — treat "Atlas directed X" / "consult Atlas" as "the human directed X" / "ask the
human."

**How to apply:** When FOOP docs say "STOP and ask Atlas" or "Atlas's decision", that maps
directly to pausing and asking the user (dlf 3-0). Say "human" when talking to the user about
this, not "Atlas" — they flagged this explicitly on 2026-08-18.

````

### `project_core_clippy_debt.md`

````markdown
---
name: project_core_clippy_debt
description: foolish-core/src/sequencer.rs carries 4 pre-existing clippy warnings that only break a -D warnings gate
metadata: 
  node_type: memory
  type: project
  originSessionId: 3050b4c7-5e2f-4b3f-8619-f51ffb7ba2c1
  modified: 2026-09-01T23:53:15.858Z
---

`cargo clippy -p foolish-core --all-targets` emits **4 warnings** (not errors) in
`foolish-core/src/sequencer.rs` — lines 187, 537, 563, 743, `iter_next_slice` and
similar. Verified 2026-09-01.

They are harmless on a plain clippy run and only become build-breaking under a
workspace-wide `-D warnings` gate (which `rust_instructions.md` mandates). Any FOOP
scoped to another crate should run clippy with `-p <that crate>` and report the
conflict rather than editing `sequencer.rs` to satisfy a workspace gate — especially
[[project_foop36_ubca2_sequencer]], whose scope guard forbids touching that file.

**Why:** an earlier note recorded these as "4 errors", which overstates them and
would push an agent into an out-of-scope fix.

**How to apply:** scope clippy to the crate under work; mention the debt, don't clear it.

````

### `project_foop36_ubca2_sequencer.md`

````markdown
---
name: project_foop36_ubca2_sequencer
description: FOOP-36 gives foolish-ubca2 its own sequencer rendering FIR as parseable Foolish; should land before FOOP-26
metadata: 
  node_type: memory
  type: project
  originSessionId: 3050b4c7-5e2f-4b3f-8619-f51ffb7ba2c1
  modified: 2026-09-01T23:53:28.496Z
---

FOOP-36 (created 2026-09-01, Draft) adds `foolish-ubca2/src/sequencer.rs` with two modes:
`Foolish` (default — renders FIR as valid Foolish source that parses back in) and
`Detailed` (pure delegation to `foolish_core::FirSequencer`, unchanged).

Key design points that are easy to get wrong:

- **Render the expression as written, never the evaluator's conclusion** (§3). A resolved
  search renders as the search (`r = b?a.*`, not `r = 3`) — the next compiler re-resolves it
  and reaches constanic itself. Rendering the value keeps the text parseable but loses the
  FIR's shape (`3` re-parses to a constant, not a search). Uniform across NYES states.
- **The one exception turns on position, not state** (§3.1): a FIR *substituted* into a use
  site renders the substituted value, having no source text there. `misc/sff_vs_sf_timing_difference`
  is the case that proves it — `sf` and `sff` are identical words settling to 1 and 10.
- **Round-trip splits in two.** Property 1 "it parses" is universal, including pre-constanic
  FIR. Property 2 "idempotent" is required only of constanic FIR — einmo also captures
  mid-evaluation snapshots for debugging, and a stepping FIR legitimately moves.
- **States with no Foolish syntax** (PREMBRYONIC/EMBRYONIC/BRANING/ECONSTANIC/WOCONSTANIC)
  render as the expression's *written form* with the state in a `!!` comment, which the
  parser discards. NK renders `???` plus a brief reason.
- **Scope guard:** touches no `foolish-core/src/sequencer.rs` line and no `foolish-ubca`
  file, so the sibling crate's baselines cannot regress by construction. See
  [[project_core_clippy_debt]].
- All 179 `foolish-ubca2` einmo baselines change — rendering only, never values.
- **`foolish-ubca2/einmo_suite/verified/` is POPULATED** — 179 signed artifacts and
  `einmo_gate_verified` PASSES (measured 2026-09-02, crate 134/134). FOOP-16 and
  `ubca_snapshot_tester.rs`'s doc comment both say it is empty and the gate is expected to
  fail; **that is stale.** Every re-rendered case therefore has a frozen `verified/` twin, and
  restoring the gate needs a human key — FOOP-36 §Q6 is that blocking decision.

**Why:** ordering matters. FOOP-26 (marks/concat/three-beat, same crate, Draft) moves the
same baselines for *semantic* reasons. FOOP-36 first means FOOP-26's diffs appear in Foolish
rather than in FIR-dump vocabulary, and reviewers can predict expected output from the spec.

**How to apply:** confirm the FOOP-26 ordering with the human before either merges — it is
this FOOP's blocking Phase 0 question.

````

### `project_foop55_ubca2_port.md`

````markdown
---
name: project_foop55_ubca2_port
description: FOOP-55 (euler/fib) branch was abandoned mid-flight; its design work is being re-specced onto foolish-ubca2
metadata:
  type: project
---

FOOP-55 lives on branch `worktree-foop-55-event-handlers` (worktree
`.claude/worktrees/foop-55-event-handlers`), 113 commits ahead of jia's merge-base
`d78f86a8`. It targets `foolish-ubca`, which FOOP-16 has since superseded with
`foolish-ubca2` (arena/`FVMStorage`, single `fvm_storage.rs`).

State of that branch as of 2026-09-01 (measured, not assumed):
- Builds clean; 387 unit tests pass; last commit is literally named "buggy".
- Plan is ~102 of ~300 checkboxes done.
- einmo_gate_checked FAILS: 4 pre-existing baselines regressed
  (foop/42 hfs, foop/62 sf_sff_nested_combined, misc/concat_sf_f_more,
  misc/sf_of_sff) — a violation of the project's non-regression hard rule.
- Neither goal program runs: exercises/fibonacci/1.foo and foop/55/euler_small.foo
  both settle NK(ITERATION-EXCEEDED). In euler_small the macro `'cmod` settles NK
  at DEFINITION time (its `#-3` operands go NK before any caller supplies
  neighbours), so every call site inherits a dead macro.

**Why:** the branch is not mergeable and not resumable as-is, but its
specification work (FOOP-55.md grew 672 -> 3222 lines) is the real asset.

**How to apply:** treat the branch as a design source, not a code source. Port the
semantics (SF/SFF strip budget, UFM, BraneConcatOp, two-phase readiness gates) to
ubca2 as a fresh FOOP; do not attempt to replay or merge the 113 commits.
Related: [[project_ubc_lineage_names]]

````

### `project_ubc_lineage_names.md`

````markdown
---
name: project_ubc_lineage_names
description: Authoritative UBCa/b/c/d code names for Foolish evaluator implementations
metadata:
  type: project
---

FOOP-55.md Appendix A ("The UBC lineage — authoritative code names") fixes these
names. A letter names an *implementation of the Foolish evaluator*, not a version
of the language; two that disagree about a program's meaning means a bug in at
least one.

- **UBCa** — the reference implementation. FIFO sequential draining, depth-first
  descent, greedy dependency resolution. In use.
- **UBCb** — dependency tracking with priority stepping. Attempted for months,
  NOT adopted; its dependency-tracking machinery is expected to be reusable in UBCd.
- **UBCc** — true breadth-first execution (`depth` as a real stepping parameter).
  Proposed. Note: FIFO sequential draining is Foolish *semantics*, not strategy —
  ~185 `get_nyes()` reads and 83 `.value()` calls assume predecessors have settled —
  so UBCc must be built BESIDE UBCa with its own baselines, not inside it.
- **UBCd** — massively distributed message passing. Proposed, worth its own Major.

Note `foolish-ubca2` (FOOP-16) is NOT a new letter — it is UBCa's semantics on
arena-backed storage. Related: [[project_foop55_ubca2_port]]

````

## Index

**A** state · **B** sequencing to Euler-1 · **C** what is lost (one human checkbox: the FOOP-46 instance) ·
**D** human rulings on FOOP-07 · **E** remaining FOOP-07 work E1–E4 · **F** environment · **G** recommendations G1–G9 (undecided; G1 unwritten-FOOP risk and G3 two-stage
landing matter most) · **M** preserved memory.

## Last Updated

**Date**: 2026-12-16
**Updated By**: Claude Code / claude-fable-5-2
**Changes**: Added the status notice at the top: work resumed with FOOP-37 ahead of FOOP-07, and §C's
statement that FOOP-26/46 have no plan files is wrong. Nothing else changed. Created 2026-12-09, ahead of
the environment re-image.
