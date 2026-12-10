# FOOP-46 plan — phased BraneConcatOp

**Draft execution plan.** Read [FOOP-46.md](FOOP-46.md) and FOOP-26 §4 before any checkbox.
This plan implements the runtime rewrite; FOOP-26 owns the language contract and compiler
ergonomics. FOOP-07's Search/Direct Access rule must be merged before code begins. The first
phase resolves the remaining design choices; a coding agent must not guess their answers.

## Fixed target and boundaries

- Gathering has unmerged `foolish_children`, no joined brane, and no searchable statements of
  its own. A constituent's IB miss continues by ordinary parent fallback.
- Joined has exactly one brane in `ubc_children`, **including an empty join**. Its revived
  statements are searched and stepped by brane code; their line numbers are global within it.
- `BraneConcatOp` itself answers no brane-like query. `value()` exposes its joined brane once
  constanic. `provenance` and `rendering_aid` stay on the operator.
- `?`/`~` exhaustion under FOOP-07 is `ECONSTANIC` and holds a join; Direct Access exhaustion
  against a resolved brane is NK and takes the type-error path. An unresolved anchor waits.
- No `verified/` artifact is edited or signed by an agent. Never ignore a Verified-tier gate.
  A foreign checked-baseline divergence is a code regression, not a promotion candidate.

**Expectation anchors for Phase 1 tests (verify against the final Phase 0 ruling):**

| Case | Required observation |
|---|---|
| `joined_cross_constituent_search` | `{t={y=2;}; a={x=1;} t; b=a?y; b;}` gives `b=2`; the joined lines share one home brane. |
| `nested_gathering_chain` | `{huh={z=9}; a={a=1}{b=2}({c=3}huh{d=4}){e=5}; a;}` yields `a={a=1; b=2; c=3; z=9; d=4; e=5}`. |
| `sibling_shadow_parent_wins` | With parent `huh={z=9}` and inner sibling `huh={z=7}`, the bare `huh` contributes `z=9`; the sibling's own statement is still present. Confirm Phase 0 accepts this rule. |
| `flat_unresolved_waits` | A missing bare constituent remains `ECONSTANIC`; the concatenation stays `WOCONSTANIC` and retains all constituents. |
| `nested_unresolved_waits` | The same missing constituent in an inner concatenation keeps **both** inner and outer joins pending; no later constituent disappears. |
| `empty_join` | The joined value is one brane with zero statements in `ubc_children`, so `.value()` and rendering both see `{}`. |

**Current layout to verify, not re-derive:** `FirSpec`, `ArenaScope`, `fir_op_step`, and
`FirCursor` live in `foolish-ubca2/src/fvm_storage.rs`; compiler rules in
`src/fvm_storage/compiler.rs`; `populate_concat_helpers` in
`src/fvm_storage/search_dispatch.rs`; scan logic in `src/fvm_storage/search_engine.rs`;
Foolish rendering in `src/sequencer.rs`; arena tests in `src/fvm_storage/tests.rs`. FOOP-96
split these modules, so old line numbers in the spec are historical. The surviving suite is
`foolish-ubca2/einmo_suite`; read its `einmo.toml` before adding inputs.

**Quality baseline measured 2026-10-17:** `cargo clippy --workspace --all-targets -- -D
warnings` fails before this FOOP on four `clippy::iter_next_slice` findings in
`foolish-core/src/sequencer.rs` (lines 179, 521, 546, 725). Do not mistake these for a new
FOOP-46 regression or quietly waive the final gate. Phase 0 must record whether an upstream
fix landed; if not, arrange a separately reviewed prerequisite repair before coding.
`RUSTC_WRAPPER= cargo test --workspace -- --test-threads=1` passed **470 / 0 / 0** on the
unchanged source tree; `cargo fmt --all --check` passed. The empty wrapper bypassed sandboxed
`sccache`, which otherwise returned `Operation not permitted`.

**Worktree:** branch `foop-46-brane-concat-op`, path
`/yolo/foolish/../foolish_worktrees/foop-46-brane-concat-op`, origin `jia` at
`/yolo/foolish`. These are fixed names throughout this plan.

## Phase 0 — settle the design and baseline (larger model)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for einmo cases `misc/concatenation_of_empty_branes`,
      `misc/concatenation_with_unresolved_search`, `misc/search_through_concatenation`,
      `misc/concat_sf_f_more`, `foop/65/tail_concat_basic`; and unit tests
      `fvm_storage::tests::concatenation_of_two_branes_joins_their_statements`,
      `fvm_storage::tests::concatenation_of_settled_branes_is_join_ready`,
      `sequencer::tests::foolish_concat_rendering_aid_restores_only_source_written_markers`.
- [ ] Confirm FOOP-07 is merged into `jia`, and re-read its final §4.1–§4.3. Record any changed
      miss outcomes or contexted-search ruling in FOOP-46.md before proceeding.
- [ ] Confirm `cargo test --workspace` and the checked and verified einmo gates pass on `jia`.
      Record pass counts and toolchain details here. If any test fails, stop before worktree/code.
- [ ] Recheck the four pre-existing `foolish-core` clippy findings above. If they remain,
      arrange a separately reviewed prerequisite repair and re-run the workspace `-D warnings`
      gate before Phase 1. Do not expand this runtime rewrite into an unreviewed core cleanup.
- [ ] Resolve §3 shadowing: parent binding versus sibling binding during Gathering. Write the
      expected line-by-line outcome for `gathering_parent_fallthrough`,
      `nested_gathering_chain`, and `sibling_shadow_parent_wins` from the spec; settle the
      human-facing rule in FOOP-46.md. Do not promote measured output as its own rationale.
- [ ] Resolve §4's helper shape: try a real `FirSpec::Brane` first; decide whether deleting
      `ConcatHelper` loses information needed by FIR inspection or Foolish rendering. Record
      the decision and the exact affected match arms in FOOP-46.md. In either shape, preserve
      the one-brane result for zero statements.
- [ ] Inventory every current `stmt_count().unwrap_or(0)` reachable from concatenation.
      Record its file, caller, whether `None` means pending, and the intended replacement or
      proof that zero is valid. This table is the fixed target for the smaller agent's audit.
- [ ] Resolve contexted searches by predicting and specifying the outcome for one contexted
      Search and one contexted Direct Access against Gathering and Joined concatenations.
      If FOOP-07 leaves the result open, stop for a human decision before implementation.
- [ ] Set the cross-FOOP landing order with FOOP-26 in `INDEX.md` and both specs. If FOOP-26
      lands first, rebase the test expectations on its merged contract; if FOOP-46 lands first,
      implement against FOOP-26 §4 while leaving its mark/UFM work for that FOOP. Do not run
      concurrent edits in the same files without an agreed merge owner.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 1 — behavior tests first, then the operator (expectations: larger model; code: smaller agent)

### 1A — begin and write the behavior tests

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for existing einmo cases `misc/concatenation_of_empty_branes`,
      `misc/concatenation_with_unresolved_search`, `foop/13/concat_brane_nested_shadowed_resolution`,
      `foop/86/unsteppable_concat_merge`, and new `foop/46/gathering_parent_fallthrough`,
      `foop/46/joined_cross_constituent_search`, `foop/46/nested_gathering_chain`,
      `foop/46/sibling_shadow_parent_wins`, `foop/46/flat_unresolved_waits`,
      `foop/46/nested_unresolved_waits`, `foop/46/empty_join`,
      `foop/46/search_vs_direct_access`, `foop/46/contexted_search_phases`,
      `foop/46/marker_and_tail_provenance`; run unit tests
      `fvm_storage::tests::concatenation_of_two_branes_joins_their_statements` and
      `fvm_storage::tests::concatenation_merge_halts_only_on_a_conflicting_null_const`.
- [ ] Mark `begun: [x]` in FOOP-46.md and commit the start on `jia`. Create worktree
      `/yolo/foolish/../foolish_worktrees/foop-46-brane-concat-op` from `jia` with branch
      `foop-46-brane-concat-op`. From here, edit the spec, plan, code, and tests only there.
- [ ] Read `rust_instructions.md`, `README.md` §Running specific tests, and
      `foolish-ubca2/einmo_suite/einmo.toml` in the worktree.
- [ ] Add the ten named `foop/46/` input cases above. State expected NYES and every output
      value in test comments or this plan **before** running the evaluator. The nested
      unresolved case must fail on the old implementation; the flat case is its control.
- [ ] Add unit tests in `fvm_storage/tests.rs` for: Gathering `stmt_count() == None` and
      `stmt_at(0) == None`; one empty joined brane; Joined global line numbering; one
      cross-constituent IB find; a pending operand preventing population; an NK operand
      recording its offending index; the `helpers_populated` transition occurring once; and
      the two contexted-search expectations settled in Phase 0.
      Inspect the FIR state directly, rather than only asserting rendered strings.
- [ ] Run the small subset and record which new tests fail before runtime changes. A test
      unexpectedly passing needs an explanation; a foreign regression blocks implementation.
- [ ] Record the deliberately failing new tests as the red checkpoint, without changing
      any checked baseline. Continue to 1B; Phase 1 is complete only after its final gate.

### 1B — build the operator (smaller coding agent, fixed target)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for einmo cases `foop/46/flat_unresolved_waits`, `foop/46/nested_unresolved_waits`,
      `foop/46/empty_join`, `misc/concatenation_of_empty_branes`, and unit tests
      `fvm_storage::tests::concatenation_of_settled_branes_is_join_ready`,
      `fvm_storage::tests::concatenation_of_two_branes_joins_their_statements` plus the new
      Gathering/Joined tests from 1A.
- [ ] Rename the operator kind and update compiler construction and exhaustive `FirSpec`
      matches. Carry `ConcatProvenance` and `ConcatRenderingAid` without changing stored
      element order or aid indices. Keep the operator separate from its brane value.
- [ ] Make readiness inspect the full search-result chain. Any `ECONSTANIC` hop waits;
      a conclusive brane can join; a constantew non-brane, including NK, takes the type-error
      path. Never turn an unknown `stmt_count()` into zero for readiness.
- [ ] Replace `populate_concat_helpers` with a one-brane population step, preserving orphan
      parentage, `revive_constanic` line renumbering, null-const handling, and one-time
      population. Create the empty brane for a zero-statement join. Delete `ConcatHelper` only
      if Phase 0 selected that shape; remove all stale arms and tests for the deleted tag.
- [ ] Make operator `stmt_count`/`stmt_at`/`is_brane_like` unknown on itself; callers that need
      statements must ask its constanic `.value()`. Audit every `stmt_count().unwrap_or(0)`
      reached by concatenation, especially in `search_engine.rs` and `search_dispatch.rs`.
      A default zero is allowed only where empty is proved, not where the shape is pending.
- [ ] Run the 1B subset after each increment. Stop if the nested pending operand is
      flattened, a child disappears, a joined brane has the wrong parent/line index, or a
      foreign checked baseline diverges.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 2 — phased search and rendering (smaller coding agent after Phase 0 rulings)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for `foop/46/gathering_parent_fallthrough`, `foop/46/joined_cross_constituent_search`,
      `foop/46/nested_gathering_chain`, `foop/46/sibling_shadow_parent_wins`,
      `foop/46/search_vs_direct_access`, `foop/46/contexted_search_phases`,
      `foop/46/marker_and_tail_provenance`,
      `misc/search_through_concatenation`, `misc/concat_sf_f_more`,
      `foop/65/tail_concat_chain`; and unit tests
      `fvm_storage::tests::search_fir_ib_search_finds_earlier_statement_in_same_brane`,
      `sequencer::tests::foolish_unmerged_concatenation_separates_its_elements`,
      `sequencer::tests::foolish_concat_rendering_aid_restores_only_source_written_markers`.
- [ ] Confirm a constituent search sees no Gathering statements and follows ordinary IB/AB
      fallback through nested Gathering operators. Confirm searches in revived statements see
      the Joined brane and cross constituent boundaries. Keep search-engine behavior generic;
      do not add a concatenation-specific fallback if the unknown-count contract suffices.
- [ ] Preserve unmerged source spelling, SF/SFF aid indices, and tail-concatenation reversal;
      merged output renders the joined brane. Add a unit regression for the deferred
      `aa=f`/`d=f` unmerged case from FOOP-46 §Test Plan 8, using recorded conclusive results.
- [ ] Implement the Phase 0 contexted-search ruling and its tests. If the result differs from
      the recorded expectation, stop for design review; do not relabel the test after output.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 3 — substantial integration test phase (larger model writes expectations)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for all `foop/46/` cases plus `foop/13/concat_brane_test_basic`,
      `foop/65/tail_concat_system_ops`, `foop/86/unsteppable_concat_merge`,
      `misc/concatenation_with_search_result`, `misc/concatenation_of_empty_branes`,
      `misc/concat_sf_f_more`; and all new 1A unit tests.
- [ ] Expand the first-written `foop/46/search_vs_direct_access` case to cover exhausted
      anchored `?`, exhausted `.`, and a Direct Access with an unresolved anchor in both
      flat and nested operands. Assert
      `ECONSTANIC` wait, NK type error, and unresolved-anchor wait separately.
- [ ] Expand first-written `foop/46/contexted_search_phases` from the Phase 0 ruling, and
      `foop/46/marker_and_tail_provenance` to cover explicit SF/SFF markers, all-bare syntax,
      juxtaposition and tail concatenation. Assert the stored-index aid and rendered spelling.
- [ ] Write `input/foop/46/comprehensive.foo`: combine nested concatenation, bare-name
      fall-through, parent/sibling shadowing, a Joined cross-boundary search, an empty result,
      a pending Search operand, a Direct Access miss, and a tail form. Hand-write expected
      statement values and NYES before evaluating. Keep each assertion legible.
- [ ] Review each new OUTPUT statement against FOOP-46 §§1–4, FOOP-26 §4, and FOOP-07 §4;
      check no constituent was silently dropped, no premature NK appeared, and step-count
      changes have an explained cause. Run Foolish render → parse → evaluate checks for the
      new marker/tail cases and compare semantic results, not just stable text.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 4 — promotion review and quality gates (larger model; never delegated)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for all `foop/46/` cases and the existing cases named in Phases 1–3; run all changed
      arena and sequencer unit tests.
- [ ] Review and promote `output` → `checked` for FOOP-46's cases:
  - [ ] Confirm the rest of the suite is green; fix every foreign-FOOP divergence in code.
  - [ ] Confirm none of these cases has a `verified/` twin; if one does, stop for human review.
  - [ ] Re-read FOOP-46 §§1–4, FOOP-26 §4, FOOP-07 §4, and README §The Unknown.
  - [ ] Review `foop/46/gathering_parent_fallthrough` statement by statement.
  - [ ] Review `foop/46/joined_cross_constituent_search` statement by statement.
  - [ ] Review `foop/46/nested_gathering_chain` statement by statement.
  - [ ] Review `foop/46/sibling_shadow_parent_wins` statement by statement.
  - [ ] Review `foop/46/flat_unresolved_waits` statement by statement.
  - [ ] Review `foop/46/nested_unresolved_waits` statement by statement.
  - [ ] Review `foop/46/empty_join` statement by statement.
  - [ ] Review `foop/46/search_vs_direct_access` statement by statement.
  - [ ] Review `foop/46/contexted_search_phases` statement by statement.
  - [ ] Review `foop/46/marker_and_tail_provenance` statement by statement.
  - [ ] Review `foop/46/comprehensive` statement by statement.
  - [ ] Record each case's justification and all doubts together. Blocking doubts stop all
        promotion; non-blocking doubts are reported plainly.
  - [ ] Promote only the reviewed FOOP-46 output to `checked/`; re-run the checked gate.
- [ ] Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
      and `cargo test --workspace`; investigate any failure rather than narrowing a gate.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 5 — merge and close (human checkpoint)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for all `foop/46/` cases and the full workspace/einmo gates.
- [ ] Verify all work is complete and committed on `foop-46-brane-concat-op`, with every
      earlier checkbox honestly timestamped on its next indented line.
- [ ] Recheck `jia` for FOOP-07/FOOP-26 changes; merge `jia` into this branch and resolve
      conflicts without weakening either FOOP's tests. Re-run all gates.
- [ ] Ask the human to review new `checked/` artifacts and any required `verified/` signing.
      **STOP until the human approves the merge checkpoint.**
- [ ] Merge `foop-46-brane-concat-op` to `jia`, run the full gates there, then remove
      `/yolo/foolish/../foolish_worktrees/foop-46-brane-concat-op` and close the plan.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Last Updated

**Date**: 2026-10-17
**Updated By**: Codex / GPT-6
**Changes**: Created and audited an execution plan with tests before code, a dedicated
integration phase, per-case promotion review, expectation anchors, dependency and design
gates, the known clippy prerequisite, and worktree lifecycle tasks.
