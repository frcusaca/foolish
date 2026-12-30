# Async FVM with GC — design study, iteration 2

Status: a document to argue with. No code was written, nothing was built, nothing outside `docs/todo/async-fvm/`
was touched. Code read: base branch head `958a822e` (`ProtoBrane`, `Slot`, `allocate`, `revive_at` family,
`value`) and, for the stepper, the S2 cost fixes and the climb, the branch `claude/foop-37-perf-1346c51b`
(`fvm_storage/{stepper,climb,search_engine,search_dispatch}.rs`). The base head has none of the stepper, S2
or climb changes; the measurements below are on the perf branch.

Evidence tags: **[code: file:function]** read in code; **[measured: doc]** taken from a measurement document or
from a program I re-ran with an existing binary; **[inference]** my reasoning, not checked; **[guess]** a number
I cannot support.

## Findings that change the framing

- **F1 — The per-call figures in `measurements-2026-12-18.md` are half of what its own table gives.** It says
  46 steps and 44 slots per level. Its table (count-down N=16 to 64: 1,772 to 6,188 steps, 1,581 to 5,805
  slots, 48 levels) gives 92 steps and 88 slots per call. I re-ran N=16 and N=32 with the perf binary
  (`FOOLISH_STATS=1`): 1,581 and 2,989 slots, so 88 per call [measured]. The "17 GB per million iterations"
  of iteration 1 is therefore about 34 GB.
- **F2 — "Levels" in the Euler measurements are calls, and a call is about 6 path nodes.** Depth per call is
  5 (count-down), 6 (sum, Fibonacci, e6_small) [measured]. Euler 7 at depth 59,222 is about 9,900 nested
  calls, about 200 steps, 273 slots and 114 KB per call, not 19 KB per "level" [inference from
  `euler-real2/results.md` §E].
- **F3 — A search copies the WRITTEN body of what it finds, not its computed value.** `handle_found` calls
  `clone_stmt_result`, which calls `revive_constanic(body, ...)` on `foolish_children(stmt)[0]` [code:
  search_dispatch.rs `clone_stmt_result`]. Only a conclusive non-brane node is shared by pointer
  (`is_shared_by_a_copy`) [code: fvm_storage.rs]. So the computed side (`ubc_children`) of a concluded
  statement matters to a later reader only through the value chain, the NYES and the found-position, and the
  written side matters only while the statement is inconclusive. This is what makes a compact record possible.
- **F4 — Backward name scans do not look at state.** `ab_climb` and `ib_search_by_pattern` use
  `contextful_search_scan_no_body_check` with `SearchPredicate::Name` [code: search_dispatch.rs `ab_climb`]. The
  choice of target is a function of names and positions only. That is the fact that makes both a chain memo
  (section 4) and dependency scheduling (section 1) sound.
- **F5 — Mutual forward reads already give NK today.** `{a = 0; b = a&#2; c = a&#1;}` prints both `b` and `c`
  as `!! NK: a statement cannot read itself` [measured: re-run with the base debug binary]. So "a cycle of
  needs is NK" is the present answer.

## 1. The rulings as design constraints

The owner's rulings (2026-12-29, `design-iteration-1.md` Q1 to Q3):

- **C1 (readiness).** The rule is dependency readiness: "is what I need ready, and are my dependents waiting
  for me?" In a brane it can also mean before-me and after-me.
- **C2 (no skipping parents).** A descendent brane always searches its immediate and ancestral branes in order,
  without skipping a parent, for correctness; skipping needs extra work.
- **C3 (step limit).** The step limit is not part of the language and is not printed.

### 1.1 What each ruling rules out and permits

| Ruling | Rules out | Permits |
|---|---|---|
| C1 | A scheduler whose correctness is "statement i+1 starts after i concludes" and nothing else. Any collector or scheduler that frees or reorders something a still-unready dependent will read. | Starting statements in any order, provided a read waits for the statement it chose. Parallel operands, constituents, independent siblings. |
| C2 | A rule that resolves a late-bound name against only the defining or calling frame (R3 of iteration 1). A collector that drops a frame still on a live node's parent chain. | A faster algorithm that returns exactly the answer the full climb returns, with a proof. A collector that frees a frame no live node sits beneath. |
| C3 | Treating the 10,000 budget as part of results. | A budget that is fuel, differently counted under a scheduler; an unprinted alarm. |

### 1.2 What "depends on" means, per kind

Everything a search chooses by is immutable once a brane exists: statement names (`Identifier` is never
written), positions, and the list prefix before a position (lists are append-only between acts; the only
truncations, `revive_unstaying`'s `truncate(written)` and the `fc.pop()` in `revive_at`, undo an append in the
same act) [code: fvm_storage.rs `make_my_child`, `attach_shared_foolish_child`, `revive_at`,
`revive_unstaying`]. So **choosing a target needs no waiting; reading the target does.** Define the *read-wait
rule*:

> **RW.** A search that has chosen its target statement T (by names, positions and list lengths, which are
> immutable) waits until T's body is constanic, then reads it. A scan that chooses by VALUE additionally waits,
> before testing each candidate, until that candidate's body is constanic. A scan of a brane whose statement
> list is not yet complete (an anchor not yet resolved to a brane; a concatenation not yet joined) waits for the
> list. A scan never offers its own statement as a candidate.

| Search kind | Chooses by (no waiting) | Waits for | Today (FIFO), from the code |
|---|---|---|---|
| Unanchored name `x` (IB then AB) | names and positions before me, up the chain | the found T constanic | vacuous: every earlier statement is constanic when reached [code: `step_inner` order] |
| Unanchored index `#-N`, `^`, `$` | position, brane length | the T at that position | vacuous for backward |
| Anchored name `a.x`, `a?x`, `a~x` | the names in the anchor's brane | the anchor constanic (list complete, `is_waiting_anchor`), then T | anchor queued first [code: `name_search_step`] |
| Anchored index `a#N`, `a$` | position in the anchor's brane | anchor, then T | same |
| Contexted `&?x`, `&#-N` (backward) | position of the anchor's found statement (`FoolRef` in `ubc_children[1]`) and names before it | T | vacuous |
| Contexted forward `&~x`, `&#+N` | names / position after it | **T constanic. Today T may be unstepped.** | `p1`: copies the unstepped body and runs it at the reader; `o3`: panics |
| Value scans `?=v`, `~=v`, `&~=v`, `name=v` | nothing: each candidate's value is read | **every candidate passed, and the match** | backward vacuous; forward silently rejects an unstepped candidate (`p2`) |
| `@` by-reference read | names, then T | the holder is born at once (CONSTANT if the body is conclusive, else WOCONSTANIC); a reader of its VALUE waits for the held body | [code: `found_by_reference`] |
| Concatenation `A B C` | nothing | every constituent constanic and brane-like; the join then shares conclusive statements and copies the rest | queued left to right, then `populate_concat_helpers` |
| Operators, comparisons | nothing | each operand's value | operands queued left to right |

Two corners the rule needs and today's code supplies by accident:

- **Skip-self.** Under RW, `p2` (`{a = 0; b = a&~=5&#1; c = 2 + 3; d = 5; e = 99;}`) has `b`'s forward value
  scan offer `b` itself, whose value does not exist yet. Waiting would deadlock. Today the unstepped `b` simply
  fails `default_equal` and is skipped. The rule must say "never offer the scan's own statement". With that,
  the dependency reading of `p2` is `b = 5` (match `c`, then `&#1` is `d`) [inference]. (Iteration 1's
  `order-dependence.md` reached `5` without noticing the self-candidate.)
- **Cycles.** Two statements that wait on each other can never become ready. Today they settle NK through
  `settle_a_read_of_itself` (F5). The rule: a wait cycle settles NK for its members. A wait-for graph with a
  cycle check at park time (walk `waiting_on` links) reproduces `c1`.

### 1.3 The minimal waiting rule, and which checked cases change

**Claim [inference, to be confirmed by experiment G0.1].** RW changes the result of a program only if, during
FIFO evaluation, some scan meets a candidate or target whose body is still pre-constanic. For every program
without such an event, FIFO is one valid schedule of the dependency order, and RW is vacuous.

Why I believe no checked case has the event: forward contexted reads can only reach an unstepped statement if
the target brane is still under construction when the reader runs.

- 110 of the 132 suite inputs that contain a contexted operator are Euler or problem programs whose contexted
  read is the table idiom `@rows~key=…&#1` [measured: grep over `einmo_suite/input`]. `rows` is a finished
  brane found by name, so the `&#1` target (`value = …`) is already constanic (ECONSTANIC, free names). No wait.
- The other 22 (`foop/16/comprehensive.foo`, `foop/23/{comprehensive,contexted_index,contexted_search,
  contexted_value_payoff,name_value_atomic}.foo`, `foop/33/{chracterization_sequencing,comprehensive}.foo`,
  `foop/37/{comprehensive,r16,u11..u16,v03,v04,w01,w02,y01}*.foo`, `arith/overflow_in_a_loop.foo`) anchor on a
  named brane written earlier (`recipe.steps~step_1&#1`, `nums~=42&#1`) or scan backward (`?=a&#-1`). I read the
  `foop/23` ones; I did not read every file, so this is a reading, not a proof.
- Cases that would change under a PURE dependency reading for a different reason, the halt: a statement that
  follows an unsteppable one (`'K = 2; z = 1 / 0; w = 3 + 4;`, probe `o5.foo`) is not stepped today (FOOP-86
  §6.3). Pure dependency would run `w`. Checked cases where this could matter, by path:
  `foop/86/unsteppable_concat_merge`, `foop/86/unsteppable_recoordination`, `foop/33/boolean/null_char_constant`,
  `foop/33/chracterization_sequencing` (I read that the cause is the last statement in the ones I opened, so
  they probably do not change). Likewise `foop/62/infinite_loop` (`{f1 = {f1}; stuck = f1;}`): nothing follows
  `stuck`, so it probably does not change. The pin for "statements after an unsteppable one are not stepped"
  is a unit test on the pins branch, not in this tree.
- Programs that DO change, all unit pins `awaiting_ruling_*` in `fvm_storage/tests.rs`: `p1` (1 becomes 2), `p2`
  (99 becomes 5), `o3`, `o4` (panic becomes 5 and 12). `p1b`, `p2b`, `p5`, `o6`, `q1`, `q2` must NOT change; they are the
  control set.

**Experiment G0.1 settles it:** add one read-only counter, "a scan met a candidate or target whose body is
pre-constanic", bump it in `contextful_search_scan*` and `contexted_search_from_anchor`, and run
`einmo_gate_checked` printing the case name whenever it is non-zero. Any case it names is a case RW would change.
A zero over all 354 checked files turns the claim above into a measurement.

The scheduler consequence: RW is implementable without a new NYES. A search that must wait stays BRANING with a
scheduler-private "parked on T" mark and is retried when T becomes constanic (`set_nyes` is the single writer
of NYES: [code: `ProtoBrane::set_nyes`, pub(crate)]). WOCONSTANIC cannot serve, because it is terminal for
stepping: it is revived only by a recoordination copy.
