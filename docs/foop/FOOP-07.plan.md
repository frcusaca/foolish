# FOOP-07.plan — direct-access-search

**2026-12: the environment was re-imaged after this plan was written and before any of it ran. Read
[`2026-12-recovery.md`](../../2026-12-recovery.md) §D–§E first, and re-expand the paths below.**

Spec: [FOOP-07.md](FOOP-07.md) (read it first — this plan assumes it). Written 2026-10-17 against `jia` at
`e9ba3ee5`. The plan branch the spec once referred to (`worktree-agent-a5e87dc31591ca72a`, `2b0aec55`, with
Q1–Q7) does not exist in this repository, so this plan is written fresh from the spec; Q1–Q7 are NOT
recoverable and are not assumed.

**Variables (expanded):** `WORKTREE_ORIGIN_BRANCH=jia`, `WORKTREE_ORIGIN_PATH=/yolo/foolish`,
`WORKTREE_BRANCH_NAME=foop-07-direct-access-search`,
`WORKTREE_FULL_FS_PATH=/yolo/foolish_worktrees/foop-07-direct-access-search`.

**Baseline recorded 2026-10-16:** `cargo test --workspace` on `jia` `e9ba3ee5` is green (133 / 4 / 84 / 62 /
186 / 1 passed, 0 failed, 0 ignored). `foolish-ubca2/einmo_suite` has 183 input cases, and **all 183 have a
`verified/` twin** (human-signed, frozen).

## Standing rules for this plan

- [ ] **Human decision on baselines (2026-10-17), the accepted exception.** The spec predicts broad einmo
      movement, and every case has a `verified/` twin. The human directed: copy every einmo input to a
      `<name>.pre-07.foo` twin and freeze the OLD outputs as `checked`; change the code until the NEW
      outputs are right (the old-behaviour twins are then expected to FAIL wherever behaviour moved);
      the human signs files that show both old and new outputs; and the `.pre-07.foo` inputs and their
      artifacts are deleted as the FINAL step. **Accepted exception: between Phase 3 and Phase 5,
      `einmo_gate_checked` is EXPECTED to fail on the cases (originals and `.pre-07` twins) that Phase 4
      lists by name as moved. Every OTHER test, gate and quality bar stays in force unchanged**: unit tests
      are green at every phase boundary, a case NOT on Phase 4's moved list that diverges is a regression I
      introduced (fix the code), and no `verified/` artifact is edited by an agent.
- [ ] **The Verified gate is part of the exception, by construction.** `einmo_gate_verified`
      (`foolish-ubca2/src/einmo_gates.rs`) requires `output == checked == verified` for EVERY input. The
      183 `.pre-07` twins and the `foop/07/*` cases have no `verified/` twin until the human signs them, and
      moved originals diverge from theirs. So from the first new case (Phase 1) until the human signs
      (Phase 4), `einmo_gate_verified` is EXPECTED red, and `cargo test --workspace` with it. In those phases
      "all tests pass" means: every test EXCEPT `einmo_gate_verified` passes, and `einmo_gate_checked` and
      `einmo_gate_output` pass (Phase 1–2) or fail only on Phase 4's named list (Phase 3). **NEVER add
      `#[ignore]` to `einmo_gate_verified`** — if it is red for any reason other than the above, STOP.
      Probe this at the start of Phase 1 (add ONE twin, run the gate, record the exact failure text) so the
      plan rests on observed behaviour, not on this reading of the code.
- [ ] **FOOP-46 runs concurrently in another instance** (FOOP-07 is scheduled BEFORE it; FOOP-46 §"Dependencies"
      says FOOP-26 first, so expect 46 to touch `BraneConcatOp`, `search_dispatch.rs` operand handling and the
      sequencer's concatenation rendering). At the start of every phase and before every commit: run
      `git log --oneline e9ba3ee5..jia`, `git branch -a`, `git worktree list`; read any change on `jia` or on
      46's branch to `foolish-ubca2/src/fvm_storage/*.rs` or `sequencer.rs`. Do NOT edit FOOP-46's files. Keep
      edits to shared files minimal and in the settle sites the spec names. Merge `jia` into the worktree
      whenever it moves. If 46's branch changes how a concatenation operand reads a search result, STOP and
      tell the human (the FOOP-07 → FOOP-46 ordering exists exactly for this).
- [ ] Rust rules: `rust_instructions.md` read this session (Rule zero — `direct_access` is queried through a
      method on the owner, not matched from outside; no `_` catch-all when matching `FirSpec`; no
      `.unwrap()`); gates `cargo fmt`, `cargo clippy -D warnings` (known pre-existing `foolish-core` clippy
      debt is not mine), tests. Width 108.

## Phase 0 — Decisions and begin (origin directory, human gates)

- [ ] Resolve the spec's three Open Questions, recording each answer in FOOP-07.md and emptying §Open Questions:
  - [x] Annotation wording for Direct-Access-exhausted (§4.3): approved by the human 2026-10-17 — `.`:
        `!! NK: <name> is not in <anchor>`; `#N`/`^`/`$`: `!! NK: no statement at index <N> in <anchor>`;
        anchor NK: `!! NK: due to NK anchor.`
        (2026-10-17 15:45)
  - [x] Constanic non-brane anchor: the human ruled 2026-10-17 *"4.x is NK of course"* — a CONSTANT/INDEPENDENT
        non-brane anchor settles NK (`<value> is not a brane`); only an ECONSTANIC/WOCONSTANIC anchor yields
        WOCONSTANIC. Recorded in FOOP-07.md §4.2. Phase 3b is written to this.
        (2026-10-17 15:45)
  - [ ] Whether `&`-contexted forms inherit their base operator's group in every case (spec §4.1 assumes
        yes). Verified by a test per operator in Phase 2, not by assertion here.
  - [ ] Whether any existing einmo case depends on an anchored name-miss being NK in a way that is a design
        conflict rather than a baseline to re-review. Answered by Phase 4's moved-case list.
- [ ] Human sets spec `status: Final`, then `Implementing`; check `begun: [x]` in FOOP-07.md's frontmatter.
- [ ] Begin work: commit FOOP-07.md and FOOP-07.plan.md to `jia` stating work has commenced.
- [ ] Create worktree at /yolo/foolish_worktrees/foop-07-direct-access-search with branch `foop-07-direct-access-search`
      (`git worktree add -b foop-07-direct-access-search /yolo/foolish_worktrees/foop-07-direct-access-search`).
      ALL later work, including edits to the spec and this plan, happens ONLY there.
- [ ] Run all tests — old and new — and make sure they all pass correctly. (Baseline in the worktree.)

## Phase 1 — Freeze the old behaviour as `.pre-07` twins (mechanical)

Facts (verify, don't re-derive): suite is `foolish-ubca2/einmo_suite` (separator `①`, `checked` passphrase
`foolish-ubca2-suite2` — do not change it; `output` uses the empty computer key; `verified` is unconfigured).
183 `.foo` inputs under `input/{foop,misc,regression}`. The gate walks every `.foo`.

Command forms (verify, don't re-derive; README.md §"Running specific tests" is the authority). Build first:
`cargo build -p foolish-cli -p einmo`. Re-evaluate: `einmo evaluate foolish-ubca2/einmo_suite --command
"sh -c './target/debug/foolish-cli run /dev/stdin | head -c -1'" [--filter <substring>]`. Compare:
`einmo compare output checked foolish-ubca2/einmo_suite <case>.foo.einmo`. List:
`einmo list foolish-ubca2/einmo_suite --differing`. Caveat from README: if `$CARGO_TARGET_DIR` is set, the
literal `./target/debug/foolish-cli` silently produces EMPTY output that `evaluate` accepts — check the
binary exists at that path before trusting a run, and STOP if outputs are empty. `einmo evaluate` rewrites
changed outputs with einmo's default `①` framing; do not commit that churn
(`git checkout -- foolish-ubca2/einmo_suite/output/` restores gate-written framing).

- [ ] Establish relevant tests for this phase. Use [these instructions](../../README.md#running-specific-tests)
      to run einmo tests: every case; unit tests: all of `foolish-ubca2`. Nothing in this phase changes code.
- [ ] Confirm `einmo_gate_checked` is green on the unmodified worktree.
- [ ] Probe: copy ONE input (`input/misc/<any>.foo` → `<any>.pre-07.foo`), run `einmo_gate_output`, `einmo_gate_checked`,
      `einmo_gate_verified`; record which are red and the failure text here, then remove the probe copy.
      STOP and report if `einmo_gate_checked` or `_output` is red, or `_verified` is red for any reason that
      is not 'no verified twin for the new case'.
- [ ] For each of the 183 inputs `input/<d>/<n>.foo`, copy to `input/<d>/<n>.pre-07.foo` (byte-identical;
      scripted, keep the script in the scratchpad, not the repo).
- [ ] Evaluate with the OLD code (still unmodified) so `output/` holds old outputs for the twins.
- [ ] For every twin, confirm its OUTPUT section is byte-identical to the original's `checked` OUTPUT section.
      STOP condition: any difference means the copy or the evaluator drifted — report, do not promote.
- [ ] Review and promote `output` → `checked` for the 183 `*.pre-07` cases. These are frozen records of what
      `jia` `e9ba3ee5` did, justified by byte-equality with the human-reviewed original baselines, not by new
      reading. The promotion is written down as such in the commit message. Cases are enumerated by the
      script's list (one line each), not by "all the rest".
  - [ ] Confirm no `*.pre-07` case has a `verified/` twin (there is none: they are new).
  - [ ] Re-run `cargo test -p foolish-ubca2 --lib -- einmo_gate_checked einmo_gate_output` — must exit 0 with 366 cases.
- [ ] Commit ("Major: Direct Access Search (FOOP-07), Phase: 1 pre-07 twins frozen").
- [ ] Run all tests — old and new — and make sure they all pass correctly. (Exception: `einmo_gate_verified`
      red for 'no verified twin' only, per the standing rule. Every other test green.)

## Phase 2 — Tests first (judgment: expected values come from the spec, not the evaluator)

- [ ] Establish relevant tests for this phase. Use [these instructions](../../README.md#running-specific-tests)
      to run einmo tests: foop/07/direct_access_miss, foop/07/search_miss, foop/07/nk_anchor,
      foop/07/unresolved_anchor, foop/07/recoordination, foop/07/dot_roundtrip; run unit tests:
      foolish_ubca2 `search_fir_anchored_miss_settles_nk`, `search_fir_unanchored_miss_settles_econstanic`,
      `compiler_dot_search_is_anchored_with_an_anchor_child`, plus the new FOOP-07 tests below.
Template facts (verify, don't re-derive). Direct-FIR style, copy `search_fir_anchored_miss_settles_nk`
(`fvm_storage/tests.rs` ~1552): `FVMStorage::test_root_brane(&[])`; `root.create_child(&mut storage,
FirSpec::Search { pattern, anchored, forward, is_value_search, contexted })` (plus the new `direct_access`);
give the search an anchor child with `search.create_child(&mut storage, FirSpec::Brane { characterizations:
Characterizations::default() })` and a statement via `make_named_statement(&mut storage, brane, "x", 0, 1)`;
step with `for _ in 0..30 { if storage.get_nyes(search).is_constanic() { break; } search.step(&mut storage); }`;
assert `storage.get_nyes(search)`. Compiler style, copy `compiler_dot_search_is_anchored_with_an_anchor_child`
(~1943): `compile(&mut storage, "{a = {x=1;}; y = a.x;}")`, `storage.foolish_children(root)[1]`, then its
`[0]` is the search. End-to-end style: `evaluated_program("{…}")` + `Ubca2Sequencer::format(&storage, program,
SequenceMode::Foolish)` as in `sequencer.rs` tests (~1400). Prefer end-to-end programs for the NK-anchor,
WOCONSTANIC and recoordination rows (they need real stepping), direct-FIR for the pure settle-table rows.

- [ ] Unit tests in `foolish-ubca2/src/fvm_storage/tests.rs` (follow the nearest existing search-settle test),
      each asserting spec §4.2 and each written to FAIL on current `jia` where behaviour changes:
  - [ ] each Direct Access operator exhausted on a resolved brane → NK: `.`, `#N`, `^`, `$`, `&#`, `&^`, `&$`.
  - [ ] each Search operator exhausted on a resolved brane → ECONSTANIC: `?`, `~`, `?=`, `~=`, `&?`, `&~`,
        `&?=`, `&~=`.
  - [ ] each operator against an NK anchor → NK with the NK-anchor reason.
  - [ ] each operator against a constantew non-brane anchor (`{hit = 4.x;}`, `{hit = 4#0;}`) → NK, reason `4 is not a brane`.
  - [ ] each operator against a not-yet-brane anchor (ECONSTANIC or WOCONSTANIC) → WOCONSTANIC
        (spec §3 rows 1–2: `{hit = nothere.x;}`, `{hit = later.x; later = {x=42};}`).
  - [ ] `NkStop` keeps NK.
  - [ ] `compiler`: `Astn::DotSearch` builds `direct_access: true`; `?` builds `direct_access: false`
        (spec §4.4 step 1; this fixes FOOP-07 §2's "byte-identical FIR").
  - [ ] NYES-progression test for the changed `FirSpec::Search` outcomes, following the nearest existing
        `FirSpec` NYES test in `fvm_storage/tests.rs` (AGENTS.md "NYES transition tests" requirement).
- [ ] Hand-write the EXPECTED einmo outputs for `input/foop/07/*.foo` (names above) in a notes file in the
      scratchpad BEFORE running anything, per spec §Test Plan; every statement named for what it asserts
      (`hit` / `miss` / `waiting`). Judgment — larger model. Never delegated.
- [ ] Write the `input/foop/07/*.foo` inputs using the Unicode operator forms; comments follow AGENTS.md
      "Comment style in Foolish einmo inputs".
- [ ] Confirm each new unit test fails for the stated reason on unmodified code (red for the right reason).
- [ ] Run all tests — old and new — and make sure they all pass correctly. (Expected here: ONLY the new
      FOOP-07 tests are red; every pre-existing test green, except `einmo_gate_verified` for 'no verified twin'. Anything else red is a defect in a new test.)

## Phase 3 — Implementation (execution; smaller model OK for 3a/3c, judgment for 3b)

Facts (verify, don't re-derive): `FirSpec::Search { pattern, anchored, forward, is_value_search, contexted }`
and `FirSpec::Index { offset, anchored, contexted }` are in `foolish-ubca2/src/fvm_storage.rs` (~line 319);
`Astn::DotSearch` is lowered in `fvm_storage/compiler.rs` (~line 282); the name-search settle is
`search_dispatch.rs::name_search_step` (~558–645), the value-search settle is `value_search_step` (~720–850,
`let settle = if anchored {…}` at ~845), and the Index settle is in `fvm_storage.rs` `FirSpec::Index` arm
(~1245–1400, including the contexted `None` arm that sets NK when the anchor is constanic). The
sequencer text `anchored search found no match` is in `sequencer.rs` (~1175) and the debug dump is ~255.

### 3a — `direct_access` marker
- [ ] Establish relevant tests for this sub-section: the Phase 2 unit tests for the compiler and the
      `FirSpec` NYES test; `cargo test -p foolish-ubca2 --lib -- compiler_ search_fir`.
- [ ] Add `direct_access: bool` to `FirSpec::Search` (an accessor `FirSpec::is_direct_access()` or a method on
      the owner: `Index` is direct access by definition). Set it in `Astn::DotSearch`'s arm only.
- [ ] Update every `FirSpec::Search { .. }` literal and exhaustive match (tests.rs, sequencer.rs debug dump).
- [ ] Run all tests — old and new — and make sure they all pass correctly. (Rendering-only einmo movement is
      not expected from 3a alone: no behaviour has changed.)

### 3b — The settle rule (§4.2)

Facts, read from `jia` `e9ba3ee5` (verify, don't re-derive). In `foolish-ubca2/src/fvm_storage/search_dispatch.rs`:

| Site | Where | Today | Under this FOOP |
|---|---|---|---|
| S1 | `name_search_step`, `Braning`, `contexted && anchored`, `None =>` (~line 616) | `Nk` | contexted miss: by group (Direct Access `&#`… → NK; `&?`/`&~` → ECONSTANIC). **First read `contexted_search_from_anchor` (~501): does `None` also mean "anchor has no position yet"? If it can, that case is WOCONSTANIC.** |
| S2 | `name_search_step`, `Braning`, `anchored`, the `Nk \| unsteppable \| !is_brane_like` guard (~621–626) | all three → `Nk` | anchor NK or unsteppable → NK (reason: NK anchor); anchor not brane-like → constantew (CONSTANT/INDEPENDENT) → NK `<value> is not a brane`; ECONSTANIC/WOCONSTANIC → WOCONSTANIC |
| S3 | same arm, `_ =>` after `contextful_search_scan_no_body_check` (~637) | `Nk` for BOTH `Miss` and `NkStop` | `NkStop` → NK; `Miss` → by group |
| S4 | `value_search_step`, `Braning`, `contexted && anchored`, `None` with constanic anchor (~796) | `Miss` → S6 | unchanged route into S6; anchor not constanic still `return`s (still waiting) |
| S5 | same fn, `anchored`, `!is_brane_like` (~812) | `Miss` → S6 → `Nk` | same decision as S2 |
| S6 | same fn, `ScanOutcome::Miss` (~845) `if anchored { Nk } else { Econstanic }` | by anchoring | by group: value searches are ALWAYS Searches → `Econstanic` for a resolved-brane miss |
| S7 | `value_search_step`, `Embryonic`, `Miss` with `anchored` (~768) | falls through to `Braning` | unchanged |
| S8 | `fvm_storage.rs`, `FirSpec::Index` arm, contexted `None =>` (~1335) and the `!is_brane_like` block (~1362–1395) | `Nk` ("4 is not a brane" already named) | Index is Direct Access: exhausted → NK (unchanged); anchor-not-yet-brane → same decision as S2 |

Unanchored sites (`ab_search_with_engine … None => Econstanic`, `!anchored` arms) already settle ECONSTANIC and
are NOT touched.

Design (one owner for the rule, so it is not pasted at eight sites; Rule zero):

```rust
/// Why a search produced no result (FOOP-07 §4.2).
enum MissCause {
    /// The anchor is NK / a halted brane: nothing was searched.
    AnchorRefused,
    /// The anchor is ECONSTANIC/WOCONSTANIC: it may yet become a brane, so nothing was proven absent.
    AnchorWaiting,
    /// The anchor is constantew (CONSTANT/INDEPENDENT) but not a brane (`4.x`): it never will be. NK.
    AnchorNotBrane,
    /// The anchor resolved to a brane and the scan ran to exhaustion.
    ScanExhausted,
}

impl FirSpec {
    /// `true` for `Index` (always) and for a `Search` built from `.`; `false` for every other kind.
    /// Enumerate the other `FirSpec` variants explicitly — no `_ =>` arm (rust_instructions.md §3).
    fn is_direct_access(&self) -> bool { /* ... */ }
}

impl FVMStorage {
    /// The one place §4.2's table lives. Sets `ptr`'s NYES; does not touch its children.
    fn settle_search_miss(&mut self, ptr: FirPointer, cause: MissCause) {
        let nyes = match cause {
            MissCause::AnchorRefused | MissCause::AnchorNotBrane => Nyes::Nk,
            MissCause::AnchorWaiting => Nyes::Woconstanic,
            MissCause::ScanExhausted if self.get(ptr).is_direct_access() => Nyes::Nk,
            MissCause::ScanExhausted => Nyes::Econstanic,
        };
        self.with_mut(ptr, |fir| fir.set_nyes(nyes));
    }
}
```

(Names are suggestions; keep the four-cause shape. Where it lives follows the neighbouring settle helpers in
`search_dispatch.rs`; `settle_search_miss` stays private/`pub(super)`.)

Stop conditions — STOP and report to the human, do not push on:
- applying the rule changes a `ScanOutcome::NkStop` result away from NK;
- an UNANCHORED search settles anything but ECONSTANIC on a miss;
- spec §3 row 2 (`{hit = later.x; later = {x=42};}`) does not gain a value after the rule is in. Trace it with
  the `foolish-debugging` skill first (is `Woconstanic` revived by recoordination for a `Search`? that is the
  assumption the spec makes and nobody has verified);
- a `Woconstanic` search is left un-stepped forever and a program that used to terminate now hits the step
  limit (`NK(ITERATION-EXCEEDED)`);
- the number of moved einmo cases is far larger than Phase 4 can review one by one — report the count.

- [ ] Establish relevant tests for this sub-section: the Phase 2 settle unit tests, `foop/07/direct_access_miss`,
      `foop/07/search_miss`, `foop/07/nk_anchor`, `foop/07/unresolved_anchor`, `foop/07/recoordination`.
- [ ] Add `MissCause` and `settle_search_miss` (and `FirSpec::is_direct_access`); unit-test `settle_search_miss`
      directly for all 4 causes × {direct-access, search} before wiring sites.
- [ ] Wire sites S1–S3 (name search). Run the subset.
- [ ] Wire sites S4–S6 (value search). Run the subset.
- [ ] Wire site S8 (Index). Run the subset.
- [ ] Record, in the commit message, which site each moved einmo case went through (use the Phase 4 list).
- [ ] Run all tests — old and new — and make sure they all pass correctly. (Unit tests green. Einmo: red
      only on cases Phase 4 will list; record the list.)

### 3c — Rendering (§4.3)
- [ ] Establish relevant tests for this sub-section: `sequencer::tests` rendering tests, `foop/07/dot_roundtrip`,
      `einmo_corpus_wide_foolish_rendering_parses`, `foolish_rendering_round_trips_constanic_programs`.
- [ ] Render `.` as `.` (a `direct_access` search with a plain name pattern), with the parser round-trip test
      from FOOP-27's B1 in mind: the rendered text re-parses to the same FIR.
- [ ] Replace the two generic NK annotations with the three reasons of §4.3 (wording from Phase 0).
- [ ] Update the two existing `sequencer.rs` tests that pin `anchored search found no match`
      (~1413, ~1431) — their expectation changes by the spec, which is reviewed, not by "it printed this".
- [ ] Run all tests — old and new — and make sure they all pass correctly.
- [ ] Commit per sub-section.

## Phase 4 — Moved baselines: review with the human (judgment; never delegated)

- [ ] Establish relevant tests for this phase. Use [these instructions](../../README.md#running-specific-tests)
      to run einmo tests: `einmo list foolish-ubca2/einmo_suite --differing` on the whole suite.
- [ ] Re-evaluate the whole suite; produce the list of cases whose OUTPUT differs from `checked`, split into
      originals and `*.pre-07` twins. Expectation: for every moved original, its twin ALSO differs from its
      `checked` (the twin froze the old behaviour). A twin that does NOT differ while its original does is a
      contradiction — investigate before anything else.
- [ ] Classify each moved original by name (no bulk): **R** render-only (`.` now renders `.`; annotation
      wording), **S** semantic (NK → ECONSTANIC/WOCONSTANIC, or a value now reached), **X** unexplained.
      Any **X** is a blocking doubt: trace it with the `foolish-debugging` skill; do not promote.
- [ ] For every **S** case, answer in writing: which §4.2 row moved it, and does a Foolisher reading only the
      spec predict the new result? Step-count changes are part of the output contract; explain each.
- [ ] Prepare the human review set: for each moved case, a side-by-side of `.pre-07` (old) and new OUTPUT.
- [ ] Report ALL accumulated doubts in ONE statement — or record "no doubts". STOP for the human.
- [ ] STOP! STOP!! STOP!!! ASK HUMAN to review the side-by-side and sign. UNDER NO CIRCUMSTANCES will Agent
      continue past this point automatically. The human signs the new files (carrying both old and new
      outputs) with their own key; an agent never writes or edits `verified/`.
  - [ ] Present `cd /yolo/foolish_worktrees/foop-07-direct-access-search` and the moved-case list, PTAL.
- [ ] Review and promote `output` → `checked` for FOOP-07's own cases, one sub-task per case:
  - [ ] Confirm the rest of the suite is green except the human-approved moved list above
  - [ ] Confirm no case below has a `verified/` twin (new cases: none)
  - [ ] Re-read FOOP-07.md §Specification and README.md §"The Unknown" for every NK result
  - [ ] Review `foop/07/direct_access_miss` — every OUTPUT statement justified
  - [ ] Review `foop/07/search_miss` — every OUTPUT statement justified
  - [ ] Review `foop/07/nk_anchor` — every OUTPUT statement justified
  - [ ] Review `foop/07/unresolved_anchor` — every OUTPUT statement justified
  - [ ] Review `foop/07/recoordination` — every OUTPUT statement justified
  - [ ] Review `foop/07/dot_roundtrip` — every OUTPUT statement justified
  - [ ] Compare each against the hand-written expectation from Phase 2; a mismatch is a bug or a wrong
        expectation, resolved before promoting
  - [ ] Write the per-case justification into the commit message
  - [ ] Report all doubts in ONE statement or record "no doubts"
  - [ ] Run `einmo promote output to checked foolish-ubca2/einmo_suite` ONLY for `foop/07/*`
- [ ] The moved ORIGINAL cases are promoted `output` → `checked` only after the human's sign-off above, one
      named case at a time; any case with a `verified/` twin is the human's to promote with their key.
- [ ] Run all tests — old and new — and make sure they all pass correctly. (The `*.pre-07` twins are still
      present and EXPECTED to fail where behaviour moved until the next phase deletes them.)

## Phase 5 — Documentation, comprehensive test, clean-up, merge

- [ ] Establish relevant tests for this phase: `foop/07/comprehensive`; unit: all of `foolish-ubca2`.
- [ ] Documentation (each `*.md` edited gets its "## Last Updated" REPLACED, not appended): AGENTS.md
      §"NK vs ECONSTANIC miss outcomes" and the Searches table (`.` is no longer "an alias for `?`";
      `^`/`$` rows), README.md §"The Unknown", `docs/foop/INDEX.md` Track 6, FOOP-07.md (status, Last Updated).
      Do not edit FOOP-46's or FOOP-26's files; send any consequence for them to the human.
- [ ] Write and verify `foolish-ubca2/einmo_suite/input/foop/07/comprehensive.foo` (every operator × every
      anchor state, nested branes, contexted chains `a.b &?x`, recoordination), reviewed per the gate.
  - [ ] Review and promote `foop/07/comprehensive` — every OUTPUT statement justified, then promote.
- [ ] **Final clean-up (human's order): delete every `*.pre-07.foo` input and its `output/`, `checked/`
      artifacts.** Confirm none has a `verified/` file; confirm exactly 183 originals + `foop/07/*` remain.
- [ ] Run all tests — old and new — and make sure they all pass correctly. (`einmo_gate_checked` green with
      no exception left.) `cargo fmt --check`; `cargo clippy --workspace -- -D warnings` shows nothing new.
- [ ] Verify all work is complete in /yolo/foolish_worktrees/foop-07-direct-access-search and committed to
      `foop-07-direct-access-search`.
- [ ] Merge `foop-07-direct-access-search` to `jia`
  - [ ] Merge `jia` into the worktree first; re-check FOOP-46's merge status and its settle-site edits.
  - [ ] Detected complex merge situation requiring additional work (check only if true)
  - [ ] Repair ALL tests in `jia` in /yolo/foolish
  - [ ] STOP! STOP!! STOP!!! ASK HUMAN to check this box before continuing. UNDER NO CIRCUMSTANCES will Agent
        continue past this point automatically!!
    - [ ] Present the human with `cd /yolo/foolish_worktrees/foop-07-direct-access-search` and ask them to
          review snapshots BEFORE checking the parent checkbox. Tell the human to have the FOOP-46 instance
          merge `jia` after FOOP-07 lands.
  - [ ] Cleanup /yolo/foolish_worktrees/foop-07-direct-access-search
    - [ ] Check that .plan.md has all but Cleanup checkboxes completed
    - [ ] Remove /yolo/foolish_worktrees/foop-07-direct-access-search
    - [ ] This is the last sub-task checkbox to be checked in this block

## Last Updated

**Date**: 2026-10-17
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created the FOOP-07 plan from the spec (the original plan branch is not in this repository).
Encodes the human's 2026-10-17 baseline strategy (`.pre-07` twins frozen as `checked`, expected-failing
gate between Phases 3–5, human-signed old/new review, twins deleted last) and a standing coordination
rule for the concurrent FOOP-46 instance.
