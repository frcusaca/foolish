# Async FVM with GC — design study, iteration 1

Status: a document to argue with. No code was written and nothing in the repository was touched.
Code read: worktree `foop-37-deferral-by-use-case` (`foolish-ubca2/src/fvm_storage.rs`,
`fvm_storage/{stepping,search_dispatch,search_engine,compiler}.rs`, `sequencer.rs`, `evaluator.rs`).
Programs were run with the prebuilt snapshot; they are beside this file (`o*.foo`, `p*.foo`, `q*.foo`,
`e6_small.foo`).

Evidence tags used throughout: **[V]** read in the code (file and function cited), **[R]** observed by
running a program, **[D]** stated in a FOOP/README, **[I]** my inference, not checked.

## Five findings that change the framing

- **F1 — Nothing in the VM waits for a sibling; correctness rests on FIFO order alone, and three
  different things happen when a scan meets an unstepped statement.** The stepper brief says "today a
  search over a pre-constanic statement waits". It does not [V]. A forward `&` search already reads
  later, unstepped statements, and the result depends on their being unstepped [R: `p1`, `p2`], or the
  VM panics [R: `o3`]. `p1` is a counter-example to "results are independent of scheduling order".
- **F2 — The call stack is the scope chain.** A callee's late-bound free names resolve by climbing
  through every caller frame [R: `q1`; V: `ab_search_by_pattern`]. A finished caller frame is therefore
  still on the callee's search path and cannot simply be discarded, and after the re-descent is removed
  each such lookup still costs O(depth), so a loop stays quadratic.
- **F3 — The brief's path rule "perform the parent's pop in the same step" contradicts `step_inner`**,
  where popping a constanic front task is a whole step [V]. Step counts are not in einmo output [D,
  checked], but the 9999 cap is (one checked case, two sequencer unit tests), so step parity matters.
- **F4 — Two incidental defects found, not fixed:** a contexted forward name search over an unstepped
  non-literal statement panics (`o3`, `o4`); `b = a&#1` overflows the native stack (`p3`).
- **F5 — Recommendation in one line:** explicit resumable path first (exact step parity, shadow-checked),
  then cost fixes, then a narrow GC rule ("a conclusive integer-valued node is opaque"), and parallelism
  last, only after the owner rules on F1 and F2.

The sections are **D1**–**D7**, matching the seven items requested. Owner questions are **Q1**–**Q9**
(checkboxes, in D7). Experiments are **X1**–**X7**.

---

## D1 — How evaluation proceeds today

### D1.1 State

| Where | What | Citation |
|---|---|---|
| Node (`ProtoBrane`) | `spec`, `nyes`, `ubc_children`, `tasks: VecDeque`, `alarm_reason`, `unsteppable_cause`, `helpers_populated` | `fvm_storage.rs` `ProtoBrane` [V] |
| Slot | `parent`, `foolish_children` (written topology), `generation` (always 0, slots never reclaimed) | `Slot`, `allocate` [V] |
| Arena-global | `has_references` (set by compiler for `@`, and at run time by `found_by_reference`), `copy_scope` (set for the duration of one copy) | `FVMStorage` [V] |
| Driver | only the loop counter in `step_to_constanic` | `stepping.rs` [V] |
| Recomputed every step | `ArenaScope { current_statement, current_brane, has_ancestral_sfm, under_sff, under_ufm }`, a pure function of the path from the root | `step_inner` [V] |

A node is already an explicit state machine: its `nyes` (PREMBRIONIC / EMBRYONIC / BRANING) is the
program counter, `tasks` is what it waits for, and `helpers_populated` is one extra phase bit for a
concatenation. No continuation lives on the native stack between steps. This is the single most helpful
fact for everything below.

### D1.2 What a step is

`FirPointer::step` calls `step_inner(root, default scope, 0)` [V]. One step performs exactly one of:

1. **Nothing** — depth > `MAX_DEPTH` (100).
2. **Halt** — the first node on the descent with an `unsteppable_cause` and not yet NK: clear its
   queue, mark later statements and their bodies NK, set the brane NK (`halt_if_unsteppable`).
3. **Pop** — at the first node whose front task is constanic, pop it. This is a whole step.
4. **Act** — at the first node with no front task, `fir_op_step(node, scope)`.

Otherwise it descends into the pre-constanic front task with the child scope. Hand trace of
`{a = 1 + 2}` (brane B, statement S, operator O): (1) B queues S; (2) S queues O; (3) O goes BRANING,
operands already conclusive so none queued; (4) O combines; (5) S pops O; (6) S adopts; (7) B pops S;
(8) B classifies. Eight steps, two of them pops. Folding the pop into the child's settling step, as the
brief proposes, gives six, and moves every program's position relative to the 10 000-step cap.

An "act" is not small. One `fir_op_step` may copy an arbitrary subtree (`revive_at`), join a
concatenation (`populate_concat_helpers` copies every statement of every constituent), walk a whole
brane (`cannot_be_copied_yet`) or climb every ancestor (`ab_search_by_pattern`) [V].

### D1.3 Readiness and order

Readiness is discovered by **polling**: a parent learns its child is constanic only when the next step's
descent reads the child's `nyes` [V: `step_inner`]. There is no wake-up and no dependency record.

Order is fully determined by the `tasks` queues, which are FIFO [V: arms of `fir_op_step`]:
a brane queues its statements in order; a statement its body; an operator or comparison its operands
left to right (an operator skips queuing when all are already conclusive); an anchored search its anchor
(a value search: anchor, then pattern); a concatenation its constituents, then on re-entry builds the
joined `ConcatHelper` in one act and queues it; a search queues the copy it took if that copy is
pre-constanic (`push_ubc_child`). The result is one depth-first, left-to-right, post-order walk.
Statement *i+1* is not touched until statement *i* is constanic.

### D1.4 Language-visible behaviour that depends on this order

| # | Behaviour | Evidence |
|---|---|---|
| 1 | Backward and ancestral scans meet only settled statements. Not checked anywhere; an entitlement of FIFO order. | [V] `ib_search_by_pattern`, `ab_search_by_pattern`; [D] FOOP-26 §5 "an entitlement, not something to check"; FOOP-23 appendix replaced `Wait` with `unreachable!()` |
| 2 | A contexted **index** reaching a later statement copies its unstepped body and runs it at the reader. `{x = 1; a = 0; b = a&#3; x = 2; c = x;}` gives `b = 1`, `c = 2`. If `c` were stepped first, its search would be conclusive, the copy would share it, and `b` would be 2. | [R] `p1`; [V] `contextful_search_scan_no_body_check`, `is_shared_by_a_copy` |
| 3 | A contexted forward **value** scan silently rejects an unstepped candidate. `{a = 0; b = a&~=5&#1; c = 2 + 3; d = 5; e = 99;}` gives `b = 99` (matched `d`); with `b` moved last it gives 5 (matched `c`). | [R] `p2`, `p2b`; [V] `default_equal` on a PREMBRIONIC operator falls to `NotEqual` |
| 4 | A contexted forward **name** scan reaching an unstepped non-literal panics: `{a = 0; b = a&~c; c = 2 + 3;}`. With `c = 3` (born INDEPENDENT) it works. | [R] `o3`, `o4`, `p5`; [V] `check_body_nyes` |
| 5 | The unsteppable halt: statements after the cause are never stepped and render as written. | [R] `o5`; [V] `halt_if_unsteppable`; [D] FOOP-86 §6.3–6.4 |
| 6 | The null-constant check skips a prior definition that is "not yet constanic". Safe only because priors are always settled. | [V] `check_null_const_conflict`, `apply_null_const_rule_to_merged_stmt` |
| 7 | `unsteppable_cause` is first-writer-wins. | [V] `ProtoBrane::set_unsteppable_cause` |
| 8 | The step cap. Output carries "within the limit of 9999 steps" and the tree as it stood at the cut. Statements after an unfinished one render unstepped. | [R] `p6`; checked case `foop/62/infinite_loop`; `sequencer.rs` tests near lines 2074 and 2790 |
| 9 | `MAX_DEPTH` decides whether a deep program yields a value or the alarm. | [D] FOOP-37 §11; [R] `e6_small` with n = 16 completes, n = 18 alarms |
| 10 | `has_references` flips at run time (§18a). I believe it is a pure guard — no by-reference node can exist before it flips — but did not prove it. | [V] `found_by_reference`; [I] |
| 11 | The debugger API (`step_until*`) matches on the **root's** front task after each step. Its granularity is today's step. | [V] `stepping.rs` |
| 12 | `ubc_children` push order and arena indices show only in the detailed renderer. | [D] FOOP-62; [V] `DetailedRenderer` |

A free name that found its target where it was written stays bound to it; only a name that *missed*
there is looked up again from the place of use. `{z = 1; f = {r = z}; g = {z = 5; t = ({k = 1} f)$}; …}`
gives `t = 1`; without the outer `z` it gives `t = 5` [R: `q2`, `q1`].

### D1.5 Native recursion with depth proportional to nesting

| Function | Bounded? | Note |
|---|---|---|
| `step_inner` | capped at 100 | the cap is the visible limit |
| `revive_at`, `revive_as_written`, `revive_mark_verbatim` | no | also the cause of `p3`: `clone_stmt_result(stmt, ptr)` with the search inside the statement it found copies a node beneath itself; `create_child` appends the copy to the list being iterated [I, by reading] |
| `FirPointer::value`, `FirCursor::as_i64` | no | one frame per result link; a recursion's result chain has several links per iteration [I] |
| `home_brane`, `get_my_statement` | no | recursive parent climbs; trivially loops |
| `FirCursor::stmt_count` / `stmt_at` on a concatenation | by helper nesting | |
| Sequencer `render_expr` family, `DetailedRenderer::render_node` | no | |
| `build_fir`, `validate_astn`, the parser | by source nesting | not program-run nesting |

Already iterative: `is_at_or_beneath`, `find_enclosing_stmt_and_brane`, `ab_search_by_pattern`,
`cannot_be_copied_yet`, `carried_result_holds_a_valueless_reference`. There is no recursive `Drop`: a
slot holds only `Copy` handles [V].

### D1.6 Cost today

Measured [R]: `e6_small` at n = 8 takes 0.25 s, n = 16 takes 0.69 s, n = 18 hits the alarm. FOOP-37 §11
[D]: Euler 1 below 1000 with both guards raised and unlimited stack, 286 s and 172 MB.
I could not instrument the snapshot, so I have **no** arena-size or depth numbers of my own.

Reading the shape of a call [I]: each iteration adds five levels (joined brane → `r` → `&#1` index → the
copied `(… go)$` index → concatenation → next joined brane), which fits the alarm onset between 16 and
18 iterations. Three quadratic terms follow:

- the root re-descent, O(depth) per step;
- the ancestral climb for every late-bound name, O(depth) per lookup (`n` in `e6_small` lives only in
  the outermost argument brane);
- inside each scanned brane, `matches_pattern` **compiles a regex for every candidate whose name is not
  identical to the pattern** [V: `search_engine.rs`], and `BraneNavigator::new` allocates the statement
  list per scan, and `find_stmt_index` is linear.

I first guessed that the regex compilation dominates. The coordinator's instrumented runs **contradict
that** for the programs measured: time tracks root-descent visits at 120–135 ns each, so the descent is
the running time (D8). The other two terms are real in the code but unmeasured; they are what will show
once the descent is gone.

---

## D2 — What "may be discarded" could mean

### D2.1 Everything that can point at a node

| # | Edge | Who reads it later |
|---|---|---|
| E1 | parent's `foolish_children` | every copy of a non-shared node; scans (statement lists, bodies); `combine`; the sequencer when it renders a process **as written** |
| E2 | parent's `ubc_children[0]` | `value()`, `as_i64`, `settle_from_ubc_result`, copies of inconclusive nodes, the sequencer for a conclusive result |
| E3 | parent's `tasks` | the stepper, pre-constanic only |
| E4 | a child's `parent` | `home_brane`, the ancestral climb, `get_my_statement`, `is_at_or_beneath`, and `get_display_name` — a named creation's identity **is** its parent statement |
| E5 | `FoolRef.referent` → the original statement | a contexted search reads its **anchor's** `ubc_children[1]` (`contexted_search_from_anchor`, the `Index` arm); `reference_of` reads the referent's body to recognise a search to reference |
| E6 | search to reference: `ubc_children[0]` **is** the found statement's own body | everything that reads the search's value; `reference_of` |
| E7 | share-not-clone: a conclusive non-brane node is appended to another parent's `foolish_children` and keeps its own `parent` | all readers of the copy |
| E8 | `unsteppable_cause` on a brane, carried onto its copies | the sequencer |
| E9 | verbatim (SF) copies keep state and results; `sf_found` compares pointer identity of result and written content | later copies |
| E10 | outside the arena: the `Vec<FirPointer>` `evaluate_arena` returns, the sequencer, `step_until*`, unit tests, the detailed renderer (walks everything) | humans and tools |

FOOP-23 calls the `FoolRef` a **strong** reference that "must remain reachable through the search even
if its home brane is later restructured" [D]. If every `FoolRef` is a root, almost nothing is
collectable, because every resolved search holds one. What the code actually reads is narrower: a
`FoolRef` is consumed only by the search's own parent when that parent is contexted, by `reference_of`
on the search itself, and by a copy of the search while the search is still inconclusive [V].

### D2.2 Three kinds of future reader

- **The renderer.** A conclusive process prints its value; anything else prints as written from
  `foolish_children` and does not descend into what it computed. Exceptions that print the written form
  although the result is conclusive: a nameless creation, a creation whose name is out of context at the
  site, and FOOP-86 route 3 [V: `process_form`]. A joined concatenation prints its joined brane.
- **Future searches.** Any earlier statement of any brane on a live node's ancestral path; any brane
  that is the value of a reachable statement; any position a live `FoolRef` names.
- **Future copies.** A copy descends only into nodes that are inconclusive, or branes, or marks.

### D2.3 Candidate rules

**R1 — a conclusive integer-valued node is opaque; what it computed may go.** Let N be conclusive, not
brane-like, not a mark, with `N.value()` an `IndepInt`. No copy descends into N: `is_shared_by_a_copy`
is tested before any descent, in `revive_at` and in `revive_as_written` [V]. Scans read N's `nyes` and
value. So the **computed** side of N — its `ubc_children` and the computed side of every written
descendant reachable only through N, which is where a call's joined brane lives — may go, leaving N
pointing at a boxed integer. The written skeleton (`foolish_children`) is small, bounded by the source,
and is kept in the first version.

This is **[I], not verified**: four walkers and one renderer path do go beneath a conclusive node, and
each needs an argument or a guard before R1 is trusted.

- `sift_holds_unresolved_relative_index` (called by `reads_by_reference` for every same-brane hit) walks
  `foolish_children` of any non-brane node with no test of conclusiveness. It walks only the written
  side, which R1 keeps.
- `cannot_be_copied_yet`, `carried_result_holds_a_valueless_reference` and
  `sift_holds_a_read_that_is_waiting_to_copy` walk written children and, for concatenations and results,
  computed children. They look for an unconcluded reference. I believe none can lie beneath a conclusive
  integer-valued node, but that is an invariant to assert, not one I proved.
- The sequencer's `render_written_operand` sends a `Search` or `Index` straight to its written form,
  bypassing `process_form`. So a conclusive N that is an anchor, a pattern or the content of a mark
  inside an **inconclusive, rendered** parent is printed as written, and a joined concatenation in that
  position prints its joined brane (`concatenation_is_written_as_brane`). There R1 changes the output.
  `nk_reason` also follows `ubc_children[0]`.

The last point means liveness for rendering cannot be guessed from NYES alone. The sequencer's reach
should be one function that both the renderer and the collector call, as `process_form` already is for
the value-or-written decision. Further conditions that the code forces:

- N's parent is not a contexted search. Otherwise `N.ubc_children[1]` is read, and for a call result
  `(… f)$` its referent is the last statement of the joined brane **inside** N. `(({…} f)$)&#-1`
  legitimately walks back into the frame.
- N is not a search to reference (its `[0]` must stay the target's own body for `reference_of`).
- The freed `FoolRef` is removed with what it names, so `reference_of` never follows a dead pointer.
- The integer is re-boxed under N, because its present parent is being freed.

Creation-valued nodes are excluded because of the written-form exceptions and E4. Brane-valued nodes
are excluded because their statements are search targets.

*If R1 is wrong, a program observes:* with generations bumped on free, a panic in `validate` ("stale
pointer") — a crash, never a wrong value [V]. That makes the suite itself the checker (X4). With slot
reuse and no generation check, a silently wrong value.

**R2 — the written form of anything inconclusive is never collected.** ECONSTANIC and WOCONSTANIC nodes
are the program's code; every use copies them.

**R3 — a frame fully shadowed by its successor may be spliced out of the ancestral chain.** Needed only
for constant-space tail recursion; see D2.4. *If wrong:* a late-bound name resolves to a different
statement or misses, and a null-constant conflict is detected against a different prior.

**R4 — keep-everything mode.** The detailed renderer and the debugger walk every slot. Collection must be
switchable off, and off must remain the reference behaviour.

Under R1 a completed integer-valued call frees its whole frame at once, so a branching recursion such as
Fibonacci needs memory proportional to depth instead of to the number of calls. A comparison call
(`{i, n, 'gt}$`) is creation-valued and is **not** covered; it is the commonest call in every loop, so
a careful extension of R1 to `'True`/`'False` results is the first thing to try after the integer case.

The checked-in Euler 1 program (`future_exercise_inputs/project_euler/1.foop37.foo`) is **not** tail
recursive: each frame holds `term + ({n = n - 1} sum35)$` pending. For it no rule can free a caller
frame during the descent; memory proportional to the bound is inherent in the program as written, and
the gain from R1 is the constant per frame. Its path is also about five thousand levels deep at bound
1000 [I, from five levels a call], which would explain why the measured run needed an unlimited native
stack (D1.5).

### D2.4 Tail recursion: when can a finished caller frame go while the callee runs?

Under today's semantics, **never completely**, for three independent reasons:

1. **It is on the callee's search path** (F2). Frame *k+1* sits inside frame *k*'s `r` statement, and
   `n` is found by climbing all of them.
2. **It is not finished.** Each frame still has to adopt the callee's result: the `&#1` index, the
   statement `r`, the joined brane's classification (INDEPENDENT versus CONSTANT depends on its
   members), the concatenation, the `$`. These are pending acts, however trivial.
3. **Process trees in frame *k+1* hold `FoolRef`s to frame *k*'s statements** (`ns = s + i` found `s`
   in the caller).

What *can* go while the callee runs: the process trees of the caller's concluded statements (R1). In
`e6_small` the six state statements conclude before `r` starts the next call, so each suspended frame
shrinks to a skeleton: the joined brane, its statements, one integer each, and the short chain under
`r`. That is O(k) memory with a smaller constant. Measured today: 44–46 slots a call at about 385 bytes a
slot, so a million iterations need about 17 GB (D8). A skeleton of about 15 slots [I] would still need
about 6 GB, so R1 alone does not make million-iteration loops practical; R3, a smaller slot, or both
are needed for that.

Constant space needs both a collapse of the adopt-only chain (the STG "update-frame squeezing" idea, D6)
and R3. R3's condition can be checked when frame *k+1* is joined, because statement **names** are fixed
at the join: every named statement of frame *k* has a same-named statement in frame *k+1* before the
recursive call, no live `FoolRef` or reference names a statement of frame *k*, and nothing brane-valued
in frame *k* is shared. `e6_small` and the Euler 2 program meet the name condition; `n` skips to the
outermost frame either way. I would not build R3 before the owner answers Q2.

---

## D3 — Candidate scheduling architectures

### A — Explicit resumable path

*Data.* `Vec<(FirPointer, ArenaScope)>` from the root to the node whose turn it is, plus one pending-halt
index. Kept on `FVMStorage` (or a `Stepper` keyed by root), because `FirPointer::step` is a public,
stateless call that tests and the debugger make directly; if the stored root differs or the top is
stale, rebuild by an iterative descent.

*Step.* Look at the top T. Front task constanic → pop it (the step). Front task pre-constanic → push it
with the child scope and continue in the same step. No front task → `fir_op_step(T)`. After the act, if
T is now constanic, drop T from the path — bookkeeping, not a step. The parent's pop is the **next**
step. Invariant: one old step ⇔ one new step, same node, same action.

*Halt.* The only writes that land off the top are: `halt_brane_at` sets the cause on the acting
statement's home brane, an ancestor on the path; the halt itself writes NK into later, unstepped
siblings; route 3 writes NK into the acting statement and its own body [V]. So after a statement acts,
check its home brane; if a cause appeared, the next step is the halt at that path index, and the path is
cut there. The old code checks top-down, so with at most one new cause per step the outermost one wins.
Route 2 is the exception: `apply_null_const_rule_to_merged_stmt` sets the cause on a freshly built
`ConcatHelper` that is not yet on the path, so the halt check must also run whenever a node **becomes**
the top. Assumption to assert in the prototype: for every stepped node the path equals the parent chain
[I].

*Invalidation.* Unit tests mutate nodes between steps and step nodes other than the root. Contract: the
stored path is used only if its root is the node being stepped and a cheap validation passes (each
entry is still the front task of the one above and still pre-constanic); otherwise it is rebuilt by an
iterative descent. In debug builds the shadow descent of D5 makes a stale path a test failure.

*Results.* Identical by construction, including step counts — provided `MAX_DEPTH` is removed. Programs
that today alarm only because of depth will now produce values; that is the purpose. The one checked
alarm case is genuinely infinite; I predict its rendering is unchanged, because a BRANING result reverts
to its written form [I, must be run].

*Cost.* O(1) per step plus the act. Leaves the ancestral climb and the scan costs untouched.

*Fit.* Easy: scope is `Copy`, the driver holds only handles, no borrow crosses a step. Nothing hard.

### B — Ready queue, parked parents, wake-on-settle

*Data.* A ready queue of nodes; a parked node is simply one whose `tasks` is non-empty; the wake edge is
the existing `parent` pointer for a child and a new per-node waiter list for a search parked on a
statement it found. Scope is stored when a node is first scheduled.

*Relation to A.* With one worker and last-in-first-out service, B **is** A: the path is the stack of
parked parents. B is the generalisation that allows several children of one node in flight.

*Preserving results.* Needs three rules that do not exist today: a scan parks on an in-flight statement
(D1.4 row 1); a scan that today sees a later statement unstepped must keep seeing it as written (rows
2–3); statements after a halt or after an unfinished statement must be restorable to as-written (rows 5
and 8). Restoring is cheap in this VM because `foolish_children` is the immutable written form and a
statement's work is confined to its own subtree.

*Determinism.* Lost for step counts (there is no single sequence), so the cap becomes fuel. Values are
deterministic only under the rules above (D4).

*Cost.* O(1) per act for scheduling, one waiter entry per parked search, and a stored scope per live
node. Restoring a statement costs its subtree. With one worker it costs what A costs.

*Fit.* Hard: every act takes `&mut FVMStorage`; acts read far (ancestors, siblings); two arena-global
fields. Polling nodes that "leave NYES as-is" while waiting would quiesce instead of spinning, and the
alarm they produce today must be reproduced.

### C — Demand-driven dataflow

*Data.* Per statement a single-assignment cell with a waiter list; evaluation starts from the program
result and from each search hit.

*Results.* Not preservable as stated: Foolish is eager, and the effects of an **unused** statement are
visible (a halt, an alarm, a non-terminating statement). A strict variant demands everything and
collapses into B. I keep one idea from it: record the edge "search S found statement T" when it is
made. That is the dependency graph B's waiters need, the remembered set a region collector needs, and
the trace an incremental scheme needs (D6).

*Determinism, cost, fit.* The strict variant has B's determinism conditions and B's costs plus one edge
per resolved search. It fits the code no better than B, and worse wherever an act assumes its
predecessors ran (D1.4 rows 1 and 6).

*History.* FOOP-26 records UBCb, "dependency tracking with priority stepping, attempted for several
months; not adopted", and rules breadth-first "a separate implementation with its own baselines" [D].
B and C resemble both. I do not know why UBCb failed (Q9).

### What already exists: FOOP-55 and its fate

- **Two FOOP-55 documents exist** [D]. The in-tree `docs/foop/FOOP-55.md` (672 lines) has no event
  material and targets the retired `foolish-ubca`; FOOP-37's Rejected Alternative A cites its §5 as "the
  strip budget". The event design is only on the branch `origin/worktree-foop-55-event-handlers`
  (3222 lines, §11 "Two-phase child-readiness gates"): `foolish_children` and `ubc_children` as two
  phased work queues, per-child predicates `is_{foolish,ubc}_child_constanic_enough`, whole-set gates
  `are_*_ready_for_op`, and handlers `on_*_op_ready` that report a NYES instead of setting it. It is
  still one FIFO queue, not asynchronous. A longer copy on another branch was not read.
- **FOOP-26 ruled it out of scope** [D]: vtable handlers are "the opposite of ubca2's closed-enum
  dispatch", "`is_constanic()` is the only gate a content query ever needs", and "if the event mechanism
  is later wanted, it should be specified against ubca2's actual shape". FOOP-26 also records that
  FIFO draining "is Foolish semantics, not strategy".
- **Relation to this study.** Architecture B is that later specification: the readiness event is "my
  front task became constanic", delivered by a wake instead of found by polling, with the arms of
  `fir_op_step` unchanged as the handlers. No vtable, no new readiness ladder. No FOOP proposes threads,
  async or collection; FOOP-16 says slot reuse "is a natural follow-up FOOP" and FOOP-37 §11 names "a
  stepper that reaches a deep node without recursing" as follow-on work [D].

### On Rust `async`

I would not use `async fn`. Nodes are already resumable state machines; futures would move that state
out of the arena and would have to hold `&mut FVMStorage` across awaits, which forces interior
mutability that `rust_instructions.md` and FOOP-16 deliberately avoided. "Asynchronous" here should mean
event-driven scheduling over the arena.

---

## D4 — Concurrency

### What is actually independent

- **Operands of an operator or comparison, and constituents of a concatenation before the join.** Each
  reads settled statements and writes only beneath itself plus fresh slots. Independent, apart from the
  two arena-global fields [I].
- **Sibling statements.** Statement *j* depends on *i < j* only through *i*'s settled value or position.
  Statement *i* depends on *j > i* only through forward `&` searches, and there it depends on *j* being
  **unstepped**. The join is sequential (statements copied in order, each null-constant check against
  those already merged).
- **Not independent of anything:** the halt and the step cap, which are statements about the whole
  brane's progress.

Names are fixed when a brane is built or joined; values arrive later. A name scan therefore needs no
value at all until it has chosen its target, and only then waits for that one statement. A value scan
needs the value of every candidate it passes. This asymmetry is what makes sibling parallelism possible
at all, and it also says where a per-brane name index would pay.

A caution on payoff: the Euler programs are one long dependency chain. Parallel workers gain nothing on
them. Measure available width before building (X6).

### Can results be independent of scheduling order?

**Counter-example today:** `p1`. Any schedule that steps `c` before `b`'s `&#3` reads it gives `b = 2`
instead of 1. `p2` likewise (99 versus 5).

**Theorem sketch.** Let Seq be today's order. Consider schedules obeying:

- **C1** a node acts only when its queue is drained, and per-node acts occur in Seq's order;
- **C2** a scan originating in statement *i* of brane B reads a statement *j < i* (in B or in any
  enclosing brane, before the point of entry) only once *j* is settled, parking otherwise;
- **C3** the same scan reads statements *j > i* of B **as written**, whatever their current state — and
  likewise the later statements of any enclosing brane, including the in-flight statement that contains
  the scan, which a contexted search can land on;
- **C4** a statement's writes stay inside its own subtree until every earlier statement of its brane
  has settled without recording a cause; on a cause, or at fuel exhaustion, later statements are
  restored to as-written;
- **C5** `has_references` and `copy_scope` are made per-act or precomputed.

Claim: every node reaches the NYES and result it reaches under Seq, up to renaming of arena indices.
Argument: induct on Seq's completion order. Each act is a deterministic function of the node's state
and its read set; C2–C4 make the read set equal to Seq's; write sets are disjoint subtrees; a node's
NYES is assigned once in place (a constanic node is never stepped again in place; only copies re-run)
[V: `step_inner` pops constanic tasks]. This is the Kahn / single-assignment determinacy argument.
Where I am unsure: C3 needs a precise definition of "as written" for a statement inside a copy, and I
have not enumerated every read in `fir_op_step` against C2 (X5 is the empirical check).

### Arena options

- **Single-threaded event loop.** B with one worker. No speed-up; it is the vehicle for introducing C2–C4
  and testing them with randomised schedules.
- **Regions.** A settled statement's subtree is frozen and shared read-only; each in-flight statement
  owns a private bump region. `FirPointer` already carries an `ArenaId`, and `validate` already rejects
  a pointer from another arena [V]; a region id would take that role. "Immutable once the enclosing
  statement settles" is nearly true today — the exceptions I found are the halt's NK bookkeeping (on
  unstepped nodes), route 3 (inside the acting statement), the evaluator's alarm write on the root, and
  `revive_at` calling `get_mut` merely to read `helpers_populated` [V].
- **Per-task heaps with copy-out.** Foolish already copies at every use; the constanic copy is the
  message. Share-not-clone of conclusive nodes, `FoolRef` and search to reference are the cross-heap
  pointers that need a remembered set.

---

## D5 — Staged path

| Stage | Change | Output | Equivalence check |
|---|---|---|---|
| **S0** | Counters only: steps, maximum path depth, slots allocated, descent visits, ancestral-climb candidates, regex compilations, nodes copied. Reported on stderr behind a flag. | unchanged | none needed |
| **S1** | Architecture A. `value`, `as_i64`, `home_brane`, `get_my_statement` become loops; `revive_*` and the sequencer get explicit work stacks or, as an interim, a large-stack thread. Remove `MAX_DEPTH`; make the step budget a CLI option (the evaluator's default stays 10 000; see the caveat below). | byte-identical for every program that finishes today | **Shadow descent**: in tests and debug builds, before each step compute the old root descent iteratively and assert same node and same action. **Step parity**: steps-to-constanic equal for every einmo input. Whole suite byte-identical. |
| **S2** | Cost only: cache compiled patterns with a fast path for plain names; statement index by position; no per-scan allocation; optionally a per-brane name index. | unchanged | suite; S0 counters must show the same steps and the same slots |
| **S3** | GC rule R1, free list, generation bump. Modes: off, **poison** (free marks the slot dead and never reuses it), reuse. | unchanged in every mode | suite in poison mode — any read of a freed slot panics in `validate`; a census pass (X3) run first |
| **S4** | Architecture B on one worker; add C2–C5. | unchanged | seeded random schedules over the suite and generated programs, compared with S1 |
| **S5** | Regions and parallel workers. | unchanged | S4's checks under threads; fuel accounting |

S1 is the cheap, low-risk first stage: it removes the depth limit and changes no result.

Two caveats on "no output changes" in S1. **The budget:** the banner prints the limit, so a larger
*default* moves `foop/62/infinite_loop` and two sequencer unit tests. With exact step parity `e6_small`
at n = 16 already uses most of 10 000 steps, so n = 100 cannot fit the present default. Either the
evaluator's default stays 10 000 and only the CLI option raises it (my proposal, so no baseline moves),
or the default changes and those baselines are re-reviewed (Q3). **Runaway growth:** `MAX_DEPTH` is
today the only thing that stops a runaway recursion from growing the arena; once it is gone the step
budget is the memory bound, and a large budget with no collector can exhaust memory.

### Why collection (S3) comes before parallel execution (S4–S5)

The owner suggests collection may need to come first, "since it is largely independent activity". I
agree, and the order above already has it so. The argument:

1. **It is independent of scheduling.** R1 is a statement about what future readers can reach in a
   settled subtree. It holds under the sequential stepper and needs none of C1–C5. The reverse is not
   true: region-based parallelism needs to know which regions are dead and which pointers cross them,
   which is the collector's reachability analysis.
2. **It is what the acceptance programs need.** They are single dependency chains; workers cannot speed
   them up, while S1–S3 address their depth, time and memory directly.
3. **It is far easier to verify sequentially.** One deterministic run in poison mode either reads a
   freed slot or does not. Under workers a premature free is a race.
4. **It makes the parallel design smaller.** Trimming concluded statements to values removes most
   `FoolRef` and shared-node edges into a statement's interior, so a settled statement becomes close to
   an immutable name-to-value record — the unit a parallel reader wants to share.
5. **The risk it carries is contained.** Wrong collection fails loudly (`validate`); wrong parallel
   semantics fails silently (`p1` gives 2 instead of 1).

The one thing collection does not settle is constant-space tail recursion, which waits on Q2 either way.

**Acceptance programs.** Euler 1 below 1000 = 233168. Euler 2 (even Fibonacci terms not above four
million) = 4613732 — only about 32 iterations, so it should pass at S1. Sum-square difference for
100 = 25164150 — 100 iterations.

**What to record for each, at each stage:** wall time, steps, maximum path depth, slots allocated, peak
live slots (from S3), peak RSS, ancestral-climb candidates, regex compilations. Proposed gates, to be
corrected once S0 gives real numbers: S1 — all three complete on the default stack with a budget given on the command line;
S2 — Euler 1 in a few seconds; S3 — peak live slots for the three programs proportional to iterations
with a constant near the skeleton size, and unchanged step counts.

---

## D6 — Prior art, and where each analogy breaks

*Cited from memory; I did not re-check sources on the web.*

- **STG machine (Peyton Jones).** *Black-holing*: a thunk under evaluation is overwritten so re-entry is
  detected, and in the parallel runtime other threads block on it and are woken by the update. BRANING
  is Foolish's black hole and that blocking queue is exactly rule C2. *Update-frame squeezing*: adjacent
  update frames are collapsed so a chain of "just pass the result up" costs one frame — the model for
  collapsing adopt-only frames. *Indirection removal by the collector* — the model for compressing
  `value()` chains in R1. **Breaks:** a thunk is a closed term, so its value can be shared by everyone;
  a Foolish node's meaning depends on where it stands, and only a *conclusive* result may be shared —
  which is what `is_shared_by_a_copy` already encodes.
- **CPS, defunctionalisation, trampolines.** Architecture A is the defunctionalised continuation of
  `step_inner`; the node states were already defunctionalised. **Breaks:** in a CEK machine a tail call
  reuses the continuation because the environment is separate from it. In Foolish the environment *is*
  the chain of enclosing frames (F2), i.e. late-bound names are dynamically scoped — and dynamic binding
  is the classic obstacle to proper tail calls (Clinger's space-efficiency paper; `parameterize` bodies;
  Emacs Lisp). The known remedy is the one in R3: a frame may go when its bindings are all rebound.
- **Kahn networks, I-structures, LVars.** Determinism follows from single assignment plus blocking
  reads. Statement values are single-assignment in place. **Breaks:** today's reads that observe "not
  written yet" (D1.4 rows 2, 3, 6) are non-monotone; they must become blocking reads (C2) or reads of a
  static view (C3).
- **Erlang per-process heaps.** A process's heap is freed wholesale at exit; messages are copied.
  R1 applied to a completed call is that: evacuate one integer, drop the region, no tracing.
  **Breaks:** `FoolRef` and search to reference are deliberate cross-heap pointers.
- **Region inference (Tofte–Talpin, MLKit).** Regions nest with the call structure, and the well-known
  weakness is tail recursion keeping every caller's region alive — precisely D2.4. MLKit's answer was
  resetting a region when its contents are dead at the call; the analogue here is R1 during descent.
- **Generational indices (slotmap, generational-arena).** Free list threaded through dead slots,
  generation bumped on removal, a slot retired when its generation saturates. `FirPointer` already has
  the field; no dependency is needed.
- **Adapton, Salsa, self-adjusting computation.** A constanic copy is re-execution with changed inputs.
  Recording which statement each search found (the edge from architecture C) would let a copy reuse a
  subtree whose free names resolve to the same statements — FOOP-37 §19 already names this as a possible
  optimisation. **Breaks:** the key must include the resolved targets and the position, known only by
  running the searches, so this is trace reuse, not hash-consing. Later than S5.

---

## D7 — Risks, owner questions, experiments

### Risks

- S1 parity around halts is the subtle part; the shadow check is what makes it safe.
- After S1 the acceptance programs may still be slow: two of the three quadratic terms remain until S2,
  and the ancestral climb remains after S2.
- R1's soundness rests on my reading of every reader of a conclusive node, and D2.3 lists readers I
  know break the simple statement of it. Poison mode is the guard.
- Without `MAX_DEPTH`, the step budget is the only bound on arena growth for a runaway recursion.
- Parallelism may buy nothing on recursion-shaped programs.
- The code read is a moving work branch; search to reference (FOOP-37 Part IV) is "not yet in force".
- FOOP-26 ruled breadth-first a separate implementation. This design keeps FIFO as the definition and
  treats other schedules as required to equal it. If the owner instead wants a new definition, D4
  changes completely.

### Questions only the owner can answer

- [x] **Q1 — answered by the human, 2026-12-29.** The rule is not positional ("everything before me is
  settled, everything after me is unstepped"). It means: *"is what I need (my dependencies) ready, and are
  my dependents waiting for me?"* In the specific context of a brane it can also mean "before me in the
  brane, after me in the brane". **Consequence, recorded by the agent, not yet ruled:** `p1`
  (`{x = 1; a = 0; b = a&#3; x = 2; c = x;}`, today `b = 1`) reads a LATER statement whose body has not run;
  under a dependency reading `b` depends on `c`, so `b` would wait for `c` and read its value, `2`. So the
  intended result of `p1` and `p2` is probably not what the stepper gives today. Not changed; to be pinned
  as an `awaiting_ruling_` test and put to the human with the programs.
- [x] **Q2 — answered by the human, 2026-12-29.** A descendent brane always searches its IB/AB in the
  appropriate order **without skipping parents**, for correctness. If a parent can be skipped correctly,
  additional work must be done to make that possible (a proof of equivalence, then a mechanism). So no
  frame-skipping shortcut is assumed; the miss memo and any shadowing rule (R3) stay unbuilt unless proved,
  and a collector may not drop a finished caller frame that a later search still has to walk through.
- [x] **Q3 — answered by the human, 2026-12-29.** The step limit does not need to be printed. It is not
  part of the language. (Consequence for a later change: the banner and alarm text that state the number
  can stop naming it; the checked cases that carry it, e.g. `foop/62/infinite_loop`, would be re-signed
  with the old and new text recorded.)
- [ ] **Q4** After an unsteppable cause, must later statements never be stepped, or is it enough that
  they are restored and render as unstepped, with no effect escaping?
- [ ] **Q5** After a statement that never finishes, may later statements be evaluated and shown with
  values? Today they are not.
- [ ] **Q6** What should a forward contexted name search over an unstepped statement do (`o3` panics)?
  And `b = a&#1` (`p3`, stack overflow)?
- [ ] **Q7** May a `FoolRef` that no contexted search can ever read be dropped, given FOOP-23 calls it
  strong?
- [ ] **Q8** May arena layout, `ubc_children` order in the detailed rendering, and debugger step
  granularity differ once collection or a new scheduler is on? Is "collection off" enough for debugging?
- [ ] **Q9** Why was UBCb (dependency tracking with priority stepping) abandoned?

### Experiments, in priority order

- **X1** Extend the coordinator's counters (steps, slots, depth, visits — done, D8) with ancestral-climb
  candidates, pattern compilations and nodes copied, and run Euler 1 below 100. Says what the hot spot
  will be once the descent is gone.
- **X2** Prototype A with the shadow descent; run the suite; report step parity and the three acceptance
  programs.
- **X3** Dead-slot census: at the end of a run and at intervals, count slots unreachable under R1 without
  freeing anything. Says what S3 is worth before it is built.
- **X4** Poison-mode R1 over the suite.
- **X5** Schedule fuzzing on one thread: random legal orders of operands and of sibling statements,
  compared with Seq, to find order dependences beyond the four in D1.4.
- **X6** Width census: how many statements could be in flight at once in the existing suite and in the
  Euler programs.
- **X7** After Q1 and Q6 are ruled, turn `p1`, `p2`, `o3`, `p3`, `q1`, `q2` into einmo cases so the
  rulings are pinned.

---

## D8 — Cross-check against the coordinator's measurements

`measurements.md` (beside this file; instrumented build, limits lifted, count-down, sum, Fibonacci)
arrived after the sections above were written. Against my claims:

| Claim here | Measurement | Verdict |
|---|---|---|
| Five levels of depth per call (D1.6) | 5 per call for count-down, 6 for sum and Fibonacci | supported |
| The depth cap is why programs stop near 16 iterations | depth 96 at N = 16 | supported |
| The root descent is quadratic (D1.6) | visits quadruple when N doubles; steps and slots are linear | supported |
| Regex compilation probably dominates (first draft of D1.6) | time is 120–135 ns per descent visit in every run; the descent is the running time | **contradicted** for these programs, and withdrawn |
| The ancestral climb is a second quadratic term (F2) | not measured; count-down has few late-bound names | open — expected to appear after S1 |
| About 200 bytes a slot, 15 slots a skeleton frame | 385 bytes a slot, 44–46 slots a call with nothing freed | my slot size was wrong by half; estimates in D2.4 corrected |
| S1 cannot keep the 10 000-step default and pass the acceptance programs (D5) | 46–49 steps a call: 256 calls need 23 852 steps | supported |
| A branching recursion's memory is proportional to calls today (D2.3) | Fibonacci 16: 287 466 slots, 117 MB, depth only 106 | supported — this is where R1 pays most |
| Collection is independent of scheduling and should precede parallelism (D5) | same conclusion | agreed |

Two additions to the measurements' own conclusions. First, it says a tail-shaped caller frame "is only
waiting to pass the callee's value up" and needs a forwarding rule; that is reason 2 of D2.4, but reason
1 (the frame is on the callee's name-search path, `q1`) also blocks freeing it and is not a forwarding
question. Second, with the descent gone I expect running time to become steps times the cost of an act,
and the next hot spots to be the ancestral climb with its per-candidate pattern compilation, and the
copy; S0's counters for those should be in place before S1 so the prediction can be checked.

---

## Where to look

F1–F5 at the top are the claims. D1.4 is the table of order-dependent behaviour with the programs that
show it; D1.5 lists the native recursions; D2.3 has the collection rules and D2.4 the tail-recursion
answer; D3 compares the three architectures; D4 has the counter-example and the theorem sketch; D5 is
the staged path with S1 as the first stage; D6 is prior art; D8 checks the claims against the measured growth; Q1–Q9 need the owner; X1–X7 are next.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Recorded the human's answers to Q1, Q2 and Q3 (dependency readiness, no skipping of parent
frames without a proof, the step limit need not be printed) with their consequences; nothing else changed.
Earlier history: `git log docs/todo/async-fvm/design-iteration-1.md`.
