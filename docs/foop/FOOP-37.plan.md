# FOOP-37.plan — deferral by use case

Read [FOOP-37.md](FOOP-37.md) first; this plan assumes it. Work happens only in the worktree
`/yolo/foolish/.claude/worktrees/foop-37-deferral-by-use-case`, branch
`claude/foop-37-deferral-by-use-case-1346c51b` (the `claude/…-<session>` form is what `.claude/CLAUDE.md`
requires for a pushable branch). Experiments live on `claude/foop-37-spike-1346c51b` and are never merged.

**Checkbox times are approximate**: they were written from the commit log after the fact, not read from
a clock as each box was checked; `git log` is the precise record.

**Method (human, 2026-12-16, FOOP-37 ruling R5).** Establish this FOOP's tests from the use cases, develop
until they pass, then go back to the other tests that moved. The bar the agent holds is `checked`.

**The one accepted exception on this branch — named, and nothing else is relaxed.** `einmo_gate_checked`
passes. `einmo_gate_verified` is red for 28 cases: the 22 new `foop/37/` cases and the six pre-existing
cases of FOOP-37 §13 that the agent re-checked. They await the human's verification — the second phase
of the two-phase validation (FOOP-37 ruling R6). Neither gate is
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
      `cargo test --workspace --no-fail-fast`: only the named exceptions fail. Every `want_`
      expectation met (30 after the `u06` split).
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
- [x] Keep operator grouping: `zz * (yy + 1)` rendered `zz * yy + 1` on `jia`. Merged (`53da3fbf`); no
      signed case newly diverges. Measured: 188 of 204 inputs now render to their source's tree; the
      other 16 are listed in FOOP-37 §12 for FOOP-27.
      (2026-12-16 14:10)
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

- [x] Review and promote `output` → `checked` for FOOP-37's einmo cases
      (2026-12-16 14:18)
  - [x] Confirm no baseline outside `foop/37/` diverges other than the six of FOOP-37 §13. This is the
        named exception of ruling R5, not "the rest of the suite is green": those six are deliberate
        consequences awaiting the human, and nothing else diverges.
        (2026-12-16 14:15)
  - [x] Confirm no case below has a `verified/` twin (`verified/foop/37/` does not exist).
        (2026-12-16 14:15)
  - [x] Re-read FOOP-37.md Part II, plus README.md §"The Unknown" for every NK result.
        (2026-12-16 14:15)
  - [x] Review `foop/37/u01_call_positional` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u02_call_two_positional` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u03_call_named` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u04_bound_marked_use` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u05_bound_unmarked_use` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u06_alias_positional` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u07_alias_named` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u08_partial_named` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u09_partial_positional` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u10_call_in_call` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u10a_calls_per_statement` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u10b_calls_in_arguments` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u10c_calls_in_arguments_named` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u10d_resolves_in_joined_brane` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u11_select_top_level` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u12_select_in_function` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u13_unselected_row_stays` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u14_count_down` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u15_sum_to_n` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/u16_fibonacci` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Review `foop/37/comprehensive` — every OUTPUT statement justified
        (2026-12-16 14:15)
  - [x] Write the justification summary into this plan (below).
        (2026-12-16 14:15)
  - [x] Report ALL accumulated doubts to the human in ONE statement: FOOP-37 Q1, Q2, Q4 and Q8. Q4
        (rule M3 is the agent's proposal, not a ruling) underlies `u13`–`u16` and the comprehensive;
        those were promoted as what the specification-as-written requires, and stand or fall with it.
        Q2: the plain reference was split out of `u06` into its own case, `u06b`, promoted after the
        human's ruling R6 with its comment naming the question for their verification.
        (2026-12-16 14:15)
  - [x] Run `einmo promote output to checked foolish-ubca2/einmo_suite` for the 21 `foop/37/` files only.
        (2026-12-16 14:18)
  - [x] Re-run `cargo test -p foolish-ubca2 --lib -- einmo_gate_checked`. It still exits non-zero, for
        the six cases of §13 and the then-unpromoted plain-reference case only (both since resolved,
        below).
        (2026-12-16 14:21)

  **Justification summary.** In every case a function's definition renders as written, because a brane
  holding a waiting quote is not conclusive and the renderer shows the written form.
  - `u01`–`u04`: the joined brane puts the arguments in front; `#-1`/`#-2`/`p`/`q` are un-quoted at the
    join (M2) and find them: `3+1`, `3+4`, `3+4`, `3+4`.
  - `u05`: at the definition `r = a + b` reads `a` and `b`, un-quotes `p` and `q` there, finds neither
    and waits; the call supplies both: `7`.
  - `u06`: `<inc>` carries the brane in suspension (§5), so `3` is prepended to an intact parameter:
    `4`. (Re-reviewed and re-promoted after the plain reference was split out as an open question.)
  - `u07`, `u08`: a named parameter that is not found waits; `inc = {p = 1; r = 1 + q}` shows `p`
    found and `q` still waiting, and `{q = 5} inc` gives `6`.
  - `u09`: `{1} add` un-quotes `#-2` with one statement in front; it runs off the front and is NK by
    ruling R1 — the legitimate NK case — and stays NK when `5` is prepended, since NK does not revive.
  - `u10`: `t` is `3+1`, `u` is `4+1`; `$` takes `u`: `5`.
  - `u10a`–`u10c`: `3+4 = 7`, `2+7 = 9`, `1+9 = 10`, whether one call per statement or each inside the
    next call's argument (§7), positional or named.
  - `u10d`: `want_minus_1 = a` is joined behind `a = -1` and finds it (§7).
  - `u11`, `u12`: `{n, 0, 'eq}$` is `'True` for `n = 0`, selecting `value = 0`, and `'False` for `n = 3`,
    selecting `7`; inside the function the selection is un-quoted at the join, where `n` is in reach.
  - `u13`: `t2 = tbl` renders as written because the copied table still holds the quoted row (M3); each
    read of that row un-quotes `boom` where it is read, after `boom = 1`.
  - `u14`: `n = 0` selects `0`; `n = 2` selects the quoted call twice and then `0`.
  - `u15`: `4 + 3 + 2 + 1 + 0 = 10`. `u16`: `fib(1) = 1`, `fib(0) = 0`, so `fib(5) = 5`.
  - `comprehensive`: `c01` as `u10b` through `<add>`; `c02` `1+3 = 4`, `1+4 = 5`; `c03` `-2+2 = 0`
    selects `0` and `1+2 = 3` selects `7`; `c04` the row un-quoted at the join finds the joined
    `boom = 1`; `c05` as `u14` with the function passed in as `self`.

- [x] Re-check the six pre-existing cases that move (FOOP-37 §13), under ruling R6 (the agent checks,
      the human verifies). Each read in full, old against new; reasons in
      [FOOP-37.moved-baselines.md](FOOP-37.moved-baselines.md). Their `verified/` twins are untouched.
      (2026-12-16 14:40, approximate)
  - [x] `misc/anchored_search_constanic_on_constanic` — accepted: `b` is undefined, so each search
        waits (FOOP-37 §8); the case's own name says constanic, and nothing is found either way.
  - [x] `foop/42/humanizing_sequencer_formatting_exhaustive_aka_hfs` — **input edited**: the lookup
        that is meant to fail was written above its brane's definition; moved below it, it is a real
        miss and keeps its NK annotation. Only the position of that one output line changes.
  - [x] `foop/33/creation/referential_equality` — accepted: the old text `ba~=bb?v` was a different
        program from the source `ba~=(bb.v)`; values unchanged.
  - [x] `foop/13/concat_brane_nested_shadowed_resolution` — accepted: `y` and `g2` render as the SF
        that was written; their values, read back, are `111` and `101` as before.
  - [x] `misc/complex_sff_in_nested_brane` — accepted under M3: `inner;` copies the brane and leaves
        `c = <<a + b>>` marked, so it renders as the reference; inside `inner`, `c` is still `3`.
  - [x] `misc/concat_sf_f_more` — accepted: `oo = -116`. The marked `b` in `f3` is resolved in the
        joined brane and finds the `b = -60` joined in front of it; `1 + (-60 + -60) + 3`.
- [x] Promote `foop/37/u06b_plain_reference_positional` (the former open-question case): its output is
      what M3 requires; whether M3 should hold is the human's to confirm when verifying (FOOP-37 Q2/Q4).
      (2026-12-16 14:42, approximate)
- [x] `cargo test -p foolish-ubca2 --lib -- einmo_gate_checked` exits 0.
      (2026-12-16 14:45, approximate)
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 5b — search to reference, `@` (FOOP-37 Part IV)

Spiked on `claude/foop-37-str-spike-1346c51b` (throwaway; port by reading, never merge). Human
approved the implementation outline on 2026-12-17; the approval did not answer Q14, Q15, Q22–Q24, M3
(Q4) or out-of-bounds `#-N`, and nothing below assumes an answer to them.

- [x] Establish relevant tests: `cargo test -p foolish-parser`; `cargo test -p foolish-ubca2 --lib --
      str_ by_reference einmo_gate_checked einmo_corpus_wide`; the new einmo cases
      `foop/37/r*` (see `README.md` §"Running specific tests").
      (2026-12-17 10:36)
- [x] einmo inputs first, only for results no open question touches: `@p1 + @p2` (7),
      `@p1 = <<#-2>>` parameters (7, and the nested sum 10), `r = @p` (1), `@p = <<q>>` (1), the plain
      copy, the joins and the nested relocation of §19a's "works" table.
      Ten inputs, `foolish-ubca2/einmo_suite/input/foop/37/r01`–`r10`; 12 `want_` statements.
      (2026-12-17 10:36)
- [x] Parser: `Token::At`; prefix `@` on a primary; `=@` with no space, beside `=$`/`=^`; `@name = e`.
      Unit tests, including `sum =@p1+p2` (recorded wart) and `b = a @ 3` (parses as the concatenation
      `a (@3)` — a wart to raise with the human, not an error).
      `sum =@p1+p2` takes the whole right-hand side; `b = a @ 3` is the concatenation `a (@3)`.
      `a@`, `b @= a` and `{@}` are parse errors. 7 new parser tests.
      (2026-12-17 10:36)
- [x] Compiler: the by-reference flag on unanchored `Search`/`Index` beneath `@` (not on a value
      search's pattern); the flag on the statement for `@name =`.
      No FIR node is built for `@`: the flag on each search is all there is (`flag_by_reference`).
      (2026-12-17 10:36)
- [x] Search: share the found body when either flag is set — `handle_found`, the unanchored index arm,
      and the anchored index arms (`a#N`, `a$`, `a^`) for a flagged statement.
      One function, `search_dispatch::found_by_reference`, called from `handle_found` and the three
      `Index` sites. A halted brane and a statement enclosing the search are left to the copying path.
      (2026-12-17 10:36)
- [x] Copy: §19 as now specified. First built as "the simple rule" and replaced the same day, after
      `big.r.s` beside another `a` gave 25: (a) a search holding a shared result is classified against
      `FVMStorage::copy_scope` — inside: reset; outside and WOCONSTANIC: pointer kept; (b)
      `FVMStorage::cannot_be_copied_yet`, a read that would copy such a brane waits (§20); (c) a search
      to value whose carried result holds a valueless reference is copied as written and scans again.
      No env switches; both walks are guarded by `FVMStorage::has_references`.
      (2026-12-17 10:58)
- [x] Ruling R7: an out-of-bounds unanchored `#-N` settles ECONSTANIC. One line in the `Index` arm.
      Three unit tests that used `#-1` at index 0 as a convenient NK were given a different NK
      (`1/0`) or re-pointed at the new outcome (`…_at_index_zero_settles_econstanic`).
      (2026-12-17 10:58)
- [x] Renderer: print `@`; round-trip tests by AST equality.
      `@` written on a search parses back to the source's tree. Around a group it renders distributed
      (`@(p1 + p2)` → `@p1 + @p2`): same program, different tree, a fixed point of rendering — the
      price of building no `@` node.
      (2026-12-17 10:36)
- [x] Unit tests for each rule; NYES progression of a by-reference search.
      Eleven tests in `fvm_storage/tests.rs`, three in `sequencer.rs`.
      (2026-12-17 10:36)
- [x] Found three defects during this work, each now pinned by a unit test in
      `foolish-ubca2/src/fvm_storage/tests.rs` that asserts the CURRENT wrong behaviour and says what
      flips when it is repaired: `known_defect_unmarked_read_of_a_positional_parameter_does_not_settle`
      (FOOP-37 Q28, a consequence of ruling R7), `known_defect_extracted_sum_in_a_relocated_program_
      still_waits` (§19a item 6, Q25), `known_defect_unquoted_call_inside_a_function_does_not_conclude`
      (§19a item 5, older than `@`). No einmo baseline asserts any of the three. All OTHER test and gate
      requirements remain in force unchanged — only these three behaviours are the accepted
      exceptions. Reported to the human 2026-12-17; the deferral itself awaits their word.
      (2026-12-17 11:25)
- [x] At the human's direction (2026-12-17: "put new defects into cases and let's review and fix") the
      three defects are also einmo cases, each named for the RIGHT result so that it fails until
      repaired: `foop/37/d01_unmarked_positional_read` (`want_3`), `foop/37/d02_extracted_sum_after_
      relocation` (`want_23`), `foop/37/d03_unquoted_call_in_function` (`want_6`). They are NOT
      promoted: `einmo_gate_checked` is red for exactly these three until each is repaired. All OTHER
      test and gate requirements remain in force unchanged. The human also ruled D2: the unmarked
      positional read "should produce 3". `foop/37/n01_at_between_two_expressions` is a negative
      example kept at the human's word (`a @ 3` is a concatenation of two non-branes, NK).
      (2026-12-17 11:40)
- [x] Fix the three defects above — before merge. All three repaired; `d01`, `d02`, `d03` meet their
      `want_` names; the three `known_defect_…` unit tests are replaced by regression tests; no existing
      checked case moved under any of the three fixes.
      (2026-12-17 12:00)
  - [x] Q28 / `d01` (`4fe698f4`): `search_dispatch::reads_by_reference` — a statement holding an
        unresolved relative `#-N` is read by reference by a reader in the SAME brane (FOOP-37 §18a).
        A first version without the same-brane condition broke every comparison and the relocatable
        snippet (44 of 61 `want_`s); narrowed, not kept. Test
        `a_sibling_reads_an_unresolved_positional_parameter_by_reference`.
        (2026-12-17 11:50)
  - [x] Q25 / `d02` (`39bb9410`): cause found — `t = big.s` copied a sum that was waiting because
        `prog` cannot be copied yet, and the copy looked `prog` up from `t`. `handle_found` now makes
        such a read wait, holding nothing (§20). Test
        `a_read_of_a_statement_that_is_waiting_to_copy_waits_and_scans_again_after_relocation`.
        (2026-12-17 11:55)
  - [x] Item 5 / `d03` (`0e9c1257`): two causes in `FVMStorage::revive_at` — a reset concatenation
        carried its old join beside the new one, and a reset anchored index re-ran the result it
        carried. A reset concatenation now drops its join and a reset ANCHORED search or index drops
        what it found (§7). Test
        `a_reset_concatenation_joins_again_and_a_reset_anchored_search_scans_again`.
        (2026-12-17 11:58)
  - [x] Promotion Review Gate, third round: `d01`, `d02`, `d03`, `n01` read statement by statement
        and promoted; only these four were added to `checked/` (the promote command re-stamped every
        case; the others were restored from git, so their signatures are unchanged).
        (2026-12-17 12:00)
    - [x] `foop/37/d01_unmarked_positional_read` — `add` renders as written because it waits (both
          parameters are misses, `r` reads them by reference); `want_3 = 3` is `1 + 2` read in the
          joined brane `{1; 2; p1; p2; r}`, `p1 = #-2` reaching `1` and `p2 = #-2` reaching `2`.
    - [x] `foop/37/d02_extracted_sum_after_relocation` — in `outer`, `a = fancy` is a miss, `s` and
          `t` wait and render as written; in `again`, `a = 10`, `r1 = 11`, `r2 = 12`, `s = 23`,
          `t = 23`; both `want_23`s are 23 = (10 + 1) + (10 + 2).
    - [x] `foop/37/d03_unquoted_call_in_function` — `twice.r` renders the two joins made at the
          definition, each statement once, waiting on `q`; `want_6 = 6` is 4 + 1 + 1; the bare-parameter
          twin agrees.
    - [x] `foop/37/n01_at_between_two_expressions` — `a @ 3` is the concatenation of `a` (5) and
          `@3`; neither is a brane, so the concatenation is NK with the non-brane reason (FOOP-75 §4).
          A legitimate NK: a type error, not a search miss.
- [ ] HOLD for the human: withdraw M3 (Q4/Q15). M3 is unchanged. (Out-of-bounds `#-N` was ruled —
      R7.) Also the human's to confirm: the copy rule (FOOP-37 Q27) and the two rules added while
      repairing (Q29).
- [x] Promotion Review Gate for the new cases, one sub-task per case. Each OUTPUT was read statement by
      statement against Part IV §17–§19a; every definition renders as written (it waits), every `want_`
      holds its value. Promoted by file name; no existing case was promoted, and none moved.
      (2026-12-17 10:36)
  - [x] `foop/37/r01_read_by_reference` — `want_7 = 7`. `@p1`/`@p2` hold the parameter statements, so
        each `#-2` runs once, from its own line (§18). `add` renders as written: its parameters wait.
  - [x] `foop/37/r02_parameter_by_reference` — `want_7 = 7`, `want_10 = 10`. `@p1 = …` makes the plain
        readers references (§17); 1 + (2 + (3 + 4)) through three placements of one function.
  - [x] `foop/37/r03_named_parameter_by_reference` — `want_1 = 1` twice. `r = @p` reads `p`, which the
        call resolved to the argument's `q`; the definition-time form gives the same (§15's first
        program, repaired).
  - [x] `foop/37/r04_copy_keeps_references` — `want_23 = 23`. `big` waits where written (`fancy` is
        later); in the copy `a = 10`, `r1 = 11`, `r2 = 12`, `s = 23`: each `@a` found the copy's own
        `a` (§19).
  - [x] `foop/37/r05_join_supplies_a_name` — `want_23 = 23`. The argument's `fancy` is in front of
        `big`'s statements in the joined brane (§7).
  - [x] `foop/37/r06_join_in_front` — `want_24 = 24`. `t = s + 1` reads the joined `s = 23`.
  - [x] `foop/37/r07_join_supplies_the_label` — `want_11 = 11`. `@a` misses at the definition
        (ECONSTANIC, rendered as written) and finds the argument's `a` after the join.
  - [x] `foop/37/r08_extract_after_relocation` — `x = {r1 = 11; r2 = 12}`, `want_11 = 11`. The anchor
        `big` is copied where `fancy` is known, the references conclude there, and a concluded
        reference is carried by value (§19).
  - [x] `foop/37/r09_nested_two_deep` — `want_11 = 11`. Label and reference two branes down; the copy
        of `outer` resolves `a = 10`, `r1 = 11`.
  - [x] `foop/37/r10_positional_parameter_nested_reader` — `want_11 = 11`. `@p = <<#-1>>` takes the
        argument `10`; `@p` inside `prog` holds that statement.
- [x] Promotion Review Gate, second round (2026-12-17 10:58): seven more new cases and the six that R7 moves. Each
      OUTPUT read statement by statement; promoted by file name; `verified/` untouched.
  - [x] `foop/37/r11_bound_label_is_not_rebound` — `want_1 = 1`: `a = -1`, `r1 = 0`, `r2 = 1`, `s = 1`
        where `big` is written; the read out of `big` carries concluded values and ignores `a = 11`.
  - [x] `foop/37/r12_cannot_be_copied_yet` — `waits_sum` and `waits_row` render as written, with no
        NK annotation: `r` and `prog` hold references bound to a valueless `a` outside them (§20).
  - [x] `foop/37/r13_wait_ends_on_relocation` — `waits_moved` renders as written; `again` resolves to
        `a = 3; b = {b2 = 3}`; `want_3 = 3`.
  - [x] `foop/37/r14_carried_reference_is_scanned_again` — `again.t = 10`, `want_10 = 10`; `a = 77` is
        not consulted (§19 (c)).
  - [x] `foop/37/r15_alias_by_reference` — `want_4 = 4`; `alias = @inc` renders as written, since
        `inc` waits (§19 (a), pointer kept).
  - [x] `foop/37/r16_recursion_without_marks` — `0`, `0`, `10`, `5`, `8` with no mark anywhere; each
        table precedes its function, so its recursive row misses the function's name where written
        and does not run there.
  - [x] `foop/37/r17_positional_without_marks` — `7`, `10`; `part = {1; @p1 = #-2; @p2 = 1; r = p1 + 1}`
        and `want_3 = 3`: the one argument is taken by `p2`, whose `#-2` reaches it (§11).
  - [x] `foop/37/u09_partial_positional`, `misc/seek_beyond_start`, `misc/seek_negative_clamping`,
        `misc/unanchored_seek_large_negative`, `misc/nested_brane_boundary`,
        `misc/seek_across_nested_brane_boundary` — re-checked under R6; old against new and the reason
        for each in `docs/foop/FOOP-37.moved-baselines.md`, B7–B12. No other existing case moved.
- [ ] Docs: Part IV becomes in-force; README §"Calls and Marks"; AGENTS.md terms (STV, STR).
- [ ] Run all tests — old and new — and make sure they all pass correctly.

## Phase 5c — UFM `<<<…>>>` (FOOP-37 Part V, DRAFT)

Ruling (human, 2026-12-18): keep all names and meanings; implement UFM and "use UFM when we mean it".
An earlier ruling of the same day (rename `<<…>>` to SSF and add a second definition-time mark) was
withdrawn before anything was committed; the uncommitted rename was discarded.

- [x] Establish relevant tests: `cargo test -p foolish-parser`; `cargo test -p foolish-ubca2 --lib --
      unstay_foolish foolish_unstay einmo_gate_checked einmo_corpus_wide`; the cases `foop/37/s01`–`s04`
      (see `README.md` §"Running specific tests").
      (2026-12-18 10:20)
- [x] Parser: `Token::LtLtLt`; the angle-run rule (an opener run of four or more is rejected; closers
      split by nesting depth in `Parser::expect_closer`); `Astn::UnstayFoolish`. Six parser tests,
      including that `<<a + <<b>>>>`, `<=>`, `<<=>>>` and `<< <<x>> >>` are unaffected.
      (2026-12-18 10:35)
- [x] FIR: `FirSpec::UnstayFoolish`, its step arm, `FVMStorage::revive_unstaying`,
      `ArenaScope::under_ufm`, the concatenation-constituent arm, the renderer arms. Twelve unit tests
      (`unstay_foolish_*`), one of them the NYES progression, and two renderer tests.
      (2026-12-18 11:05)
- [x] einmo cases `foop/37/s01`–`s04`, new files only. No existing checked case moved.
      (2026-12-18 11:20)
- [x] Promotion Review Gate — each output read statement by statement against FOOP-37 Part V.
  - [x] `foop/37/s01_unstay_copies_a_brane_without_its_marks` — `plain = inner` prints as written
        because the copy keeps `<<boom>>` (M3) and has not concluded; `unstayed` is `{v = 9}` because the
        UFM's copy removed the mark and `boom` was 9 where the UFM stands. `want_1`: the mark comes off
        at the reader, after `boom = 1`. `want_9`: already computed.
  - [x] `foop/37/s02_unstay_around_a_call` — `plain` is the unconcluded flat brane; `want_100_hazard`
        is the M3 hazard (the mark comes off at the reader, where the outer `n` is nearest) and
        `waits_b` waits on an `a` with no value. `whole`: marks removed in the flat brane, `n = 3` in
        reach, `3` and `3 * 2`. `early`: marks removed where the UFM stands, before the concatenation,
        so `100` and `200` — recorded as the spelling NOT to use.
  - [x] `foop/37/s03_unstay_on_a_directly_marked_statement` — both reads of `c` give 1 (M2 already
        removes a directly written SFF); both calls give 3 + 1.
  - [x] `foop/37/s04_unstay_with_the_other_marks` — `kept = <inner>` prints as written (state kept, `v`
        unresolved); `rerun` holds `{v = 5}`; both member reads are 5 because the read takes its own
        copy. `t` prints as written with its UFM; `want_3` is 1 + 2. `once` and `again` are `{v = 9}`.
        **A doubt, not blocking:** `rerun = <{v = 5}>` prints the SF around a concluded brane — older
        renderer behaviour, FOOP-37 Q34.
        (2026-12-18 11:25)
- [x] Docs: FOOP-37 Part V; Q4, Q7, Q15 closed; a line in FOOP-26; DRAFT paragraphs in README §"Calls
      and Marks" and AGENTS.md's Marks section.
      (2026-12-18 11:40)
- [x] Run all tests — old and new — and make sure they all pass correctly.
      (2026-12-18 11:50; everything passes except `einmo_gate_verified`, red for cases awaiting the
      human)

## Phase 5d — the independent review's repairs (2026-12-18)

A reviewer who had not seen the work read the branch at `c77b213b` against FOOP-37 and reported seven
defects (A–G), stale or contradictory specification text (H), a baseline note (J) and test gaps (K).
FOOP-37 §20 records the mechanism the review withdrew; §19 and §19b are the rule now implemented.
Both are the agent's mechanism for the outcome the human ruled (Q27).

- [x] Establish relevant tests: `cargo test -p foolish-ubca2 --lib -- a_concluded_brane a_statement_rooted
      every_way_of a_state_keeping a_statement_that_reads awaiting_ruling known_defect einmo_gate_checked
      einmo_corpus_wide`; the cases `foop/37/v01`–`v04` (see `README.md` §"Running specific tests").
      (2026-12-18, time not recorded)
- [x] A, B, C — one mechanism, removed: the per-read walk `cannot_be_copied_yet` and the reset of an
      outside ECONSTANIC reference are gone. A copied reference whose statement was not itself copied
      keeps it and waits; one whose statement was copied looks its label up again, or in a
      state-keeping copy is pointed at the copied statement (`FVMStorage::copied_statements`). Commit
      `d7e0fb0c`. Unit tests: `a_concluded_brane_stays_readable_beside_an_unfilled_positional_parameter`,
      `a_statement_rooted_copy_of_a_valueless_reference_waits_and_does_not_rebind`,
      `every_way_of_taking_a_brane_with_a_valueless_outside_reference_waits`,
      `a_state_keeping_copy_points_its_references_at_the_copied_statements`.
      (2026-12-18, time not recorded)
- [x] D, E — a statement cannot read itself: the read settles NK, reason "a statement cannot read
      itself" (`search_dispatch::settle_a_read_of_itself`, called first by `found_by_reference`). Both
      aborted the process before; `b = a&#1` did on `jia` too. Unit test
      `a_statement_that_reads_itself_settles_nk`. Commit `d7e0fb0c`.
      (2026-12-18, time not recorded)
- [x] Found a bug during this work, older than FOOP-37 and present on `jia`: a contexted FORWARD name
      search that reaches a statement not yet stepped panics in the scan's body check
      (`{a = 0; b = a&~c; c = 2 + 3;}`, "pre-constanic body in search candidate"; with `c = 3` it
      works). It impacts no einmo case. Pinned by the `should_panic` unit test
      `known_defect_forward_contexted_name_search_over_an_unstepped_statement_panics`, which must be
      rewritten to the ruled outcome. All OTHER test and gate requirements remain in force unchanged —
      only that one program is the accepted exception. What a forward read of an unstepped statement
      should see is the human's to rule (`docs/todo/async-fvm/design-iteration-1.md`, Q1 and Q6).
      Continuing now; see the later checkbox.
      (2026-12-18, time not recorded)
- [x] F, G and the constituent limit are RULINGS, not repairs, and behaviour is unchanged: FOOP-37 Q35
      (a callee name in call position is looked up again at each join unless the callee concluded),
      Q36 (§18a is an exception to M2; a relative index read from outside counts from the reader) and
      Q37 (a reference out of a concatenation's constituent). Each is pinned as it stands by a unit test
      named `awaiting_ruling_…`, which the ruling flips. (2026-12-24 11:15)
- [x] H, J — specification corrections: §2 `u09`, Q1, §18 mechanism block, Part IV status, FIR Impact,
      Test Plan counts (51 cases), §13, §19, §19a, §20, §21, Q26 dissolved, Q27 restated; B6 in
      `FOOP-37.moved-baselines.md` now shows both lines that move (`-34` → `-60`, `-54` → `-116`) and
      that the result would be `-90` with only the second. The comments of `r12` and `r14` claim only
      what they test; their outputs are unchanged. (2026-12-24 11:15)
- [x] K — tests the review named as missing: the concluded-brane read, a statement-level read beside a
      same-named label, every read form of §20's old table, the state-keeping copy, mutual references,
      the forward read, and the three pins above. (2026-12-24 11:15)
- [x] Promotion Review Gate — each output read statement by statement against FOOP-37 §19 and §19b.
  - [x] `foop/37/v01_concluded_brane_stays_readable` — `obj` holds a function whose positional
        parameter has no argument; `view = {d = obj.data; n = d.v + 1}` concludes `n = 6`. Every read
        of it is `6` (by name, through a copy, as a call's last statement), and again with the parameter
        written `@p`. It waited for good before the repair (finding A).
  - [x] `foop/37/v02_statement_copy_keeps_its_reference` — `waits_t`, `waits_x` print as written, with
        no NK annotation: the reference keeps `big`'s own `a`, not the `a = 77` beside the read. The
        `…_again` programs, joined behind `fancy = 10`, give `10` and `11` — `a` re-found in the copy,
        `77` never taken. `positional` and `positional_at`: `f.r` and `inc$` wait beside `p = 50` and
        the call with `{7}` gives `8`, not `51`.
  - [x] `foop/37/v03_every_read_of_a_waiting_reference_waits` — six reads of `prog.b` (name, forward
        name, tail, index, index from the end, contexted index) all wait, none gives `{b2 = 100}`;
        after `missing = 3` the same six give `b2 = 3`. `waits_as_a_call` and `waits_in_a_ufm` wait, and
        the UFM resolves after `absent = 3`. `waits_in_a_ufm` is rendered `<<<(held?b)>>>`: the renderer
        now parenthesizes a name search under a mark (commit `a200080f`), so the text parses back.
  - [x] `foop/37/v04_a_statement_cannot_read_itself` — `want_nk = a&#1` lands on its own statement: NK
        with the reason shown; `want_7 = a&#2` lands on `c`: `7`. `u = x&#2` is the statement two
        after `x`, which reads `u`: the reader is NK and `u` prints as written, waiting; the ring of
        two `@` statements settles NK at the second. **A doubt, not blocking:** `u` itself waits and is
        not NK, because its own search never finds a label; only the statement that closes the loop is.
        (2026-12-24 11:15)
- [x] The checked gate passes with the new cases and the two re-promoted `r12`, `r14` (comment edits
      only); every other checked file was restored from git after `einmo promote` re-stamped all of
      them. `verified/` is untouched. (2026-12-18, time not recorded)
- [x] Fix the forward contexted name search panic found above, or rule on it — before merge — and flip
      `known_defect_forward_contexted_name_search_over_an_unstepped_statement_panics` to the ruled
      outcome. Confirm that no einmo case covers it yet: add one when the outcome is ruled.
      Repaired to a WAIT (WOCONSTANIC, resolved only when copied; a read of itself is NK); the pin became
      `forward_contexted_name_search_over_an_unstepped_statement_waits`, einmo case
      `foop/23/forward_search_over_unfinished_statement_waits`. The in-place resolution awaits the
      scheduler change (design-iteration-2.md); see order-dependence.md. (2026-12-29 20:04:43)
- [ ] The human rules on Q35, Q36, Q37 (and confirms Q27, Q29); each `awaiting_ruling_…` test flips.
- [x] Run all tests — old and new — and make sure they all pass correctly.
      (2026-12-24 12:00; everything passes except `einmo_gate_verified`, red for cases awaiting the
      human)

## Follow-on work

- [ ] **Lookup-table ergonomics** (human, 2026-12-18): "should be easier to construct a table, then
      `value table 'lookup$` to trigger" — to be done as a future task or by a separate agent, based on
      the specifications here (FOOP-37 Q31). A read-only design study is running; its proposal will be
      linked here. Not designed or built in this FOOP.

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

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Checked the forward-name-search panic fix box: repaired to a wait, new unit tests and einmo case. Earlier entries: see `git log docs/foop/FOOP-37.plan.md`.
