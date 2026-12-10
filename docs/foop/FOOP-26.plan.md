# FOOP-26 plan — mark state, UFM, and concatenation contract

**Draft execution plan.** Read [FOOP-26.md](FOOP-26.md) in full, FOOP-46 §§1–4, FOOP-07 §4,
and `rust_instructions.md` before coding. FOOP-26 owns the mark status, UFM, and concatenation
contract/compiler ergonomics. FOOP-46 owns the concatenation runtime rewrite. The latter's
landing order must be recorded in Phase 0; this plan never silently implements its phase logic.

## Fixed target and code map

- `MarkState { Normal, UnderSfm, UnderUfm }` is the step-scope state; `UnderUfm` is absorbing.
  `CloneMarks { UnderSfm, UnderUfm }` is the two-way copy choice. `Normal` maps to the reset
  choice. `Nyes::transform_for_clone` preserves its current behavior.
- A constanic copy drops all SF/SFF/UFM markers, preserves NYES under `UnderSfm`, and resets
  non-constantew NYES under `Normal`/`UnderUfm`, recursively through both child stores.
- UFM `<<<…>>>` steps its original content under the incoming status, copies it under
  `UnderUfm`, then steps that copy. A pre-constanic UFM renders written; a constanic one
  renders its result. The opener run of 4+ is rejected; overlong closers split by nesting.
- Concatenation is an operator, not a brane. Compiler marking follows FOOP-26 §4.3; its
  pending result says unknown, not zero. It waits on `ECONSTANIC` and rejects a constantew
  non-brane. FOOP-07 defines Search/Direct Access miss outcomes before this work begins.
- FOOP-86 retired `foolish-ubca` and its core-FIR conversion adapter. No code or snapshot
  task targets that removed crate. The surviving evaluator's direct renderer is
  `foolish-ubca2/src/sequencer.rs`.

**Expectation anchors for tests (verify against Phase 0's hand-written results):**

| Situation | Required observation |
|---|---|
| Normal copy of pre-constantew search | Copied NYES becomes `Embryonic`. |
| UnderSfm copy of `ECONSTANIC` search | Copied NYES remains `ECONSTANIC` and does not run in the new brane. |
| UnderUfm copy, even beneath SF | Copied non-constantew NYES becomes `Embryonic`; a nested SF cannot override UnderUfm. |
| SFF descendant search | Born `ECONSTANIC`, then reset at the later constanic copy; old SFF behavior remains. |
| `{a={x=1;} {y=2;}; a;}` | Joined result is `{x=1; y=2}`. |
| `{t={y=2;}; a={x=1;} t; b=a?y; b;}` | `b=2` through the concatenation's brane value. |
| Pending Search constituent | Hold the join at `WOCONSTANIC` without flattening past it; an NK non-brane is a named type error. |

**Verify, don't re-derive:** `ArenaScope`, `fir_op_step`, `FirSpec`, `revive_constanic`, and
`FirCursor` are in `foolish-ubca2/src/fvm_storage.rs`; the compiler/classifier is in
`src/fvm_storage/compiler.rs`; search dispatch in `src/fvm_storage/search_dispatch.rs`;
renderer in `src/sequencer.rs`; tests in `src/fvm_storage/tests.rs`.
`Nyes::transform_for_clone` is in `foolish-core/src/fir.rs`. Lexer/parser/AST are in
`foolish-parser/src/{lexer,parser,ast}.rs`. Existing specification line numbers predate
FOOP-96's split and FOOP-86's retirement.

**Quality baseline measured 2026-10-17:** `cargo clippy --workspace --all-targets -- -D
warnings` fails before this FOOP on four `clippy::iter_next_slice` findings in
`foolish-core/src/sequencer.rs` (lines 179, 521, 546, 725). Do not waive the final gate or
silently count these as FOOP-26 regressions. Phase 0 records whether an upstream fix landed;
otherwise it arranges a separately reviewed prerequisite repair before coding.
`RUSTC_WRAPPER= cargo test --workspace -- --test-threads=1` passed **470 / 0 / 0** on the
unchanged source tree; `cargo fmt --all --check` passed. The empty wrapper bypassed sandboxed
`sccache`, which otherwise returned `Operation not permitted`.

**Worktree:** branch `foop-26-mark-ufm-concat-contract`, path
`/yolo/foolish/../foolish_worktrees/foop-26-mark-ufm-concat-contract`, origin `jia` at
`/yolo/foolish`. Every worktree task below uses this name.

## Phase 0 — design handoff and baseline (larger model)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for einmo cases `misc/sf_of_sff`, `misc/sff_nested`,
      `misc/sff_vs_sf_timing_difference`, `misc/concat_sf_f_more`,
      `foop/62/sf_sff_nested_combined`, `misc/concatenation_with_unresolved_search`;
      unit tests `fvm_storage::tests::check_sff_marked_child_accepts_all_econstanic_descendants`,
      `fvm_storage::tests::search_found_inside_sf_threads_ancestral_sfm_to_its_clone`, and
      `fvm_storage::tests::compiler_sff_marks_descendant_searches_econstanic`.
- [ ] Confirm FOOP-07 is merged, read its final Search/Direct Access rule, and record any
      differences from FOOP-26 §4.4. Confirm the FOOP-46 landing order in `INDEX.md` and both
      plans. If FOOP-46 is concurrent, assign one owner per overlapping file before coding.
- [ ] Resolve FOOP-26's blocking human decisions (Euler as measurement versus gate; any
      remaining mark-depth or concatenation-shape question that changes expected output).
      Hand-write expected outcomes for `ufm_inside_sf`, `ufm_inside_sff`, and
      `concat_constituent_matrix` before a smaller agent implements them.
- [ ] Confirm the current suite has no failures: run `cargo test --workspace` and the checked
      and verified einmo gates. Record pass counts here; stop on any failure before coding.
- [ ] Recheck the four pre-existing `foolish-core` clippy findings above. If they remain,
      arrange a separately reviewed prerequisite repair and re-run the workspace `-D warnings`
      gate before Phase 1. Do not expand the mark/UFM work into an unreviewed core cleanup.
- [ ] Read `foolish-ubca2/einmo_suite/einmo.toml` before adding any input. Check that no
      proposed case body contains its separator. Reconcile any remaining removed-crate
      instructions in FOOP-26.md before handing the coding phases to a smaller agent.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 1 — mark-state tests first, then the type change (smaller coding agent)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for existing einmo cases `misc/sf_of_sff`, `misc/sff_resolves_on_each_use`,
      `misc/sf_blocks_brane_at_assignment_time`, `foop/62/sf_sff_nested_combined`;
      unit tests `fvm_storage::tests::search_found_inside_sf_threads_ancestral_sfm_to_its_clone`,
      `fvm_storage::tests::check_sff_marked_child_accepts_all_econstanic_descendants`, and
      new `mark_normal_resets_copy`, `mark_under_sfm_preserves_copy`,
      `mark_under_ufm_resets_beneath_sf`, `mark_state_reaches_grandchild`,
      `mark_under_ufm_is_absorbing`.
- [ ] Mark `begun: [x]` in FOOP-26.md and commit the start on `jia`. Create the worktree
      `/yolo/foolish/../foolish_worktrees/foop-26-mark-ufm-concat-contract` from `jia` with
      branch `foop-26-mark-ufm-concat-contract`. Edit the spec, plan, code, and tests only
      in that worktree from this point until merge.
- [ ] Write the five named unit tests first. Each directly checks the copied node's NYES;
      the grandchild test checks recursive propagation. In this phase,
      `mark_under_ufm_resets_beneath_sf` injects the copy status directly, and
      `mark_under_ufm_is_absorbing` tests the `MarkState` transition table directly; the
      actual UFM-under-SF tree is tested in 2B. Add a baseline test that the current
      bool path preserves pre-UFM SF/SFF outcomes before replacing it.
- [ ] Replace `ArenaScope::has_ancestral_sfm` with `MarkState`; replace `revive_constanic`'s
      bool with `CloneMarks`. Make the mapping at one copy boundary, update search/index/value
      dispatch callers, and use exhaustive enum matches. Keep `transform_for_clone` unchanged.
- [ ] Verify old SF/SFF snapshots are byte-identical, including step counts. Any difference
      means this supposedly mechanical phase changed behavior; stop and repair it.
- [ ] Run `cargo fmt --all --check`, crate clippy, and the small subset after each increment.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 2 — UFM syntax, stepping, and rendering (tests first; smaller coding agent)

### 2A — syntax tests and parser

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for existing `misc/sff_nested`, `misc/sf_of_sff`, `misc/sff_in_binary_op`;
      parser tests `parser::tests::backtick_in_sf_marker`,
      `parser::tests::backtick_in_sff_marker`; and new
      `ufm_three_angle_parse`, `ufm_four_angle_opener_rejected`,
      `ufm_greedy_closer_splits`.
- [ ] Add parser tests for one-, two-, and three-angle marks; legal nested closer runs;
      illegal 4+ opener; too-short closer; and the existing `<<a+<<b>>>>` spelling. Assert
      AST shape and parse error location, not only acceptance.
- [ ] Add `Token::LtLtLt`/`GtGtGt` in longest-match order, the strict opener check,
      `expect_closer(want)` and `Astn::UnstayFoolish`. Update exhaustive AST matches in the
      surviving crates as part of 2B. Do not add a dead `foolish-core` builder merely for the
      retired conversion path; use `foolish-ubca2/src/sequencer.rs` for arena rendering.
- [ ] Re-run existing SF/SFF parser tests. A changed parse for `misc/sff_nested` is a stop
      condition, not a baseline to respell; run its full rendered case after 2B compiles.
- [ ] Record the parser-only red/green checkpoint. Complete 2B before the full Phase 2 gate.

### 2B — UFM stepping, mark propagation, and rendering

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for `misc/sf_of_sff`, `misc/sff_vs_sf_timing_difference` and new einmo cases
      `foop/26/ufm_plain_reset`, `foop/26/ufm_inside_sf`, `foop/26/ufm_inside_sff`,
      `foop/26/ufm_nested_mark_removal`; and unit tests
      `mark_under_ufm_resets_beneath_sf`, `mark_state_reaches_grandchild`,
      `mark_under_ufm_is_absorbing`, `ufm_nyes_transitions`,
      `ufm_render_pre_constanic`, `ufm_render_constanic_result`.
- [ ] Write the four named einmo inputs and `ufm_nyes_transitions` unit test before UFM
      evaluation code. Record expected NYES and rendered form for each step: original content
      under incoming status, copied content under `UnderUfm`, and settled result.
- [ ] Add direct renderer tests for written pre-constanic UFM and its constanic result before
      adding the renderer arm.
- [ ] Add an arena unit test with a real UFM nested under SF and an SF nested under UFM;
      assert `UnderUfm` remains absorbing during descent and reaches the copied grandchild.
- [ ] Add `FirSpec::UnstayFoolish`, compiler validation/build arms, and its `fir_op_step`
      state machine. Step original content under the incoming mark status; copy under
      `UnderUfm`; step the copied `ubc_children`; expose its settled value. Thread the
      absorbing state through nested SF/SFF and both child stores.
- [ ] Add direct Foolish sequencer handling for pre-constanic `<<<…>>>`; once settled,
      render the value. Check an `ECONSTANIC` search copied under UFM restarts as `Embryonic`
      even inside SF; a constantew NK remains NK.
- [ ] Run the subset after every increment; stop on marker survival in a copied subtree,
      status lost at a grandchild, or changed old SF/SFF output.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 3 — concatenation contract and compiler ergonomics (smaller agent after design gate)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for existing `misc/concat_sf_f_more`, `misc/concatenation_with_search_result`,
      `misc/concatenation_with_unresolved_search`, `foop/65/tail_concat_basic`,
      `foop/13/concat_brane_test_basic`; new `foop/26/concat_constituent_matrix`,
      `foop/26/concat_search_waits`, `foop/26/concat_constantew_error`,
      `foop/26/concat_nested_flatten`; and unit tests
      `fvm_storage::tests::concatenation_with_a_non_brane_element_settles_nk`,
      `fvm_storage::tests::concatenation_of_two_branes_joins_their_statements`.
- [ ] Write tests for each FOOP-26 §4.3 classifier row before changing the classifier:
      bare brane, bare search, nested concat, written SF brane/search, written SFF brane,
      UFM marker, constantew, and operator error. Test compiled marker and final behavior
      separately. Include tail-concatenation stored order and rendering-aid indices.
- [ ] Preserve `ConcatProvenance` and `ConcatRenderingAid`. Add missing classifier arms;
      keep written SF/SFF distinct. Reject impossible operator constituents at classify time;
      pass constantew ones to flatten-time NK with an index/kind reason.
- [ ] If FOOP-46 has landed, validate its `BraneConcatOp` against §4.4–§4.5 and add only
      missing compiler behavior. If this FOOP lands first, perform the minimum old-operator
      repairs needed for the contract: no brane-like answers on the operator, unknown count
      stays unknown, `ECONSTANIC` chain waits, and nested pending constituents stay intact.
      Record which old-operator code FOOP-46 will replace; do not independently add its phase
      search logic.
- [ ] Add `*_nyes_transitions` unit coverage for the changed concatenation and UFM kinds.
      Keep FOOP-07 Search/Direct Access outcomes distinct in operand tests.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 4 — substantial cross-feature test phase (larger model writes expectations)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for all `foop/26/` cases, `misc/sf_of_sff`, `misc/sff_nested`,
      `foop/62/sf_sff_nested_combined`, `misc/concat_sf_f_more`,
      `foop/65/tail_concat_system_ops`, `foop/86/unsteppable_concat_merge`, and all new
      mark/UFM/concat unit tests.
- [ ] Add `foop/26/mark_state_matrix`: test Normal, UnderSfm and UnderUfm across one search,
      one nested mark, and one grandchild; assert NYES after copy and final values.
- [ ] Add `foop/26/ufm_context_and_search`: combine UFM under SF, UFM under SFF, an
      `ECONSTANIC` Search, and a Direct Access miss, asserting the expected reset/preserve
      behavior under FOOP-07. Include a negative case where NK must stay NK.
- [ ] Add `foop/26/query_context_constancy` for FOOP-26 §5: a search with a not-yet-constanic
      anchor waits for the anchor; a recoordinated `ECONSTANIC` copy is re-enqueued and
      re-stepped in its new brane; a nested concatenation does not expose partial content.
      Add an arena unit test asserting the re-enqueued task, not only the final rendering.
- [ ] Add `foop/26/concat_mark_matrix`: combine bare and written SF/SFF/UFM constituents,
      a nested concatenation, a search returning a brane, and a constantew error. Assert
      separately the compiled mark, wait/error choice, joined statement order, and rendering.
- [ ] Write `input/foop/26/comprehensive.foo`: exercise all three mark statuses, UFM inside
      an SF, SFF-born `ECONSTANIC` recoordination, search-returned brane concatenation,
      nested/tail concatenation, and one FOOP-07 Search versus Direct Access distinction.
      Hand-write expected statement values and NYES before evaluating; keep each assertion
      and source label intelligible.
- [ ] For each new output, inspect every statement and step-count change against FOOP-26
      §§1–5, FOOP-46 §§1–4 if landed, and FOOP-07 §4. Check render → parse → evaluate
      behavior for the new mark and concatenation inputs. Review old SF/SFF/concat cases for
      unintended movement. Record Euler 1 and fibonacci outcomes as measurements, not
      promotion gates, unless Phase 0's human decision changed that rule.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 5 — promotion review and quality gates (larger model; never delegated)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for every `foop/26/` case and every old case named above; run all changed unit tests.
- [ ] Review and promote `output` → `checked` for FOOP-26's cases:
  - [ ] Confirm the rest of the suite is green; fix all foreign-FOOP divergences in code.
  - [ ] Confirm no case below has a `verified/` twin; if one does, stop for human review.
  - [ ] Re-read FOOP-26 §§1–5, FOOP-46 §§1–4 if landed, FOOP-07 §4, and README §The Unknown.
  - [ ] Review `foop/26/ufm_plain_reset` statement by statement.
  - [ ] Review `foop/26/ufm_inside_sf` statement by statement.
  - [ ] Review `foop/26/ufm_inside_sff` statement by statement.
  - [ ] Review `foop/26/ufm_nested_mark_removal` statement by statement.
  - [ ] Review `foop/26/concat_constituent_matrix` statement by statement.
  - [ ] Review `foop/26/concat_search_waits` statement by statement.
  - [ ] Review `foop/26/concat_constantew_error` statement by statement.
  - [ ] Review `foop/26/concat_nested_flatten` statement by statement.
  - [ ] Review `foop/26/mark_state_matrix` statement by statement.
  - [ ] Review `foop/26/ufm_context_and_search` statement by statement.
  - [ ] Review `foop/26/query_context_constancy` statement by statement.
  - [ ] Review `foop/26/concat_mark_matrix` statement by statement.
  - [ ] Review `foop/26/comprehensive` statement by statement.
  - [ ] Write a per-case justification and consolidate every doubt. Blocking doubts stop
        all promotion; report non-blocking doubts with the result.
  - [ ] Promote only reviewed FOOP-26 output to `checked/`; re-run the checked gate.
- [ ] Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
      `cargo test --workspace`, and all three einmo gates; repair any failure.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 6 — merge and close (human checkpoint)

- [ ] Establish relevant tests. Use [Running specific tests](../../README.md#running-specific-tests)
      for all `foop/26/` cases and the full workspace/einmo gates.
- [ ] Verify all work is complete and committed on `foop-26-mark-ufm-concat-contract`; every
      completed checkbox has a next-line, indented timestamp.
- [ ] Merge current `jia` into the worktree branch, including FOOP-46 if it landed; resolve
      overlap in `FirSpec`, compiler, sequencer, and tests without dropping either contract.
      Re-run all gates after conflict repair.
- [ ] Ask the human to review `checked/` artifacts and any required `verified/` signing.
      **STOP until the human approves the merge checkpoint.**
- [ ] Merge `foop-26-mark-ufm-concat-contract` to `jia`, run the full gates there, remove
      `/yolo/foolish/../foolish_worktrees/foop-26-mark-ufm-concat-contract`, and close the plan.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Last Updated

**Date**: 2026-10-17
**Updated By**: Codex / GPT-6
**Changes**: Created and audited a tests-first execution plan with detailed mark, UFM,
concatenation, and context-constancy tasks; a dedicated cross-feature test phase; per-case
promotion review; current-tree code locations; worktree lifecycle; and the known clippy
prerequisite.
