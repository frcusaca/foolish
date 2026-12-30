# Integration report: the stepper and search-cost branch on the work branch (2026-12-31)

Branch `claude/foop-37-perf2-1346c51b`: the work-branch head `3e8f5038` (FOOP-37, nesting limit) with
`claude/foop-37-perf-1346c51b` merged in (resumable stepper, search-cost fixes, direct resolution of one-statement
apostrophe names). Nothing was pushed. This report is evidence for the owner's merge decision.

## Recommendation: SAFE TO MERGE on correctness; one speed regression to know about (Euler 19)

* **No regression and no stepper-equivalence bug was found.** Over 47 192 oracle programs the integrated binary (A)
  agrees with the plain work branch (C) byte for byte on every program except 76, and on those 76 A is right and C
  alarms (class i). Classes (ii) A worse, (iii) both wrong differently and (iv) other: **0, 0, 0**.
* The resumable path never diverged from the old root descent: not in the debug-build shadow check over the whole test
  suite, not over the whole corpus (three further configurations, below), not in the 8 real-bound Euler runs.
* **One thing is worse than recorded: Euler 19 takes 61.3 s here against 35.3 s recorded** (same answer, same 680 727
  steps, half the memory). The perf branch's own binary measured the same day takes 33.7 s, so it is not machine
  noise: it comes from the work-branch changes since the perf branch was cut, meeting the perf branch's search code
  (section F). Not a correctness matter. All other Euler times are equal or better.
* One stale sentence for the owner: `README.md` "Limits today" still says the stepper has a depth limit of 100. That
  holds only for `FOOLISH_STEPPER=reference`; the default path has no depth cap (runaway guard 1 000 000 levels).
  I did not edit the README (the owner has not decided to merge).

## A. What merged, and the conflicts

`git merge claude/foop-37-perf-1346c51b` (merge commit `2932221d`). Five files conflicted; every conflict was resolved
toward keeping both sides.

| File | Conflict | Resolution |
|---|---|---|
| `fvm_storage/stepping.rs` | Work branch: step cap is a bare `MAX_STEPS` and the alarm is the count-free `STEP_BUDGET_ALARM` (`step budget exhausted`, owner's ruling 2026-12-29). Perf branch: `DEFAULT_MAX_STEPS`, `default_step_budget()`, `step_to_constanic_with_budget`, `--max-steps`, stats. | Kept the perf branch's configurable budget and the work branch's alarm text. The perf code still computed an unused `last_step` count and its doc said the banner prints the budget; both removed (a raised budget now changes no printed text). `evaluator.rs` doc and `stepper_tests.rs::step_budget_is_configurable_and_the_default_is_unchanged` (it expected `Iteration exceeded 4`) updated to the count-free alarm. |
| `fvm_storage.rs` | Re-export line: work branch `STEP_BUDGET_ALARM, step_to_constanic`; perf branch `#[cfg(test)] step_to_constanic`. | `pub(crate) use stepping::STEP_BUDGET_ALARM;` plus the `#[cfg(test)]` re-export. |
| `fvm_storage/tests.rs` | Both sides added the d1 test `a_parameter_forwarded_under_its_own_name_reads_the_callers`; the F2b doc comment differed; the work branch added the `step_bounded` tests at the end, the perf branch added the nested-call pin test. | One copy of the d1 test (work branch's wording of the F2b comment); kept both the `step_bounded` block and `the_nested_call_pin_from_euler_21_gives_220`. Checked: no duplicate test names remain. |
| `docs/foop/FOOP-37.md` | Work branch: "final rule for (c)" paragraph; perf branch: "limit of the exception" paragraph; two single-entry Last Updated logs. | Both paragraphs kept (the older limit first, then the final rule that subsumes it); one Last Updated entry covering both. |
| `docs/todo/async-fvm/README.md` | Index rows of `design-iteration-2.md`/`order-dependence.md` against `s1-results.md`; Last Updated. | All rows kept, one Last Updated entry; row added for this report. |

One post-merge test change: `climb_tests::climb_links_are_the_step_the_climb_takes` asserted `nodes > 1000` as a floor
against an empty loop; the count is 957 on the merged tree (the system brane is smaller on the work branch). Floor
lowered to 500, with the number in the message and a comment; the assertion that matters (equality of the climb link)
is unchanged.

## B. Test results (merged tree, debug/test profile, SHADOW CHECK on)

* `cargo build --workspace`: ok. `cargo fmt --all --check`: exit 0 (only the nightly-option warnings).
  `cargo clippy --no-deps -D warnings -p foolish-ubca2 -p foolish-parser --all-targets`: exit 0
  (`/home/agent/diskreport/perf2-clippy.txt`).
* `cargo test --workspace --no-fail-fast` (`/home/agent/diskreport/perf2-test.txt`): foolish-ubca2 lib 347 passed and 2
  failed: the node-count floor above (repaired, now passes) and `einmo_gate_verified` (red exactly as on the work
  branch: the cases await the human; no `verified/` file touched). `einmo_gate_checked` and `einmo_gate_output` pass.
  Every other crate passes. The debug-build shadow check ran on every step of every einmo case and unit test (including
  the nested-call, self-mention, sibling, key-NK, head/tail, no-panic and rule (c) work added since the perf cut):
  **no shadow divergence**.

## C. Differential over the oracle corpus

Corpus: round 1 (`docs/todo/oracle/gen.py`) and round 2 (`docs/todo/oracle2/gen.py`, 16 families), seeds 5001 and 7001,
700 per family: 12 600 + 12 600 + 11 009 + 10 983 = **47 192 programs**. Each program was run with `timeout 20`, default
`--max-steps`, release binaries, classified by each round's own `run.py` logic. Configurations:

* **A** integrated, default. **B** `FOOLISH_STEPPER=reference` (old root descent, depth cap 100).
* **C** plain work branch `3e8f5038`, release build from a separate clone (the old debug binary was not used: it may
  predate the head; release and debug print the same on this corpus, see E below).
* Extra equivalence probes: **Bp** `FOOLISH_STEPPER=reference FOOLISH_MAX_DEPTH=1000000` (old descent with its cap
  lifted); **D** the integrated release binary with `FOOLISH_SHADOW=1 FOOLISH_MAX_DEPTH=1000000` (the shadow check
  forced on in a release build, comparing the path with an uncapped reference descent on every step; every program
  of the corpus, stats confirmed `shadow_compared` = steps, `shadow_skipped` = 0); **E** the integrated DEBUG binary
  (debug assertions, shadow on by default).

Class counts per configuration (A and the differences against it; "refused" = exit 1 with a parse error, which the
oracle's classifier files as PANIC; there were **0 panics** (`panicked` in stderr), **0 aborts, 0 timeouts** in any
configuration):

| Class | A | B | C | Bp | D | E |
|---|---|---|---|---|---|---|
| MATCH | 45 272 | 45 196 | 45 196 | 45 272 | 45 272 | 45 272 |
| RESOLVED (waited, later shows the value) | 169 | 169 | 169 | 169 | 169 | 169 |
| ALARM (step budget) | 191 | 267 | 267 | 191 | 191 | 191 |
| NK | 1 242 | 1 242 | 1 242 | 1 242 | 1 242 | 1 242 |
| WRONG | 8 | 8 | 8 | 8 | 8 | 8 |
| refused as nesting too deep (`st`, exit 1, listed as PANIC) | 310 | 310 | 310 | 310 | 310 | 310 |

(The 289 programs of family `ix` that exit 1 with `index literal out of range` are expected MATCH in every column.)

### Defects first: classes (ii), (iii) and A-versus-B

* **(ii) A worse than C: 0.**
* **(iii) both wrong and different: 0.**
* **(iv) other: 0.** Output text (stdout + stderr, md5) of A and C is identical on 47 116 of 47 192 programs.
* **A versus B: 76 differences, all one cause, all by design, none a stepper-equivalence bug.** Every one is a
  round-2 `st` program (a flat sum of about 110 or more terms; 37 in seed 5001, 39 in seed 7001) where the reference
  prints `ALARM: step budget exhausted` and A prints the oracle value (reduced: `docs/todo/oracle2` family `st`,
  e.g. `st-5001-25`, `r0 = 8 + 1 + 6 + ...` with 120 terms; the tree is about 120 levels deep). What the
  reference does at depth above 100: `step_inner` declines to descend past `MAX_DEPTH = 100`, so that step does nothing,
  every later step is the same no-op, and the loop runs to the 10 000-step budget and alarms. That is why B has
  exactly C's alarms. **With the cap lifted (Bp) the reference is byte-identical to A on all 47 192 programs**, and the
  forced release shadow check (D) found no step on which the path and an uncapped descent choose differently.
  Therefore the whole A/B difference is the removed depth cap.
* A versus Bp, A versus D, A versus E: **0 differences** (identical class and identical output text on every program).

### Counts by class, A against C

| Class | Programs | Meaning |
|---|---|---|
| identical output | 47 116 | includes every pre-existing defect below, unchanged |
| (i) A better | 76 | C alarms (cap), A concludes with the oracle value; all `st`, the same 76 programs as A versus B |
| (ii) A worse | 0 | |
| (iii) both wrong, differently | 0 | |
| (iv) other | 0 | |

Unchanged defects (identical on A, B, C; none introduced by the merge): 8 WRONG (family `cn`, D1 of round 1); 1 242 NK
(family `nv`, D5 of round 2: a value search stops at an NK statement); 191 ALARM (round 1 `cn`, `cr`, `r2`: the
step budget; round 2 `st`: sums that need more than 10 000 steps); the oracle's known `RESOLVED` waits.

## D. Speed on the corpus (release against release)

All programs are tiny (median 6.7 ms, mostly process start), so the corpus is a start-up test, not a stepper test.
Three alternating repetitions, 12 workers, whole corpus of 47 192 programs:

| Binary | wall (3 runs) | summed per-program time | mean per program |
|---|---|---|---|
| A integrated, release | 32.7 s, 32.4 s, 32.5 s | 375.4 s | 7.95 ms |
| C plain work branch, release | 33.6 s, 33.6 s, 33.5 s | 386.3 s | 8.18 ms |
| B (A with the reference stepper) | | 387.8 s | |

A is 3 % faster in wall time. By family the only differences are `st` (59.5 s against 63.4 s, the 76 cap alarms
that C spends 10 000 steps on) and `cr` and `r2` (10.5 and 10.4 s against 13.0 and 12.7 s, the search-cost fixes).

## E. Debug build

Debug-build output equals release output on all 47 192 programs; no panic, no shadow assertion. (Overflow in debug is
settled NK by the language, not a panic.)

## F. Euler at the real bounds (release A, `ulimit -s unlimited`, `--max-steps 100000000000`)

| Euler | Answer | Reference | Time now | Recorded (`euler-real2/results.md`) | Steps (equal to recorded) |
|---|---|---|---|---|---|
| 1 | 233168 | 233168 | 0.53 s | 0.68 s | 217 188 |
| 2 | 4613732 | 4613732 | 0.03 s | 0.02 s | 8 286 |
| 3 | 6857 | 6857 | 3.65 s | 3.85 s | 315 714 |
| 5 | 232792560 | 232792560 | 0.06 s | 0.04 s | 13 430 |
| 6 | 25164150 | 25164150 | 0.08 s | 0.07 s | 21 718 |
| 9 | 31875000 | 31875000 | 0.17 s | 0.20 s | 53 273 |
| 15 | 137846528820 | 137846528820 | 0.02 s | 0.00 s | 4 095 |
| 19 | 171 | 171 | **61.3 s** (172 MB) | 35.3 s (327 MB) | 680 727 |

All eight answers match `ref.txt`. Times for the programs that run under 0.2 s are within measurement noise of the
recorded ones. The nested-call pin `docs/todo/nested-call/top_statement_with_nested_call_in_loop.foo` gives `want_b`
284 and all five others 220. Euler 21 in its original form `p21_orig.foo` at small rungs (bound replaced): 504 below
300 in 4.5 s and 504 below 1000 in 53.7 s, equal to `reference.py` (504, 504); on the earlier tree it was -34 and -530.

**Euler 19 slower: evidence.** The perf branch's own release binary (built 13:52 the same day) takes 33.7 s and 325 MB
on `p19.foo`; the integrated binary 61.3 s and 172 MB. Identical steps (680 727), identical `pattern_matches` and
`climb_branes`; slots halve (738 863 to 356 280) and `copied_nodes` falls from 1.16 M to 0.45 M, because the work
branch now copies a result that is also a written child once. `FOOLISH_STATS=acts`: Index acts 10.9 s to 23.2 s, Search
acts 22.5 s to 36.4 s. Sixteen stack samples (gdb-driven, symbols build): 13 of 16 sit in
`search_dispatch::sift_holds_unresolved_relative_index` (called by `reads_by_reference` through `found_by_reference`
in `handle_found`) or in its `HashSet<FirPointer>` (SipHash, rehash growth). That function is the perf branch's
S2 fix 2 (a visited set); it is the same code on both binaries, so the extra cost is what reaches it from the work
branch's changes. I tried reordering `carried_result_mentions_an_enclosing_statement` (the parent-chain walk) first:
no effect (59 s), reverted. Candidate fixes, untested: a cheaper hasher or a reused visited set for that sift, or
remembering its answer per statement. Not done: it is a speed matter, and the answer is right.

## G. Cleanup

`/yolo/target/foolish/foop-37-perf2`, `/yolo/target/work` (the build directory the wrapper chose for the separate
clone) and `/yolo/tmp/perf2` (clone, corpora, results, Euler outputs) are deleted when this report is committed.
Generators, runners and results are reproducible from `docs/todo/oracle/` and `docs/todo/oracle2/`
(`gen.py SEED 700 DIR`, `run.py DIR` with `FOOLISH_CLI`); the per-program runner I used only adds timing and the
config environment.

## H. Euler 19 speed restored (the sift)

**Cause.** `sift_holds_unresolved_relative_index` (`search_dispatch.rs`), reached from `reads_by_reference` (its
third clause: reader and found statement in the same brane), which `found_by_reference` asked TWICE per find, once
through `settle_a_read_of_itself` and once itself. The sift walks `foolish_children`, and a resolved search holds
the copy it took there, so a statement such as `nday = nextˍfirst` or `nsundays = sundays + ...` reaches 5 000 to 17 000
distinct nodes (121 M nodes in the first 10 000 calls, 18 s of them in the sift, the answer `false` every time),
at about 150 ns a node: a `HashSet<FirPointer>` (SipHash, rehash growth, cache misses). The perf branch had the same
sift; the work branch makes more finds reach it. Not a new call site: counters showed `reads_by_reference` from
`settle_a_read_of_itself` and from `found_by_reference` in equal number (every find).

**Fix (no result changes).** (1) `found_by_reference` keeps the answer `settle_a_read_of_itself_memo` computed and
does not ask again: the state is unchanged when the settle returns `false` (the sift is a pure read), so the two
questions have one answer. (2) The visited set is a stamp per arena slot in a reused thread-local table (a new walk
takes the next stamp; no clearing, no allocation but the stack). The walk, its order and its early exits are
unchanged. Not done: memoising the answer per statement, since a found statement's body need not be constanic and
its subtree can still change.

**Proof of equality.** A debug-build shadow check ran the old hash-set sift beside the new one on every call and
asserted equal answers; `cargo test --workspace --no-fail-fast` ran green under it (only `einmo_gate_verified`
fails, as before). Removed afterwards. Unit tests added (resolved or NK index is not unresolved; mark reuse across
walks and arenas); the five older sift tests pass before and after.

| Program | Result | Before | After |
|---|---|---|---|
| Euler 1 (p01) | 233168 | 0.52 s | 0.37 s |
| Euler 3 (p03) | 6857 | 3.62 s | 2.35 s |
| Euler 9 (p09) | 31875000 | 0.15 s | 0.13 s |
| Euler 15 (p15) | 137846528820 | 0.00 s | 0.00 s |
| Euler 19 (p19) | 171 | 60.9 s (171 MB) | **9.8 s** (164 MB) |
| count-down 1024 | 0 | 0.26 s | 0.29 s (noise) |
| fibonacci 16 | 987 | 0.21 s | 0.19 s |

Outputs of p01, p03, p09, p15, p19 equal the recorded `.out` files (STATS and time lines excluded); p19 steps 680 727,
slots 356 280, `copied_nodes` 445 569, as on the integrated branch. Faster than the performance branch's 33.7 s as
well, because that branch also paid the second sift per find.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Added section H: the Euler 19 slowdown traced to the unresolved-relative-index sift (asked twice per find,
hash-set visited set) and fixed without changing any result; before/after table.
