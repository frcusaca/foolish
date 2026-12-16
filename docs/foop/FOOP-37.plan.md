# FOOP-37.plan — deferral by use case

Read [FOOP-37.md](FOOP-37.md) first; this plan assumes it. Work happens only in the worktree
`/yolo/foolish/.claude/worktrees/foop-37-deferral-by-use-case`, branch
`claude/foop-37-deferral-by-use-case-1346c51b` (the `claude/…-<session>` form is what `.claude/CLAUDE.md`
requires for a pushable branch). Experiments live on `claude/foop-37-spike-1346c51b` and are never merged.

**Method (human, 2026-12-16, FOOP-37 ruling R5).** Establish this FOOP's tests from the use cases, develop
until they pass, then go back to the other tests that moved. The bar the agent holds is `checked`.

**Accepted exceptions on this branch — named, and nothing else is relaxed.** `einmo_gate_checked` and
`einmo_gate_verified` are red because (a) the 21 `foop/37/` cases have no baselines until promoted and
signed, and (b) the five pre-existing cases of FOOP-37 §13 move and await the human. Neither gate is
marked `#[ignore]`. Every other test in the workspace passes and must keep passing.

## Phase 0 — begin

- [x] Survey `jia`, the last six months of history and the FOOP-55 branch; `cargo test --workspace` green
      on `jia` (470 passed).
      (2026-12-15 12:15)
- [x] Write the use cases and measure each on `jia`; trace the nested-call failure with the
      `fvm_storage::stepping` breakpoints; spike the candidate rules on a throwaway branch.
      (2026-12-16 12:25)
- [x] Create the worktree and branch from `jia`; commit FOOP-37.md (Draft) and the 21 einmo inputs.
      (2026-12-16 12:29)

## Phase 1 — the value search (FOOP-37 §12, defect S)

- [x] Establish relevant tests for this phase. Use [these instructions](../../README.md#running-specific-tests)
      to run einmo tests: foop/37/u12_select_in_function, foop/37/u11_select_top_level; run unit tests:
      foolish-ubca2::fvm_storage::tests::anchored_value_search_reset_by_a_copy_steps_its_anchor_and_pattern.
      (2026-12-16 13:20)
- [x] Regression test first; seen failing (`picked = r` gave NK).
      (2026-12-16 13:20)
- [x] `value_search_step`: an anchored search found at `Embryonic` queues its operands again.
      (2026-12-16 13:24)
- [x] Run all tests — old and new — and make sure they all pass correctly.
      Only the named exceptions fail; no case outside `foop/37/` diverges.
      (2026-12-16 13:26)

## Phase 2 — the marks (FOOP-37 §3–§8)

- [x] Establish relevant tests for this phase. Use [these instructions](../../README.md#running-specific-tests)
      to run einmo tests: every case under foop/37/, plus misc/sf_of_sff, misc/sff_nested,
      foop/62/sf_sff_nested_combined, foop/13/concat_brane_nested_shadowed_resolution,
      misc/concat_sf_f_more; run unit tests: foolish-ubca2::fvm_storage::tests (all).
      (2026-12-16 13:30)
- [x] Stepper: `ArenaScope::under_sff`; intercept an unanchored `Search`/`Index` at its scan (§4).
      (2026-12-16 13:32)
- [x] Compiler: no search is born ECONSTANIC; a bare brane constituent gets a synthesized
      `StayFullyFoolish`; a marked brane constituent is built as written; `check_sff_marked_child` removed.
      (2026-12-16 13:32)
- [x] Waiting: `FirPointer::is_waiting_anchor`; searches and `Comparison` settle WOCONSTANIC (§8).
      (2026-12-16 13:34)
- [x] Copy: rules M1–M5 in `revive_constanic` (`revive_at`, `revive_as_written`,
      `revive_mark_verbatim`, `MarkPlace`); the join un-quotes a quoted constituent (§6, §7).
      (2026-12-16 13:40)
- [x] Found a bug during this work: a reset unanchored `Index` that already holds a result scans again
      and panics — `{a = 1; b = 2; c = {zz, 0, 'eq}$;}` panics on `jia` ("search FIR already has a
      result"). No existing case covered it; `a_search_over_a_waiting_anchor_waits` now does. Fixed in
      this phase rather than deferred (FOOP-37 §12, defect I). All other test and gate requirements
      remain in force unchanged.
      (2026-12-16 13:42)
- [x] SF keeps state only for what an unanchored search brings back (§5, ruling R3).
      (2026-12-16 13:55)
- [x] Unit tests for each rule (FOOP-37 §"Test Plan"); three tests that pinned the old rule updated,
      each with its reason in the test's own comment.
      (2026-12-16 13:55)
- [x] Run all tests — old and new — and make sure they all pass correctly.
      `cargo test --workspace --no-fail-fast`: only the named exceptions fail. 31 of 31 `want_`
      expectations met.
      (2026-12-16 13:50)

## Phase 3 — the renderer (FOOP-37 §12, defect P) — delegated, own branch

- [x] Found a bug during this work: the Foolish renderer drops parentheses around a concatenation or
      operator anchoring a search, so the rendered text is a different program or does not parse.
      `foop/37/u16_fibonacci` pins it through `einmo_corpus_wide_foolish_rendering_parses`. All other
      test and gate requirements remain in force unchanged.
      (2026-12-16 12:29)
- [x] Parenthesize a concatenation or operator anchoring a search; round-trip tests first. Merged from
      `claude/foop-37-renderer-1346c51b` (`3684aa1f`). No rendering outside `foop/37/` changed.
      (2026-12-16 13:48)
- [x] Parenthesize a value search's pattern where the AST requires it; tests assert the rendering parses
      to the SOURCE's tree. Merged (`0048e9b9`). One signed case outside `foop/37/` now diverges and is
      a correction: `foop/33/creation/referential_equality` holds `ba~=bb?v` for the source
      `ba~=(bb.v)`, which parses as `(ba~=bb)?v`. Added to FOOP-37 §13 for the human.
      (2026-12-16 14:00)
- [ ] Keep operator grouping: `zz * (yy + 1)` renders `zz * yy + 1` on `jia`. In progress on the
      renderer branch.
- [ ] Decide, with the human, the name-search-anchoring-a-further-suffix case (FOOP-37 Q5). Signed
      baselines carry the unparenthesized spelling, so repairing it moves them.

## Phase 4 — documentation

- [x] FOOP-37.md rewritten into its in-force form; README §"Calls and Marks" (every example run);
      AGENTS.md §"Marks" and the miss-outcome lines; stale code comments about the old compile rule.
      (2026-12-16 13:58)
- [x] INDEX.md row and Track 6 placement; a superseded-in-part notice on FOOP-26 and a status notice
      on `2026-12-recovery.md`.
      (2026-12-16 14:05)

## Phase 5 — promotion and the baselines that moved

- [ ] Review and promote `output` → `checked` for FOOP-37's einmo cases
  - [ ] Confirm no baseline outside `foop/37/` diverges other than the five of FOOP-37 §13
  - [ ] Confirm no case below has a `verified/` twin
  - [ ] Re-read FOOP-37.md Part II, plus README.md §"The Unknown" for every NK result
  - [ ] Review `foop/37/u01_call_positional` — every OUTPUT statement justified
  - [ ] Review `foop/37/u02_call_two_positional` — every OUTPUT statement justified
  - [ ] Review `foop/37/u03_call_named` — every OUTPUT statement justified
  - [ ] Review `foop/37/u04_bound_marked_use` — every OUTPUT statement justified
  - [ ] Review `foop/37/u05_bound_unmarked_use` — every OUTPUT statement justified
  - [ ] Review `foop/37/u06_alias_positional` — every OUTPUT statement justified
  - [ ] Review `foop/37/u07_alias_named` — every OUTPUT statement justified
  - [ ] Review `foop/37/u08_partial_named` — every OUTPUT statement justified
  - [ ] Review `foop/37/u09_partial_positional` — every OUTPUT statement justified
  - [ ] Review `foop/37/u10_call_in_call` — every OUTPUT statement justified
  - [ ] Review `foop/37/u10a_calls_per_statement` — every OUTPUT statement justified
  - [ ] Review `foop/37/u10b_calls_in_arguments` — every OUTPUT statement justified
  - [ ] Review `foop/37/u10c_calls_in_arguments_named` — every OUTPUT statement justified
  - [ ] Review `foop/37/u10d_resolves_in_joined_brane` — every OUTPUT statement justified
  - [ ] Review `foop/37/u11_select_top_level` — every OUTPUT statement justified
  - [ ] Review `foop/37/u12_select_in_function` — every OUTPUT statement justified
  - [ ] Review `foop/37/u13_unselected_row_stays` — every OUTPUT statement justified
  - [ ] Review `foop/37/u14_count_down` — every OUTPUT statement justified
  - [ ] Review `foop/37/u15_sum_to_n` — every OUTPUT statement justified
  - [ ] Review `foop/37/u16_fibonacci` — every OUTPUT statement justified
  - [ ] Review `foop/37/comprehensive` — every OUTPUT statement justified
  - [ ] Write the justification summary into this plan
  - [ ] Report ALL accumulated doubts to the human in ONE statement — or record "no doubts"
  - [ ] Run `einmo promote output to checked foolish-ubca2/einmo_suite` for the `foop/37/` files only
  - [ ] Re-run `cargo test -p foolish-ubca2 --lib -- einmo_gate_checked`
- [ ] The five pre-existing cases that move (FOOP-37 §13): present old and new output side by side to
      the human with the reason for each. They have `verified/` twins; the agent does not promote them.
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 6 — merge

- [ ] Verify all work is complete in
      `/yolo/foolish/.claude/worktrees/foop-37-deferral-by-use-case` and committed to
      `claude/foop-37-deferral-by-use-case-1346c51b`
- [ ] Merge `claude/foop-37-deferral-by-use-case-1346c51b` to `jia`
  - [ ] Run all tests — old and new — and make sure they all pass correctly.
  - [ ] STOP! STOP!! STOP!!! ASK HUMAN to check this box before continuing. UNDER NO CIRCUMSTANCES
        will Agent continue past this point automatically!!
    - [ ] Present human with
          `cd /yolo/foolish/.claude/worktrees/foop-37-deferral-by-use-case` and ask them to review
          the snapshots, answer FOOP-37 Q1–Q5, and sign `verified/` BEFORE checking the parent box.
  - [ ] Cleanup `/yolo/foolish/.claude/worktrees/foop-37-deferral-by-use-case`, and the
        `foop-37-renderer` and `foop-37-spike` worktrees and branches

## Last Updated

**Date**: 2026-12-16
**Updated By**: Claude Code / claude-fable-5-2
**Changes**: Created. Phases 0–2 and most of 3–4 recorded as done with the time each was committed;
Phases 5 and 6 open.
