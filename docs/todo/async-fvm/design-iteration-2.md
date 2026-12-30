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

## 2. Garbage collection under "no skipping of parents"

### 2.1 What "a finished caller frame must stay walkable" really requires

A search walks the frames on the PARENT CHAIN of the searching node (`ab_climb`: `get_my_statement`,
`home_brane`, `find_stmt_index`, scan the prefix) [code: search_dispatch.rs `ab_climb`]. So a frame must stay
walkable exactly while some live node sits beneath it. Two cases:

- **A returned call.** The callee's joined brane (`ConcatHelper`) is built by `populate_concat_helpers` as
  `ubc_children[0]` of the `Concatenation`; the call's `$` or `&#1` result is a COPY of the tail body
  (`clone_stmt_result`). Nothing live sits beneath it afterwards, with three exceptions that today keep it
  alive: (a) a conclusive integer body is SHARED by pointer, and a shared node keeps its original parent, so
  its parent chain runs into the returned frame; (b) the result carries a `FoolRef` (`ubc_children[1]`) whose
  referent is the tail statement inside the frame; (c) `copied_statements` and the like are cleared per copy, so
  not an issue. Cutting (a) and (b) makes a returned frame wholly unreachable. It then needs no record at all.
- **A suspended frame** (the caller waiting for its callee, including the tail-shaped "only waiting to pass the
  value up" case). It is on the callee's chain and cannot go (C2). What can go is the bulk inside it that no
  reader of the frame can reach. That is the compact record.

### 2.2 Two link-cutters, and why each is sound

**L1. Return an integer by value, not by sharing the node.** In `revive_at`, when the node is conclusive, not a
brane, not a mark, and `value()` is an `IndepInt`, allocate a fresh `IndepInt` under `new_parent` instead of
returning the same pointer. Readers of the old shared node, checked one by one [code: the listed functions]:
`default_equal` / `as_i64` read the value (equal); `is_shared_by_a_copy` reads spec and NYES (equal);
`reference_of` compares `foolish_children(target).first()` with the held pointer, and a search to reference
never goes through `revive_at` (`found_by_reference`), so its held pointer is untouched; `is_at_or_beneath` and
`home_brane` are asked of searching nodes and found statements, never of an integer leaf [inference; shadow
check G3]. Observable difference: arena indices and `ubc_children` order, visible only in the detailed
renderer (owner question 6). Slot count per copy rises by at most one leaf where there was none, so step
counts are unchanged (a leaf IndepInt is born INDEPENDENT; copying does not step it, `initial_nyes`).

**L2. Drop the `FoolRef` unless a contexted search can read it.** A `FoolRef` is read by exactly: the
contexted search whose ANCHOR CHILD is the node that holds it (`contexted_search_from_anchor` reads
`foolish_children(ptr)[0].ubc_children[1]`); `reference_of` on that node; and `is_a_copy_made_for_a_read_of`
walking up from a pending search [code: search_dispatch.rs]. The first condition is fixed by the source: the
holder's `parent` is a `Search` or `Index` with `contexted: true`, and `parent` never changes (and a shared
child keeps its original parent, which is the original contexted node). So: keep `[1]` while the holder is
pre-constanic or its parent is a contexted search/index; drop it when the holder is conclusive and its parent
is anything else. This is iteration 1's Q7 answered by reading, not by ruling; I still ask (question 7)
because FOOP-23 calls the reference "strong".

### 2.3 The compact frame record

Not a new structure at first. The record of a suspended brane is what the existing structures hold once the
bulk is trimmed:

```
brane slot (ConcatHelper | Brane)        keeps: spec kind, nyes, parent link, foolish_children list
  statement slot S_i                     keeps: identifier (name), line_number, nyes, parent, foolish_children=[B_i]
    body slot B_i (opaque, see 2.4)      keeps: spec kind, nyes, ubc_children=[V_i]
      value slot V_i                     an IndepInt (fresh leaf), or the shared Creation, or a brane value (recursively a record)
```

Everything else reachable only through `B_i` (its written operands, its other results, `FoolRef`s, joined
helper copies, search-clone intermediates) is freed. The position index is the statement's place in the list
(already there); the home-brane link is `parent`; the climb links (`ClimbLinks`: `stmt_up`, `brane_up`,
`parent`, `depth`, `jump`) are already stored per slot in the perf branch [code: climb.rs]. A packed form
(name id, nyes, i64 per entry, no slots) would be smaller still, but statement and body POINTERS are the
currency of `FoolRef`, `reference_of`, shared statements and `is_at_or_beneath`, so packing needs virtual
statement pointers and touches every reader. Not recommended before version 1 is measured.

### 2.4 Opaque nodes

A node B is **opaque** when all of these hold (each is a check at one point, in the collector):

1. NYES is CONSTANT or INDEPENDENT (not NK: the renderer reverts an NK scalar to its written form, so its
   written tree is read; `is_shared_by_a_copy` shares constantew nodes, but NK is also printed).
2. Not `Brane`, `ConcatHelper`, `Concatenation`, `Creation`, `FoolRef`, or a mark (`StayFoolish`,
   `StayFullyFoolish`, `UnstayFoolish`): marks are reproduced from `foolish_children` by `revive_as_written` and
   `revive_mark_verbatim`, and a mark that has found nothing keeps its content.
3. `value()` ends at an `IndepInt` or a `Creation` (a creation's identity is a pointer, and a named creation's
   name is its parent statement, `get_display_name`, so the statement slot stays).
4. Its `parent` is not a contexted `Search`/`Index` (it may be an anchor whose `FoolRef` is read, and copies of
   a pending contexted search share it).
5. It is not beneath a live mark, not the body of a null-characterized statement (route checks read prior
   bodies, `check_null_const_conflict`), and its home brane has no `unsteppable_cause` (the cause statement
   "reverts to Foolish keeping its written value", a rendering read).
6. It is **generated**: allocated by a copy, join or search result, not part of the program tree the renderer
   prints. The printed tree is never trimmed in the first version: an in-flight top-level statement is printed
   as written at a step-budget cut (`render_written_operand` sends a `Search` or `Index` straight to its
   written form), and `foop/62/infinite_loop` is checked output [code: sequencer.rs `process_form`].

### 2.5 Reader by reader: does the compact record suffice?

Each reader below was read in the code; "yes" means every field it reads is among the kept fields.

| # | Reader [code] | What it reads from a concluded statement or its body | Verdict |
|---|---|---|---|
| 1 | `BraneNavigator::new` / `next_candidate` [search_engine.rs] | the brane's `foolish_children` list; each candidate's slot | yes |
| 2 | `SearchPredicate::Name`, `matches_pattern` | candidate identifier (`searchable_name`) | yes (name kept) |
| 3 | `check_body_nyes` | `foolish_children(S)[0]` NYES | yes (B kept, NYES unchanged) |
| 4 | `Value`, `NameValue` via `default_equal` | B's NYES, `as_i64`, `value()` kind, creation pointer identity | yes (V is the same integer or the same creation pointer; branes give `Unknowable` from kind alone) |
| 5 | `Index` predicate, `stmt_count`, `find_stmt_index` | list length and positions | yes |
| 6 | `contexted_search_from_anchor` | anchor `ubc_children[1]` FoolRef, referent's `home_brane`, position, brane length | yes for anchors (2.4 item 4 keeps their FoolRef); a dropped FoolRef is never an anchor's |
| 7 | `handle_found` / `clone_stmt_result` / `revive_at` share-not-clone | B's NYES and spec; shares B (or a leaf, L1) | yes. If B is NOT constantew (ECONSTANIC, WOCONSTANIC) the copy rebuilds from `foolish_children` and carried `ubc_children`: those statements are not opaque and are never trimmed |
| 8 | `found_by_reference`, `reads_by_reference`, `sift_holds_unresolved_relative_index`, `settle_a_read_of_itself`, `reference_of` | B's written tree for an unresolved unanchored `#-N` (none can lie under a conclusive node: an operator is conclusive only if every operand is, and an unresolved index is ECONSTANIC); the `ubc_children().first()` ring chain; `foolish_children(target).first() == held` | yes: B remains a slot, so pointer identity holds; ring chain ends at V; **assert in shadow** |
| 9 | `carried_result_holds_a_valueless_reference`, `carried_result_counts_by_position`, `carried_result_misses_an_explicit_reference` | walks written and result children of a carried result, looking for unresolved indexes/by-ref searches | yes by the same argument as 8, **assert in shadow** |
| 10 | `populate_concat_helpers`, `apply_null_const_rule_to_merged_stmt`, `check_null_const_conflict`, `check_recoordinated_null_const_conflict`, `check_rename_of_named_creation` | prior bodies' values; statements of constituents (shared if conclusive) | yes for opaque statements; nully-named statements are excluded (2.4 item 5) |
| 11 | `decide_brane_nyes` / `decide_nyes_due_to_children` | children NYES only | yes |
| 12 | `FirPointer::value`, `as_i64`, `settled_constanic_result` | `ubc_children.first()` chain | yes: B then V |
| 13 | `ab_climb`, `ib_search_by_pattern`, `climb_direct`, `is_at_or_beneath` | parent, jump, depth, climb links of live nodes and found statements | yes **provided no live node's parent chain passes through a freed slot** (rule in 2.6) |
| 14 | `sf_found`, `revive_mark_verbatim`, `revive_unstaying` | pointer compare of an SF's result with its written content; mark content | not served for anything beneath a mark: excluded |
| 15 | Sequencer `process_form`, `render_written_operand`, `nk_reason`, `annotate` | conclusive result renders as its value; written form for NK scalar, route 3, nameless creation, unfinished statements | yes for generated opaque nodes (never printed); **no** for printed-tree nodes (excluded) |
| 16 | `DetailedRenderer`, unit tests walking the arena, `step_until*` (matches the root's front task) | every slot | **not served**: needs collection off |
| 17 | The `Vec<FirPointer>` returned by `evaluate_arena` | the root statements | roots, kept |

**Readers the record cannot serve, and what they would need:** (16) a keep-everything mode, as
iteration 1's R4; (15) for printed nodes, the written tree, which is why they are excluded; (14) the mark
content; (7)/(9) for inconclusive statements the written skeleton, which is why only constantew bodies are
opaque. In a loop frame the inconclusive minority is small (the lookup-table rows live once, outside the
frames) [inference].

### 2.6 The reachability rule

A slot is **live** iff reachable from the roots by these edges, and may be freed otherwise:

- **Roots:** the arena root; every node on the stepper path (`StepPath`) with its `tasks`; the pointers
  `evaluate_arena` returns; in keep-everything mode, all slots.
- **E-parent:** `parent(X)`, for every live X. This is the closure that makes C2 hold: a frame on a live node's
  chain is live. (A link-only node could later be skipped in the chain by the climb links; not needed first.)
- **E-written:** `foolish_children(X)` unless X is opaque.
- **E-result:** `ubc_children[0]` of a constanic X; all of `ubc_children` of a pre-constanic X; `[1]` only per L2.
- **E-ref:** `FoolRef.referent`, `unsteppable_cause`, `tasks`.

Liveness is monotone only if no trimmed node regains a reader: a node's opacity depends on NYES, spec and parent,
all of which are final for a CONSTANT node, so a trimmed node is never "un-trimmed".

### 2.7 How to test it: poison mode and shadow mode

`FVMStorage::validate` is the single funnel for every access (`get`, `get_nyes`, `with_mut`, `foolish_children`,
`parent`, all call it) [code: fvm_storage.rs `validate`], and it already asserts generation equality ("stale
pointer"). Exactly as for the stepper:

1. **Mark-only shadow (G3).** The collector computes the dead set at intervals but frees nothing. A
   `dead: Vec<bool>` is consulted in `validate`: reading a slot that was marked dead panics. Behaviour is
   untouched, so the run is byte-identical, and every read of a would-be-freed slot over the whole suite
   (`cargo test --workspace`, `einmo_gate_checked`, the Euler small rungs) is a test failure naming the reader.
   The same run reports the census (how much is dead, and the edge kind that keeps the rest alive).
2. **Poison (G5).** Free for real: bump the generation, overwrite the payload with a trap value, never reuse.
   A read through a stored index is caught too. One hole I read: `climb.rs` stores `u32` indices and rebuilds
   pointers with `pointer_at`, which uses generation 0 [code], so after generation bumps the links must carry
   the generation or be cleared for freed slots.
3. **Reuse.** Only after poison is clean over the suite: free list, generation bump on reuse.
4. **Differential.** For L1 and L2 (which change structure, not just liveness), run each program with and without
   and compare printed output, steps and slots allocated. Programs: the 354 checked inputs, problems3, the
   Euler rungs in `docs/todo/euler-real2/small/`.

Coverage limit, stated plainly: poison finds reads that happen in the programs run. The rule's soundness argument
is the reader table, not the tests; the tests catch my misreadings.

## 3. Memory arithmetic

### 3.1 The measured base

All from `euler-real2/results.md` §E and `s1-results.md`, and F1/F2 above.
Depth per call is 5 to 6 [measured], so calls = depth / 6 [inference].

| Program | Steps | Slots | RSS | Depth | Bytes/slot | Bytes/step | Calls (depth/6) | Steps and bytes per call |
|---|---|---|---|---|---|---|---|---|
| count-down 1024 | 94,508 | 90,285 | 38.5 MB | 5,136 | 360 | 360 | 1,024 | 92 steps, 88 slots, 32 KB |
| Euler 7, 2M-step cut | 2.0 M | 2.70 M | 1128 MB | 59,222 | 418 | 564 | about 9,900 | about 200 steps, 273 slots, 114 KB |
| Euler 10 | 2.0 M | 2.15 M | 914 MB | 58,103 | 425 | 457 | about 9,700 | about 206 steps, 222 slots, 94 KB |
| Euler 12 | 2.0 M | 2.57 M | 1075 MB | 54,980 | 418 | 538 | about 9,200 | about 218 steps, 281 slots, 117 KB |
| Euler 14 | 2.0 M | 1.72 M | 745 MB | 1,254 | 433 | 373 | unwinds | |
| Euler 21 | 2.0 M | 2.31 M | 963 MB | 1,537 | 417 | 482 | unwinds | |

Flat loops (7, 10, 12) never unwind: depth is proportional to iterations. Unwinding loops (4, 14, 21) finish
an inner loop and return, so their live depth stays at about 1.2 to 6.4 thousand path nodes.

### 3.2 Cheap mechanical saving: the slot

`size_of` reasoning on 64-bit, not run (I could not build) **[inference]**:

| Field | Bytes | Why fat | Cheap fix |
|---|---|---|---|
| `FirPointer` | 16 (`ArenaId` u64, index u32, generation u32) | the arena id is per-pointer; no niche | 8 bytes (index+generation), arena id checked in debug only; halves every `Vec<FirPointer>` element, `parent`, `jump`, `unsteppable_cause` (24 as `Option`, since no niche) |
| `FirSpec` | about 120 | the `Statement` variant holds an `Identifier` inline: three `String` (72), `Characterizations` (a `Vec<String>` plus a bool, 32), a bool, plus `line_number` | `Rc<Identifier>` (8) makes `FirSpec` about 32 (next largest: `Search` with a `String` and five bools, `Concatenation` with a `Vec`); `Rc<str>` for the pattern; **one-line type change** |
| `ProtoBrane` | about 232 | spec 120, `ubc_children` Vec 24, `tasks` VecDeque 32, `alarm_reason` Option<String> 24, `unsteppable_cause` 24, two flags | `alarm_reason` and `unsteppable_cause` are rare: one `Option<Box<Extra>>` (8); `tasks` empty after conclusion: `Option<Box<VecDeque>>` (8) |
| `Slot` extras | 88 | `parent` 16, `jump` 16, `depth` 4, climb links 20, `foolish_children` Vec 24, `generation` 4 (+padding) | pointers 8 each; `ThinVec`-style lists 8 each |
| Total `Slot` | about 320 (perf branch; about 300 on the base) | | lean target about 90 |

The measured 360 to 433 bytes per slot exceeds 320: the remaining 40 to 110 is heap (every copied `Statement`
clones three `String`s, minimum allocation 32 each, so about 100 bytes per statement slot; list buffers; the
slot vector's growth) **[inference]**. So:

- `Rc<Identifier>` alone: about 120 bytes off the struct and about 100 off each statement copy, **a saving of
  perhaps 30 to 40 percent** per slot. One type change in `fvm_storage.rs`/`identifier.rs`; `FirSpec` derives
  `PartialEq`, and `Rc<T>` compares by value, so the derive survives. (Single thread only; `Arc` if workers.)
- All the fields above together: about 90 to 110 bytes per slot all-in, **about 3.5 to 4 times smaller** [guess].
  Combined with GC this is multiplicative.

### 3.3 What GC frees, per loop shape

Residual per suspended call after L1, L2, opaque trimming and lean slots. Counting from `down`: the chain of
pending nodes is the path (5 to 6 nodes per call: statement `r`, the `&#1` index, the value search, the `$`
index, the `Concatenation`, the `ConcatHelper`), plus the helper's statement slots with their trimmed bodies.
For Euler 7/10/12 the state statements per frame are about 6 (`e6_small`: `ns nq ni s q i`, so 6 statements x
(statement + body + leaf) = 18 slots) plus the path 6 plus the shared argument statements, so **about 25 to 40
slots per suspended call [guess]**.

| Shape | Today per call | After GC at 385 B/slot | After GC and lean slots (about 100 B) |
|---|---|---|---|
| Flat loop (Euler 7, 10, 12) | 114 KB (7) | 25 to 40 slots x 385 = 10 to 15 KB | 2.5 to 4 KB |
| Unwinding loop (4, 14, 21) | grows without bound | live depth only: about 1.5 k frames x 15 KB = about 23 MB | about 6 MB |

In bytes per step: flat loops go from about 564 B/step (Euler 7) to about 12 to 20 B/step (4 KB per 200
steps) [guess]; unwinding loops go to about zero net growth, because a returned frame is unreachable (2.1).

### 3.4 Does it fit in 40 GiB?

Real-bound step counts are the guesses of `euler-real2/results.md` §G (log-log fits through two or three rungs).

| Euler | Steps at the real bound | Memory today (guess x measured B/step) | With GC + lean slots | Verdict |
|---|---|---|---|---|
| 21 | 4.0e8 | 190 GB | live depth only, tens of MB | **memory solved if frames really unwind**. Time at 2.3 to 5.2 us/step is 15 to 35 minutes, longer if the per-step cost keeps growing (guess) |
| 14 | 1.4e11 | 52 TB | tens of MB | memory solved, **time is not**: 1.4e11 x 2.1 us = 3.4 days, at the 15.8 us/step the 20-minute run averaged it is 26 days. GC does not make 14 reachable; a faster `step` or a different program would |
| 7 | 3.3e8 | 186 GB | calls = 3.3e8/200 = 1.65 M; x 2.5 to 4 KB = 4 to 7 GB | fits **if** the residual estimate holds [guess]. With 385-byte slots, 16 to 25 GB: also fits |
| 12 | 3.1e9 | 1.6 TB | 14 M calls x 2.5 to 4 KB = 35 to 56 GB | marginal or not; the step count itself is uncertain by a factor 10 |
| 10 | 1.9e10 | 8.6 TB | 92 M calls x 2.5 KB = 230 GB | no |
| 4 | 7.7e7 | 29 to 37 GB | lean slots alone: 8 to 10 GB | fits with slots alone (GC would not matter much); time is 77.8 us/step, unexplained |

An observation that is only a measurement: Euler 14 ran 2.1 us/step at 2 M steps and averaged 15.8 us/step over its
20 minutes (76 M steps in 1,200 s), at depth only 1.3 k. Something other than depth grows with the run; the
arena (28.9 GB, random access) is the candidate (page faults, cache and TLB misses) **[inference]**. If so, GC
also buys time.

What is a guess, plainly: every residual per call; all real-bound step counts; the 3.5 to 4 times slot
figure; the 15.8 versus 2.1 explanation. What is measured: the bytes per slot and per step, the depth, and the
per-call slot counts of count-down.

## 4. The cost of the climb without skipping a parent

### 4.1 Where the cost is

On the perf branch every null-characterized name (`'True`, `'eq`) already takes a direct path with a shadow check
[code: climb.rs `climb_direct`; measured: `climb/results.md`, 100 percent of null searches]. What remains is
class (b), a late-bound name found far up: Euler 7 n=500, 224,024 searches, 105.8 M climb iterations (472 levels
each); Euler 10, 197,519 searches, 62.7 M [measured]. Per-step cost is 11.7 to 15.3 us at depth about 58 k
against 2.1 to 2.3 us for Euler 14 and 21 at depth about 1.4 k [measured]; the difference is the climb [inference
from the counters: 18 to 26 climb levels and 43 to 63 pattern matches per step].

### 4.2 A per-brane name index is not enough

An index makes the scan INSIDE one frame O(1), but frames are small (about 6 statements), so the scan is not
the cost; the number of frames is. It also does nothing about the walk. Skip it.

### 4.3 The chain memo (every parent is consulted logically)

`ab_climb` from brane `c` is the recurrence

```
query(c, N):  st = get_my_statement(c); if st == c: None
              pb = home_brane(st);  idx = find_stmt_index(pb, st)
              if idx > 0 and name-scan(pb, positions 0..idx, N) hits S: Some(S)
              else if pb == c: None  else query(pb, N)
```

[code: search_dispatch.rs `ab_climb`]. Memoize `query(c, N)` for plain names `N` (`search_engine::plain_name`),
storing the found statement pointer (its NYES is read live, as the loop does). A search from the deepest frame
scans its own few prefix positions, then asks its parent frame's memo: O(statements in one frame + 1) instead of
O(depth). The first search for a name from a deep frame fills the memo for every frame it passes, once.

**This is not skipping a parent.** The memo is the same function, evaluated once per (frame, name) and reused; the
answer for every frame is exactly what the loop would compute there. C2 asked for correctness, and the proof
obligation is that `query(c, N)` depends only on inputs that never change:

1. `get_my_statement`, `home_brane`: parent links and node kinds, fixed at allocation (`parent` is never
   written; a `FirSpec` variant never changes) [code: climb.rs module doc, F2 of its proof].
2. The scanned prefix `0..idx`: the list is append-only between acts; `idx` is the FIRST position of `st`, and a
   later append cannot move a first occurrence. The two removals (`revive_unstaying` truncate, `revive_at` pop)
   undo an append in the same act. So at the time any search runs, the prefix is as it will be forever
   **[inference from reading; the one thing to assert]**.
3. Names: a `Statement`'s identifier is never written. The scan is `no_body_check`, so NYES is not read.
4. `matches_pattern` is a pure function; the cache is only speed.
5. The home brane of a statement is a `Brane` or `ConcatHelper`, never a `Concatenation` (whose statement count
   changes when it joins) [inference: a statement's parent is always one of the two; to be confirmed with
   `FirCursor::is_brane_like`]. If a `Concatenation` ever is `pb`, do not memoize the level.

Regular-expression patterns (anything `plain_name` rejects) use the loop; they are not in any Euler program.

Shadow check, as for the direct path: in debug builds compare every memo answer with the walk over the whole
suite; `FOOLISH_CLIMB=reference` turns it off. Memory: store the memo inside the brane's slot (`Option<Box<small
map>>`) so it dies with the frame under GC; about 24 bytes per (frame, name), a few names per frame, so a small
fraction of the frame itself. No invalidation is ever needed (items 1 to 4), except that freeing a slot drops its
entries and a key pointer carries its generation.

Expected effect [guess, from the counters]: Euler 7 n=500 climb iterations 105.8 M to about 1 M; the 11.7 to 15.3
us/step of the flat loops falls toward the 2 us/step of the flat-depth programs, about 5 to 7 times faster per
step. It does not change steps or slots.

### 4.4 Interaction with the rest

The memo needs the intermediate frames alive (they are on the chain, 2.6), which is exactly the case where C2
forbids freeing them. The memo, GC and the compact record compose; none of them changes which statement a name
resolves to.

## 5. Parallelism under dependency readiness

### 5.1 Honest census: mostly one chain

In the Euler programs the statements of one iteration form a short DAG and the iterations form a chain. For the
six-state loop of `e6_small.foo` (`{ns = s + i; nq = q + i * i; ni = i + 1; s = ns; q = nq; i = ni} go`): `ns`,
`nq`, `ni` depend only on the previous frame's values, so they are independent of each other (width 3); `s`,
`q`, `i` each depend on one of them (width 3); the next iteration's `ns` needs this iteration's `s`. The critical
path per iteration is: join, `ns`, `s`, the comparison and row selection for the next call. Of roughly 170 slots
and about 200 steps per iteration, I would guess a third is parallelizable with width 3 [guess], so the best
Amdahl speedup is about 1.3 times. Each act is 1 to 2 us, and handing a task to another thread costs about the
same order, so I expect a net loss on these programs [inference]. The comparison `{i, n, 'gt}` has two
independent operand statements (`i`, `n`), but each is one search plus one small copy.

Where parallelism pays, because the work is large AND independent:

| Shape | Why independent | Example (path) |
|---|---|---|
| Two or more heavy calls as siblings | neither reads the other; the read-wait rule makes a later reader wait | a brane `{s1 = ({…} sumA)$; s2 = ({…} sumB)$; total = s1 + s2}`; none in the suite that I know (X: ask the owner) |
| Constituents of a concatenation | the join waits for all, but each constituent runs independently | `({n = a} f) ({m = b} g)` style |
| Operands of an operator or comparison that are calls | operands queued left to right today | `(f)$ + (g)$` |
| Lookup-table rows | **never run unless selected**: `@rows~key=…&#1` copies only the selected row, so there is nothing to parallelize and nothing wasted | `docs/todo/async-fvm/probes/down.tpl` |

Euler 21's `da = ({n = a; …} d)$; dda = ({n = da; …} d)$` is a dependent pair (`dda` needs `da`).

**Do not build before measuring:** record, for each act, which node it acted on and which statement each search
waited for (one log line per act), build the DAG offline, and compute work T1 over critical path T-infinity. If
T1/T-infinity is under 2 for the Euler and problems programs, stop (experiment G0.4).

### 5.2 A minimal ready-queue design reusing the resumable path

The stepper's `StepPath` is a stack of `(node, scope)` from the root to the node whose turn it is
[code: stepper.rs; s1-results.md]. It is the degenerate ready queue: one worker, last-in-first-out, a parent
parked while its front task runs. Generalize in three steps, each testable alone:

1. **Parking.** Add `Parked: HashMap<FirPointer, Vec<FirPointer>>` (waiters by awaited statement). A search that
   must wait (RW) stays BRANING, registers on T, and the path pops past it as if its front task were pending.
   When T's NYES becomes constanic (`set_nyes`), its waiters are pushed back. One worker, LIFO, still yields
   today's order for any program with no forward read (the parking never triggers), so step parity holds, and
   the shadow descent can stay.
2. **Several ready nodes.** Replace the stack by a deque of paths. With one worker and random pick among
   independent ready nodes, run the schedule fuzzer (G8): results must equal FIFO's on programs without
   forward reads, and equal the dependency reading on those with.
3. **Workers.** Only after the DAG measure says it pays.

### 5.3 The arena problem

Every act takes `&mut FVMStorage` and may write beyond its subtree: `set_unsteppable_cause` on the home brane
(a halt couples sibling statements), `has_references`, `copy_in_progress`, `copied_statements`, `touch()`, the
slot vector itself (growth reallocates) [code: fvm_storage.rs]. One `&mut` means one worker. Two routes, both
large: per-worker slot chunks with reserved index ranges and `UnsafeCell`-style access, with settled statements
frozen and read lock-free and in-flight ones owned by one worker; or message passing with copy-out, which
Foolish already does at every use. Both need the global fields made per-act (iteration 1's C5) and the halt
turned into an explicit message. Not worth building now; the halt ruling (question 3) must come first.

### 5.4 Not worth building

Threads for the Euler loops; `async fn`/futures (iteration 1 D3); a speculative scheduler that starts later
statements before they are demanded (Foolish is eager and an unused statement's effects are visible: a halt,
an alarm); dependency tracking for backward reads (they never wait).

## 6. Staged plan, smallest first

Each stage keeps printed output, step counts and slots allocated identical unless it says otherwise.

| Stage | Change | Equivalence check | Acceptance measurement |
|---|---|---|---|
| **G0** (read-only counters and a census, no behaviour change) | G0.1 counter "a scan met a pre-constanic candidate", printed with the case name; G0.2 per-`FirSpec`-kind slot histogram per call of count-down and `e6_small`; G0.3 a test printing `size_of::<Slot>()`, `ProtoBrane`, `FirSpec`; G0.4 per-act log for T1/T-infinity | output and steps byte-equal | G0.1 names every checked case the read-wait rule would change (expect none); G0.2 turns the 25 to 40 residual slots guess into a number; G0.3 replaces section 3.2's inference |
| **G1** `Rc<Identifier>` (and `Rc<str>` pattern) | type change | whole suite; RSS | `FirSpec` about 32 bytes; RSS per slot 385 down to about 270 on count-down 1024 and Euler 3 [guess] |
| **G2** chain memo for plain names | section 4.3 | debug shadow check against the walk over the suite; `FOOLISH_CLIMB=reference` | Euler 7 n=500: climb iterations 105.8 M to under 2 M, time 80 s to about 15 s [guess], steps and slots equal |
| **G3** mark-only collector, read-assert in `validate`, census | section 2.7 item 1 | byte-equal, zero read-of-dead panics over the suite | dead fraction at the end and at unwinds for count-down 1024, Euler 14 and 21 rungs; names the edge keeping the rest alive |
| **G4** L1 and L2 (value-return for integers, drop unreadable `FoolRef`) | section 2.2 | with/without differential on 354 checked inputs, problems3, Euler rungs: output, steps, slots | after unwinds the dead fraction reaches near 100 percent (a returned frame unreachable) |
| **G5** free with poison, then reuse | generation bump, free list, fix `pointer_at` generation in climb links | poison clean over the suite, then reuse clean | Euler 21 `a` below 1000 (13.1 M steps, 6.5 GB today) and Euler 14 below 1000 (9.7 GB): peak RSS flat, not growing with steps |
| **G6** opaque trimming inside suspended frames | section 2.4 and 2.5 | poison over the suite | Euler 7 n=500 RSS 1.6 GB down by at least 5 times [guess] |
| **G7** read-wait rule, single worker (after the owner rules on questions 1 to 3) | parking, cycle NK | the six control probes unchanged; `p1`, `p2`, `o3`, `o4` become einmo cases; every other checked case byte-equal | G0.1's list is empty or each listed case is reviewed one by one |
| **G8** ready queue with one worker and schedule fuzzing | random legal orders | equals FIFO or the dependency reading | none beyond equality |
| **G9** workers | only if G0.4 shows more than 2 times | | |

Order rationale: G0 to G2 are cost and measurement with no semantic risk; G3 to G6 follow iteration 1's argument
that collection is independent of scheduling and fails loudly when wrong; G7 onward waits for rulings.

## Owner's questions for iteration 3

Written for you to answer with a word each. Programs are in `docs/todo/async-fvm/probes/`.

- [ ] **1. Reading a statement that comes later in the same brane.** In `p1.foo`, `{x = 1; a = 0; b = a&#3; x = 2; c = x;}`
  the line `b = a&#3` reads `c = x`, two lines later, which has not run yet. Today `b` copies `c`'s code and runs
  it at `b`, so `b = 1`. If a statement waits for what it reads, `b` waits for `c` and gets its result, `b = 2`.
  Which is the language? The same choice decides `p2.foo` (99 today, 5 if waiting) and turns the crash in
  `o3.foo` (`b = a&~c`) into `b = 5`. (Pinned as `awaiting_ruling_*` in `foolish-ubca2/src/fvm_storage/tests.rs`.)
- [ ] **2. A value search must skip its own line.** In `p2.foo`, the forward value search starts after `a` and
  passes `b`, the statement it is written in. To wait for everything it passes, it must be told never to wait
  on its own statement. OK to state "a search never offers its own statement"?
- [ ] **3. Do independent statements keep running after a stuck one?** In `o5.foo`, `'K = 2` conflicts with
  `'K = 1`; today the brane stops and `w = 3 + 4` is shown unstepped. By dependency alone `w` is independent and
  could run (`w = 7`). FOOP-86 section 6.3 says the brane halts. Keep the halt? The same question for a statement
  that never finishes, as in `foolish-ubca2/einmo_suite/input/foop/62/infinite_loop.foo`.
- [ ] **4. Two statements waiting on each other.** `{a = 0; b = a&#2; c = a&#1;}` gives NK for both today
  ("a statement cannot read itself"). Is NK for a cycle the intended answer?
- [ ] **5. What does the program print when the step budget runs out?** Today it prints every unfinished
  statement as written, with the finished parts as they stand. Freeing finished sub-results inside the
  unfinished top-level statement would print less detail. I keep the printed program tree untrimmed so that
  nothing changes (`foop/62/infinite_loop` stays as checked). Is that enough, or may the cut-off tree differ?
- [ ] **6. May the debug view differ when memory is being freed?** `foolish-cli step` and the detailed
  renderer show every node, and returning an integer by value changes node numbers. May they differ, or must
  freeing be switchable off for them (I propose: off by a flag, and the default decided by you)?
- [ ] **7. May a `FoolRef` that no contexted search can ever read be dropped?** FOOP-23
  (`docs/foop/FOOP-23.md`) calls it a strong reference. I read that only a contexted search whose anchor is that
  node can use it, so dropping it changes no result; but it is your wording.
- [ ] **8. Is returning a number by value (a fresh copy of the integer, rather than the same node) acceptable?**
  Pointer sharing of conclusive integers is not language-visible as far as I can read, only arena-visible.
- [ ] **9. Do you have programs with big independent parts?** Two long calls side by side in one brane, or
  `(f)$ + (g)$` with heavy `f` and `g`. The Euler programs are one long chain, so parallel workers would not
  speed them up; I need examples that would, before measuring (stage G0.4).
- [ ] **10. Regular-expression names in ancestral searches** (a pattern with `.`, `*`, `[` and so on) are not
  covered by the chain memo. Do real programs use them, or only plain names?

## Where to look

Section 1.2 and 1.3 give the waiting rule and the changed programs; 2.5 is the reader-by-reader table; 2.6 the
reachability rule; 2.7 the test modes; 3.4 the fit table; 4.3 the memo and its soundness items; 5.1 the census;
6 the stages; and the owner's questions follow it. F1 and F2 at the top correct earlier figures.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: the second design iteration (rulings as constraints, the read-wait rule, the compact frame
record and reachability rule, memory arithmetic, the chain memo, a parallelism census, a staged plan, ten owner
questions).
