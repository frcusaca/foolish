//! `FVMStorage` — the arena-backed FIR store.
//!
//! Every FIR node lives in a `u32`-indexed arena slot, addressed through the
//! validated handle type [`FirPointer`] rather than a `Rc<RefCell<dyn Fir>>`
//! with a `Weak` parent back-pointer. A `&mut FVMStorage` borrow is the sole
//! exclusivity check for mutation — no per-node interior mutability, no
//! runtime borrow panics. See `docs/foop/FOOP-16.md` §Specification for the
//! full design rationale.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

use foolish_core::fir::Nyes;

use crate::nyes_ext::NyesExt;

use crate::identifier::{Characterizations, Identifier};

/// Randomized per-[`FVMStorage`] instance stamp.
///
/// Minted once per [`FVMStorage::new`] call so a [`FirPointer`] from one arena
/// instance can never silently validate against a different arena instance —
/// see FOOP-16.md §Specification "Arena allocation and expansion" for why this
/// field is randomized while `index`/`generation` are sequential.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct ArenaId(u64);

impl ArenaId {
    /// Mints a fresh, effectively-unique stamp.
    ///
    /// A process-wide monotonic counter, not a random number generator: this
    /// crate has no existing dependency on `rand`, and cross-process/cross-run
    /// collision resistance is not the property being protected — the only
    /// requirement is that two [`FVMStorage`] instances alive in the SAME
    /// process never compare equal. A monotonic counter guarantees that
    /// exactly, with no new dependency.
    fn mint() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// A validated handle into one specific [`FVMStorage`] arena.
///
/// Cannot be constructed, incremented, or otherwise fabricated outside this
/// module — only ever handed out by an [`FVMStorage`] method that just
/// finished allocating or validating it. Bounds-checking and validity-checking
/// happen once, centrally, inside `FVMStorage`; callers never re-derive or
/// assume validity. See FOOP-16.md §Specification "`FirPointer` — a validated
/// arena handle" for the full rationale (this directly implements
/// `rust_instructions.md` §1b.4, "make illegal states unrepresentable").
///
/// Internal-only by design: never serialized, persisted, or exposed outside
/// the lifetime of the single `FVMStorage` that minted it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FirPointer {
    arena: ArenaId,
    index: u32,
    generation: u32,
}

/// One arena slot: the stored payload plus its generation counter.
///
/// `generation` is not load-bearing for safety today — slots are never
/// reused/reclaimed, so every generation value is currently `0` — but is
/// carried so a future slot-reuse scheme does not need to change
/// `FirPointer`'s shape.
struct Slot {
    payload: ProtoBrane,
    parent: FirPointer,
    /// Number of parent links between this node and the structural root (the root is 0). Fixed with
    /// `parent`, which is fixed when the slot is made.
    depth: u32,
    /// A shortcut up the parent chain (a "skew-binary jump pointer"): an ancestor chosen so that any
    /// ancestor of a node can be reached in O(log depth) hops. See [`FVMStorage::is_at_or_beneath`].
    jump: FirPointer,
    /// The ancestral climb's data for this node (`climb.rs`): fixed with `parent` and the kinds above it.
    climb: climb::ClimbLinks,
    /// Parse-time children — fixed topology, set once at construction.
    foolish_children: Vec<FirPointer>,
    generation: u32,
    /// Set when a `value` walk followed THIS slot's link (`docs/todo/async-fvm/value-chain-proof.md`): a write
    /// to a frozen slot moves `FVMStorage::chain_epoch`, which retires every recorded shortcut.
    frozen: std::cell::Cell<bool>,
    /// A recorded shortcut of the value chain: the index of the node where a walk from this slot ended, and
    /// the `chain_epoch` it was recorded in. Index [`NO_SHORTCUT`] means none. Usable only in that epoch.
    shortcut: std::cell::Cell<(u32, u64)>,
}

/// The `shortcut` index of a slot that has none.
const NO_SHORTCUT: u32 = u32::MAX;

/// Per-node payload stored in each arena slot.
///
/// Tree structure (`parent`, `foolish_children`) lives on [`Slot`] itself,
/// not here — the arena, not each node, owns topology — so [`FirCursor`]/
/// [`FirCursorMut`] have one place to read and write it.
#[derive(Debug, Clone)]
pub(crate) struct ProtoBrane {
    spec: FirSpec,
    nyes: Nyes,
    /// Compute-time children (search results, resolved references — as opposed to `foolish_children`'s
    /// fixed parse-time topology). A plain `Vec`: the arena's `&mut FVMStorage` borrow is the only
    /// exclusivity check a mutator needs, so no interior mutability is required here.
    ubc_children: Vec<FirPointer>,
    /// Task queue driving this node's stepping.
    tasks: VecDeque<FirPointer>,
    alarm_reason: Option<String>,
    /// The **unsteppable cause** (FOOP-86 §6.4): set only on **brane-like**
    /// nodes, naming the statement whose presence made the rest of this
    /// brane unsteppable — a null-characterized name given a meaning it
    /// cannot have in this brane's context (§6.2's four routes). `None` in
    /// the common case; once set, terminal.
    ///
    /// It lives on the BRANE, not on the offending statement, and that is
    /// the whole point (§6.4): the statement itself is fine — `3` in
    /// `'K = 3` is an honest `IndepInt`/`Independent` and must not be
    /// marked NK — while the brane is the thing that could not finish its
    /// work. Recording it on the statement (the superseded `nf_reason`)
    /// put the fault exactly where readers resolve to it, which is what
    /// leaked NK into every later reader of the name.
    ///
    /// Stores the CAUSE, not the boundary (§6.6 Q-A): the rendering reads
    /// its name for the annotation, and the first unsteppable statement is
    /// simply the next one.
    unsteppable_cause: Option<FirPointer>,
    /// Mirrors `ConcatenationFir::_helpers_populated`. Applies ONLY to `FirSpec::Concatenation` nodes. A
    /// monotonic one-way gate distinct from "`ubc_children` is non-empty": the real field must flip `true`
    /// even on the ZERO-LINES-TO-MERGE path (`populate_concat_helpers` pushes no helper at all when every
    /// element resolves to an empty brane), so the SECOND `Braning` re-entry can settle from the (empty)
    /// helper set rather than re-attempting the merge forever. `false` for every other kind, always.
    helpers_populated: bool,
}

impl ProtoBrane {
    /// No caller yet — kept as the symmetric counterpart to [`Self::set_nyes`] for code that already holds
    /// an `&ProtoBrane` (e.g. inside a `with_mut`/`get_mut` closure) and would otherwise have to route back
    /// through `FVMStorage` just to read what it already has in hand.
    #[expect(dead_code, reason = "no caller yet — symmetric counterpart to set_nyes")]
    pub(crate) fn get_nyes(&self) -> Nyes {
        self.nyes
    }

    /// A FIR owns its own `nyes`; it must never be changed from outside the FIR. `pub(crate)`, not `pub`,
    /// is the enforcement: only a node's own `fir_op_step` or its own construction may call this.
    pub(crate) fn set_nyes(&mut self, n: Nyes) {
        self.nyes = n;
    }

    /// No-op except on `FirSpec::Concatenation`.
    pub(crate) fn set_concat_rendering_aid(&mut self, aid: ConcatRenderingAid) {
        if let FirSpec::Concatenation { rendering_aid, .. } = &mut self.spec {
            *rendering_aid = aid;
        }
    }

    /// No-op except on `FirSpec::Search`/`FirSpec::Index`.
    pub(crate) fn set_contexted(&mut self, value: bool) {
        match &mut self.spec {
            FirSpec::Search { contexted, .. } | FirSpec::Index { contexted, .. } => {
                *contexted = value;
            }
            _ => {}
        }
    }

    /// FOOP-37 §18: marks an UNANCHORED `FirSpec::Search`/`FirSpec::Index` as read by reference. No-op
    /// on anything else — an anchored search stays a search to value.
    pub(crate) fn set_by_reference(&mut self) {
        if let FirSpec::Search {
            by_ref,
            anchored: false,
            ..
        }
        | FirSpec::Index {
            by_ref,
            anchored: false,
            ..
        } = &mut self.spec
        {
            *by_ref = true;
        }
    }

    pub(crate) fn ubc_children(&self) -> &[FirPointer] {
        &self.ubc_children
    }

    /// Takes the child's current `Nyes` as a parameter, rather than looking it up itself, because
    /// `ProtoBrane` cannot reach across arena slots to read another node's state — the caller
    /// ([`FirCursorMut::push_ubc_child`]) already has `&FVMStorage` access to read it first.
    pub(crate) fn push_ubc_child(&mut self, child: FirPointer, child_nyes: Nyes) {
        self.ubc_children.push(child);
        if !child_nyes.is_constanic() {
            self.tasks.push_back(child);
        }
    }

    /// A search settles with at most one result ever pushed to `ubc_children` (the singular-result
    /// invariant); a second push indicates a search re-resolving after already settling, a logic error
    /// rather than a legitimate re-evaluation.
    pub(crate) fn push_search_result(&mut self, result: FirPointer, result_nyes: Nyes) {
        debug_assert!(
            self.ubc_children.is_empty(),
            "search FIR already has a result; existing searches are singular-result \
             (ubc_children must be <= 1)"
        );
        self.push_ubc_child(result, result_nyes);
    }

    pub(crate) fn clear_ubc_children(&mut self) {
        self.ubc_children.clear();
    }

    pub(crate) fn front_task(&self) -> Option<FirPointer> {
        self.tasks.front().copied()
    }

    pub(crate) fn pop_front_task(&mut self) {
        self.tasks.pop_front();
    }

    pub(crate) fn push_task(&mut self, t: FirPointer) {
        self.tasks.push_back(t);
    }

    pub(crate) fn set_alarm_reason(&mut self, reason: String) {
        self.alarm_reason = Some(reason);
    }

    pub(crate) fn alarm_reason(&self) -> Option<&str> {
        self.alarm_reason.as_deref()
    }

    /// `None` unless this brane was halted by an unsteppable statement
    /// (FOOP-86 §6.4); then, the statement that caused it.
    pub(crate) fn unsteppable_cause(&self) -> Option<FirPointer> {
        self.unsteppable_cause
    }

    /// Terminal and first-writer-wins: only the FIRST unsteppable statement is recorded (§6.4 — the brane
    /// halts there, so no later one is ever reached anyway, but a merge-time route could try twice).
    pub(crate) fn set_unsteppable_cause(&mut self, cause: FirPointer) {
        if self.unsteppable_cause.is_none() {
            self.unsteppable_cause = Some(cause);
        }
    }

    /// See the `helpers_populated` field's own doc comment for why this
    /// cannot be inferred from `ubc_children`'s emptiness.
    pub(crate) fn helpers_populated(&self) -> bool {
        self.helpers_populated
    }

    /// One-way — never called with `false`.
    pub(crate) fn set_helpers_populated(&mut self) {
        self.helpers_populated = true;
    }
}

/// The arena. Owns every node reachable from any [`FirPointer`] it minted.
///
/// `slots` is a plain growable `Vec`, not a fixed-capacity buffer (see
/// FOOP-16.md §Specification "Arena allocation and expansion"): allocation is
/// a bump allocator (`make_my_child` pushes a new `Slot`, the new pointer's
/// `index` is `slots.len() - 1` at push time), and there is no free-list reuse
/// in this FOOP's scope — a slot, once allocated, is never reclaimed.
pub struct FVMStorage {
    arena_id: ArenaId,
    slots: Vec<Slot>,
    /// FOOP-37 §18: whether the arena holds anything read by reference — set by the compiler for `@x`
    /// and `@name = e`, and by `found_by_reference` when a sibling reads an unfilled positional
    /// parameter (§18a). It guards the bookkeeping only such a program needs: the map of copied
    /// statements and the rescan test in `revive_at`. A program with neither takes no new path.
    pub(crate) has_references: bool,
    /// Whether a constanic copy is in progress: `revive_constanic` sets it for the outermost copy, a
    /// join for each constituent, so that nested copies made on the way share one extent (and one
    /// `copied_statements` map). Only the flag is read; the root is not kept.
    pub(crate) copy_in_progress: bool,
    /// For the duration of one copy (the same extent as `copy_in_progress`): each statement copied so far,
    /// mapped to its copy. A copy that KEEPS state (beneath an SF) is not stepped again, so a reference
    /// in it cannot find its label anew; it is pointed at the copy of the statement it held (FOOP-37
    /// §19). Filled only when the arena holds references.
    pub(crate) copied_statements: std::collections::HashMap<FirPointer, FirPointer>,
    /// Bumped by every write that reaches a slot (`touch`). The resumable stepper compares it with the
    /// value its stored path left behind: a difference means someone else mutated the arena, and the path
    /// is rebuilt rather than trusted (`stepper.rs`, module doc point 3).
    epoch: u64,
    /// The resumable stepper's stored path (async-FVM study S1).
    step_path: stepper::StepPath,
    /// Branes that were given an unsteppable cause since the stepper last looked (`set_unsteppable_cause`
    /// is the single writer). Lets the path notice a halt appearing on an ancestor without re-walking.
    cause_log: Vec<FirPointer>,
    /// Counters for the async-FVM study (S0).
    stats: stepper::StepStats,
    /// `FOOLISH_STATS=acts`: acts and nanoseconds per acting node kind.
    stats_by_kind: std::collections::BTreeMap<String, (u64, u64)>,
    /// Every null-characterized statement name the arena has seen, for the climb's direct path.
    null_defs: climb::NullDefs,
    /// The chain memo of the ancestral climb (`docs/todo/climb/memo-proof.md`).
    climb_memo: climb::ClimbMemo,
    /// Moved by every write to a slot a `value` walk has frozen (`with_mut`, `get_mut`); a recorded shortcut
    /// is read only while it equals the epoch it was recorded in. See `value-chain-proof.md`.
    chain_epoch: u64,
    /// The deepest stored stepping path allowed (`stepper::MAX_PATH_DEPTH`, lower only in tests).
    path_depth_cap: usize,
    /// Set by the stepper when the path would have grown past `path_depth_cap`; the stepping loop reads it
    /// and ends the run with the nesting alarm instead of spinning on a path that cannot move.
    path_cap_hit: bool,
}

/// How a concatenation was spelled in source. Affects SEQUENCING ONLY — never evaluation (FOOP-65 §5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcatProvenance {
    /// Ordinary brane concatenation (juxtaposition): `{a}{b}{c}`.
    Juxtaposition,
    /// Tail concatenation (backtick chain): `` c`b`a `` — the elements are
    /// already stored REVERSED relative to source (FOOP-65 §5.2).
    TailConcatenation,
}

/// Which concatenation elements wrote their SF/SFF marker in source.
///
/// `build_concat_element` synthesizes a `StayFoolish` around a BARE element,
/// so `f2` and `<f2>` become identical FIR and the renderer cannot tell them
/// apart. This records the indices that were marked, so it can put back
/// exactly those. Sparse — bare is the common case, so this is usually empty.
/// Sequencing only, never evaluation. (FOOP-36 N1, concatenation-only.)
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConcatRenderingAid {
    /// `(index, marker)` for source-marked elements, ascending by index.
    marked: Vec<(usize, StayMarker)>,
}

/// The marker an element was written with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StayMarker {
    /// `<x>`
    Sf,
    /// `<<x>>`
    Sff,
}

impl ConcatRenderingAid {
    fn record(&mut self, index: usize, marker: StayMarker) {
        self.marked.push((index, marker));
    }

    fn is_empty(&self) -> bool {
        self.marked.is_empty()
    }

    /// The marker element `index` was written with, if any.
    #[must_use]
    pub fn marker_at(&self, index: usize) -> Option<StayMarker> {
        self.marked.iter().find_map(|&(i, m)| (i == index).then_some(m))
    }
}

/// The name used for an anonymous statement (a bare expression with no LHS identifier). The sequencer
/// renders a statement named `???` WITHOUT a `name=` prefix (FOOP-62 #19).
pub(crate) const ANON_STMT_NAME: &str = "???";

/// One variant per FIR kind.
///
/// Each variant's fields are that kind's own non-tree-structural data —
/// parent/children are handled generically by [`FVMStorage::make_my_child`],
/// so no variant carries a parent or child list.
///
/// This enum exists so construction dispatches on data rather than
/// fragmenting into a `create_x_child` method per kind.
#[derive(Debug, Clone, PartialEq)]
pub enum FirSpec {
    IndepInt {
        value: i64,
    },
    Nk {
        reason: String,
    },
    Operator {
        op: String,
    },
    /// `nf_reason` is not part of the spec: it starts `None` always,
    /// discovered later during `fir_op_step`, never known at construction.
    Statement {
        identifier: Identifier,
        line_number: usize,
    },
    Brane {
        characterizations: Characterizations,
    },
    /// `sf_inner_pattern` is not part of the spec: it starts `None` always.
    Search {
        pattern: String,
        anchored: bool,
        forward: bool,
        is_value_search: bool,
        contexted: bool,
        /// FOOP-37 §18: written beneath an `@` — a search to reference. On finding a statement it takes
        /// no copy and holds the statement's own body. Fixed by the source; only ever set on an
        /// unanchored search.
        by_ref: bool,
    },
    Index {
        offset: i32,
        anchored: bool,
        contexted: bool,
        /// FOOP-37 §18: see `Search::by_ref`.
        by_ref: bool,
        /// Written `^` or `$` (`Astn::HeadTail`), not `#N`. `offset` is then ABSOLUTE in the brane searched
        /// (`0` the head, `-1` the tail). For a CONTEXTED index it is what separates `X&^`/`X&$` — the
        /// head/tail of the anchor statement's home brane (FOOP-23 §C.3) — from `X&#0`/`X&#-1`, whose
        /// offset is relative to the anchor's position.
        edge: bool,
    },
    /// `referent` names the original found statement this reference wraps.
    FoolRef {
        referent: FirPointer,
    },
    StayFoolish,
    StayFullyFoolish,
    /// UFM `<<<…>>>`, the Unstay Foolishness Mark (FOOP-26 §3; FOOP-37 Part V, draft). An operator written
    /// at the place of USE: it steps its content, then takes a constanic copy of it with every SF and SFF
    /// mark removed at every depth and every state reset, and steps that copy.
    UnstayFoolish,
    ConcatHelper,
    /// `helpers_populated` is not part of the spec: it starts `false` and is
    /// set at most once, after construction (see [`ProtoBrane::helpers_populated`]).
    Concatenation {
        provenance: ConcatProvenance,
        /// Which elements wrote their SF/SFF marker in source. Sequencing only; see [`ConcatRenderingAid`].
        rendering_aid: ConcatRenderingAid,
    },
    Creation,
    Comparison {
        op: crate::system_foo::ComparisonOp,
    },
}

impl FirSpec {
    /// The `Nyes` a freshly-constructed node of this spec starts at.
    ///
    /// `Creation` and `IndepInt` are fully determined the moment they're
    /// written — a literal integer or a creation mark needs no children and
    /// no computation to know its value — so they start `Independent`
    /// (already conclusive). Every other kind depends on stepping (its own
    /// computation, or its children's) to reach a conclusive value, so it
    /// starts `Prembrionic`.
    fn initial_nyes(&self) -> Nyes {
        match self {
            FirSpec::Creation | FirSpec::IndepInt { .. } => Nyes::Independent,
            _ => Nyes::Prembrionic,
        }
    }
}

impl FVMStorage {
    /// Creates a fresh, empty arena with its own randomized [`ArenaId`] stamp.
    pub fn new() -> Self {
        Self {
            arena_id: ArenaId::mint(),
            slots: Vec::new(),
            has_references: false,
            copy_in_progress: false,
            copied_statements: std::collections::HashMap::new(),
            epoch: 0,
            step_path: stepper::StepPath::default(),
            cause_log: Vec::new(),
            stats: stepper::StepStats::default(),
            stats_by_kind: std::collections::BTreeMap::new(),
            null_defs: climb::NullDefs::default(),
            climb_memo: climb::ClimbMemo::default(),
            chain_epoch: 0,
            path_depth_cap: stepper::initial_path_depth_cap(),
            path_cap_hit: false,
        }
    }

    /// Whether the stepper stopped because the stored path reached its depth cap. Sticky.
    pub(crate) fn path_cap_hit(&self) -> bool {
        self.path_cap_hit
    }

    /// Records that a slot is about to be written through `with_mut`/`get_mut`: a frozen slot's link may be
    /// about to change, so every shortcut recorded so far is retired (proof, "The cache, and the guard").
    fn unfreeze(&mut self, index: usize) {
        let slot = &self.slots[index];
        if slot.frozen.get() {
            slot.frozen.set(false);
            self.chain_epoch += 1;
            self.stats.chain_bumps += 1;
        }
    }

    /// The current chain epoch (tests).
    #[cfg(test)]
    pub(crate) fn chain_epoch(&self) -> u64 {
        self.chain_epoch
    }

    /// The end of the chain of settled results that starts at `head`: follows each constanic node's first
    /// `ubc_children` entry until a node offers none. Iterative; a recorded shortcut (valid in the current
    /// epoch only) jumps over a stretch already walked, and the walk records shortcuts for what it walked
    /// (path compression). The end node is never frozen by this walk, so it may gain a result later; the
    /// shortcut is a jump TO it and the walk always goes on from there. See `value-chain-proof.md`.
    fn chain_end(&self, head: FirPointer) -> FirPointer {
        let mut node = head;
        let mut walked = 0usize;
        loop {
            let slot = &self.slots[self.validate(node)];
            if !slot.payload.nyes.is_constanic() {
                break;
            }
            let (target, epoch) = slot.shortcut.get();
            if target != NO_SHORTCUT && epoch == self.chain_epoch {
                node = self.pointer_at(target);
                continue;
            }
            let Some(&child) = slot.payload.ubc_children.first() else {
                break;
            };
            slot.frozen.set(true);
            node = child;
            walked += 1;
            assert!(
                walked <= self.slots.len(),
                "a cycle in the chain of settled results"
            );
        }
        if node != head {
            let record = (node.index, self.chain_epoch);
            if walked < 2 {
                self.slots[head.index as usize].shortcut.set(record);
            } else {
                // Compress every node walked, up to the first one that already had a valid shortcut (the
                // walk jumped there, so everything beyond it is compressed already).
                let mut at = head;
                while at != node {
                    let slot = &self.slots[at.index as usize];
                    let (old, epoch) = slot.shortcut.get();
                    let had = old != NO_SHORTCUT && epoch == self.chain_epoch;
                    slot.shortcut.set(record);
                    if had {
                        break;
                    }
                    at = slot.payload.ubc_children[0];
                }
            }
        }
        node
    }

    /// Records that a slot is about to be written, invalidating any stored stepping path.
    fn touch(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
    }

    /// How many slots the arena holds. Nothing is ever freed, so this is also the number allocated.
    #[must_use]
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    /// Acts and nanoseconds per acting node kind; empty unless `FOOLISH_STATS=acts`.
    #[must_use]
    pub fn act_profile(&self) -> &std::collections::BTreeMap<String, (u64, u64)> {
        &self.stats_by_kind
    }

    /// The stepping counters (async-FVM study stage S0).
    #[must_use]
    pub fn step_stats(&self) -> stepper::StepStats {
        self.stats
    }

    /// Validates `ptr` against this arena and its slot's current generation,
    /// panicking on mismatch.
    ///
    /// A validation failure here means a caller is holding a `FirPointer`
    /// minted by a DIFFERENT `FVMStorage` instance — a programming error, not
    /// a recoverable Foolish-program condition (the arena has no equivalent of
    /// an out-of-bounds Foolish index; `FirPointer`'s whole design goal is to
    /// make this unrepresentable at the type level for everything except a
    /// cross-arena mix-up, which can only happen by a caller holding onto a
    /// pointer past its arena's lifetime or mixing two arenas together).
    fn validate(&self, ptr: FirPointer) -> usize {
        assert_eq!(
            ptr.arena, self.arena_id,
            "FirPointer minted by a different FVMStorage instance"
        );
        let index = ptr.index as usize;
        let slot = self
            .slots
            .get(index)
            .expect("FirPointer index out of bounds for its own arena");
        assert_eq!(
            slot.generation, ptr.generation,
            "FirPointer generation mismatch (stale pointer)"
        );
        index
    }

    /// Retrieve this pointer's [`FirSpec`] for reading.
    pub fn get(&self, ptr: FirPointer) -> &FirSpec {
        let index = self.validate(ptr);
        &self.slots[index].payload.spec
    }

    /// Retrieve this pointer's current [`Nyes`].
    pub fn get_nyes(&self, ptr: FirPointer) -> Nyes {
        let index = self.validate(ptr);
        self.slots[index].payload.nyes
    }

    pub fn alarm_reason(&self, ptr: FirPointer) -> Option<&str> {
        let index = self.validate(ptr);
        self.slots[index].payload.alarm_reason()
    }

    /// This BRANE's unsteppable cause, if it was halted (FOOP-86 §6.4): the statement that gave a
    /// null-characterized name a meaning it could not have here. `None` for every brane that stepped to
    /// completion, and for every non-brane kind.
    pub fn unsteppable_cause(&self, ptr: FirPointer) -> Option<FirPointer> {
        let index = self.validate(ptr);
        self.slots[index].payload.unsteppable_cause()
    }

    /// Records the halt (FOOP-86 §6.3). First-writer-wins — see `ProtoBrane::set_unsteppable_cause`.
    pub(crate) fn set_unsteppable_cause(&mut self, ptr: FirPointer, cause: FirPointer) {
        let index = self.validate(ptr);
        self.touch();
        self.cause_log.push(ptr);
        self.slots[index].payload.set_unsteppable_cause(cause);
    }

    /// Retrieve, modify, and return in one call — the "retrieve a payload, be able to modify it before
    /// returning" primitive. Closure-scoped so there is no separate get/set pair to keep in sync, and no
    /// `RefCell`-style runtime borrow tracking is needed: the `&mut self` borrow on `FVMStorage` is the
    /// only exclusivity check required. `pub(crate)`: `ProtoBrane` is this module's own internal payload
    /// type, never exposed outside it.
    pub(crate) fn with_mut<R>(&mut self, ptr: FirPointer, f: impl FnOnce(&mut ProtoBrane) -> R) -> R {
        let index = self.validate(ptr);
        self.touch();
        self.unfreeze(index);
        f(&mut self.slots[index].payload)
    }

    /// Retrieve one exclusive, held `&mut ProtoBrane` for a run of several SEQUENTIAL writes with nothing
    /// storage-needing interleaved between them — the same capability as `with_mut`, offered as a plain
    /// borrow rather than a closure; the choice between the two is style, not capability.
    pub(crate) fn get_mut(&mut self, ptr: FirPointer) -> &mut ProtoBrane {
        let index = self.validate(ptr);
        self.touch();
        self.unfreeze(index);
        &mut self.slots[index].payload
    }

    /// This pointer's parse-time children, in construction order.
    pub fn foolish_children(&self, ptr: FirPointer) -> &[FirPointer] {
        let index = self.validate(ptr);
        &self.slots[index].foolish_children
    }

    /// This pointer's parent.
    pub fn parent(&self, ptr: FirPointer) -> FirPointer {
        let index = self.validate(ptr);
        self.slots[index].parent
    }

    /// Arena-owning implementation: allocates a slot for `spec`, sets its
    /// parent to `parent`, appends the new pointer to parent's child list,
    /// returns the new `FirPointer`. This is the one place a `FirPointer` is
    /// ever constructed from raw parts.
    ///
    /// Called directly only where no parent `FirPointer` exists yet (the very
    /// first/root node of a tree — see [`FVMStorage::make_root`]); every other
    /// call site uses [`FirPointer::create_child`].
    ///
    /// Bump-allocates: the new pointer's `index` is `slots.len()` before the
    /// push. `generation` is always `0` in FOOP-16's scope (no slot reuse).
    pub fn make_my_child(&mut self, parent: FirPointer, spec: FirSpec) -> FirPointer {
        self.validate(parent);
        let ptr = self.allocate(spec, parent);
        self.touch();
        self.slots[parent.index as usize].foolish_children.push(ptr);
        self.note_listed(parent, ptr);
        ptr
    }

    /// Allocates a fresh node with `parent` as its `.parent` field, WITHOUT
    /// appending it to `parent`'s `foolish_children` list. For nodes that
    /// are a computed RESULT, not part of the parse-derived topology (e.g.
    /// `combine`'s NK-on-child-NK/division-by-zero branches,
    /// `ConcatenationFir`'s type-error branch, `IndexFir`'s
    /// named-non-brane-anchor diagnostic) — `create_child`/`make_my_child`'s
    /// ALWAYS-append contract is correct for parse topology but wrong here.
    ///
    /// Using `create_child` for a result node instead of this method is a
    /// real, silent bug: the result node ends up corrupting
    /// `foolish_children`, which then feeds into anything iterating it
    /// afterward — the operand-rendering loops in output serialization, and
    /// `combine`'s own `any_nk` re-check on a later step. For example,
    /// `{a = 10 / 0 * 5;}`'s outer `*` operator would have exactly 2
    /// `foolish_children` (`/`-node, `5`) before settling and 3 after
    /// (`/`-node, `5`, a phantom fresh `Nk{reason:"operator nk"}`) if its
    /// result were wrongly self-appended to the very list `combine` itself
    /// reads on next entry.
    pub(crate) fn make_orphan_child(&mut self, parent: FirPointer, spec: FirSpec) -> FirPointer {
        self.validate(parent);
        self.allocate(spec, parent)
    }

    /// Appends an ALREADY-EXISTING pointer to `parent`'s `foolish_children` list WITHOUT allocating a new
    /// slot and WITHOUT reparenting `child` (its own `.parent` field, and therefore its home brane and line
    /// number, are left exactly as they were). This is `revive_constanic`'s "share-not-clone" path's other
    /// half: sharing a node means its own parent link stays untouched, but the NEW parent's
    /// `foolish_children` list must still record the shared pointer as one of its children — without this
    /// append, a caller like `populate_concat_helpers` that walks the new parent's `foolish_children`
    /// afterward would silently see the shared child missing, even though the share reported success.
    pub(crate) fn attach_shared_foolish_child(&mut self, parent: FirPointer, child: FirPointer) {
        self.validate(parent);
        self.validate(child);
        self.touch();
        self.slots[parent.index as usize].foolish_children.push(child);
        self.note_listed(parent, child);
    }

    /// Inserts the very first node of a fresh arena, self-parented (its own
    /// `FirPointer` is its own parent).
    ///
    /// Unlike `make_my_child`, there is no pre-existing parent to validate or
    /// wire into — this method exists specifically for that no-parent case.
    pub fn make_root(&mut self, spec: FirSpec) -> FirPointer {
        let index = self.slots.len() as u32;
        let placeholder = FirPointer {
            arena: self.arena_id,
            index,
            generation: 0,
        };
        // allocate() needs a parent value up front; a root is its own parent,
        // so pre-compute the pointer it will receive and pass it as both.
        self.allocate(spec, placeholder)
    }

    /// Shared slot-push logic for [`Self::make_my_child`] and [`Self::make_root`]: constructs the new
    /// `FirPointer`, pushes its `Slot`, and returns the pointer. Does NOT wire the new pointer into any
    /// parent's child list — callers do that themselves (`make_my_child` does; `make_root` has no parent to
    /// wire into).
    fn allocate(&mut self, spec: FirSpec, parent: FirPointer) -> FirPointer {
        let index = self.slots.len() as u32;
        let ptr = FirPointer {
            arena: self.arena_id,
            index,
            generation: 0,
        };
        let nyes = spec.initial_nyes();
        self.touch();
        let climb = self.climb_links_for(&spec, ptr, parent);
        self.null_defs.note_allocated(&spec, ptr);
        let (depth, jump) = if parent == ptr {
            (0, ptr)
        } else {
            let up = &self.slots[parent.index as usize];
            let first = up.jump;
            let second = self.slots[first.index as usize].jump;
            let depth_of = |at: FirPointer| self.slots[at.index as usize].depth;
            // The new node jumps as far as its parent's jump and that jump's own jump together, when the
            // two stretches are equally long, and only to its parent otherwise.
            let equal_stretches = up.depth - depth_of(first) == depth_of(first) - depth_of(second);
            (up.depth + 1, if equal_stretches { second } else { parent })
        };
        self.slots.push(Slot {
            payload: ProtoBrane {
                spec,
                nyes,
                ubc_children: Vec::new(),
                tasks: VecDeque::new(),
                alarm_reason: None,
                unsteppable_cause: None,
                helpers_populated: false,
            },
            parent,
            depth,
            jump,
            climb,
            foolish_children: Vec::new(),
            generation: 0,
            frozen: std::cell::Cell::new(false),
            shortcut: std::cell::Cell::new((NO_SHORTCUT, 0)),
        });
        ptr
    }
}

impl Default for FVMStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
impl FVMStorage {
    /// Creates a fresh arena containing a single self-rooting leaf. A leaf here is an `IndepInt` — the
    /// simplest kind with no interesting children — at the given `Nyes`.
    pub(crate) fn test_leaf(nyes: Nyes) -> (Self, FirPointer) {
        let mut storage = Self::new();
        let ptr = storage.make_root(FirSpec::IndepInt { value: 0 });
        storage.with_mut(ptr, |fir| fir.set_nyes(nyes));
        (storage, ptr)
    }

    /// Creates a fresh arena containing a root `Brane` with the given children specs.
    pub(crate) fn test_root_brane(children_specs: &[FirSpec]) -> (Self, FirPointer) {
        let mut storage = Self::new();
        let root = storage.make_root(FirSpec::Brane {
            characterizations: Characterizations::default(),
        });
        for spec in children_specs {
            root.create_child(&mut storage, spec.clone());
        }
        (storage, root)
    }
}

impl FirPointer {
    /// The primary construction call site. Delegates to [`FVMStorage::make_my_child`].
    pub fn create_child(self, storage: &mut FVMStorage, spec: FirSpec) -> FirPointer {
        storage.make_my_child(self, spec)
    }

    /// This pointer's parent, per the arena's stored parent link. Always `Some` in practice — even the
    /// structural root's "parent" is itself — since the arena never drops a live node out from under a
    /// valid pointer. `Option` is kept in the signature for callers that need to distinguish the root case
    /// explicitly.
    pub fn get_parent(self, storage: &FVMStorage) -> Option<FirPointer> {
        Some(storage.parent(self))
    }

    /// Whether this pointer is the structural root of its arena (its own parent).
    pub fn is_root(self, storage: &FVMStorage) -> bool {
        storage.parent(self) == self
    }

    /// Climbs the parent chain to the first brane-like kind: climb until `parent()` pointer-equals `self`
    /// (structural root) → `None`; else check brane-likeness → stop, else recurse.
    pub fn home_brane(self, storage: &FVMStorage) -> Option<FirPointer> {
        let parent = storage.parent(self);
        if parent == self {
            return None;
        }
        if parent.is_brane_like(storage) {
            Some(parent)
        } else {
            parent.home_brane(storage)
        }
    }

    /// Whether this pointer is brane-like (has statements to iterate).
    fn is_brane_like(self, storage: &FVMStorage) -> bool {
        FirCursor::new(self, storage).is_brane_like()
    }

    /// Whether this pointer is a `Statement`.
    fn is_statement(self, storage: &FVMStorage) -> bool {
        matches!(storage.get(self), FirSpec::Statement { .. })
    }

    /// The statement this pointer's search would read as its position: climb until a `Statement` kind is
    /// found, or until `parent()` pointer-equals `self` (structural root, returned as-is).
    fn get_my_statement(self, storage: &FVMStorage) -> FirPointer {
        if self.is_statement(storage) {
            return self;
        }
        let parent = storage.parent(self);
        if parent == self {
            self
        } else {
            parent.get_my_statement(storage)
        }
    }

    /// The constanic result this pointer resolves to, if any. Applies the constanic gate itself —
    /// pre-constanic always answers `None`. `pub(crate)`: also called directly by
    /// `search_dispatch::statement_value_for_comparison`, a nested module.
    pub(crate) fn settled_constanic_result(self, storage: &FVMStorage) -> Option<FirPointer> {
        if !storage.get_nyes(self).is_constanic() {
            return None;
        }
        let index = storage.validate(self);
        storage.slots[index].payload.ubc_children().first().copied()
    }

    /// Unwraps through `settled_constanic_result` until there is none, returning `self` when there is none
    /// at once. Iterative, and amortised O(1) over a growing chain (`FVMStorage::chain_end`; the argument is
    /// `docs/todo/async-fvm/value-chain-proof.md`). In a debug build every call is compared with the plain
    /// uncached walk (`FOOLISH_SHADOW=0` turns that off).
    pub fn value(self, storage: &FVMStorage) -> FirPointer {
        let end = storage.chain_end(self);
        #[cfg(debug_assertions)]
        if stepper::shadow_enabled() {
            assert_eq!(
                end,
                self.value_walk(storage),
                "value: the shortcut cache disagrees with a plain walk"
            );
        }
        end
    }

    /// The plain walk: no cache, no recording. The shadow check's definition of [`Self::value`].
    #[cfg(debug_assertions)]
    pub(crate) fn value_walk(self, storage: &FVMStorage) -> FirPointer {
        let mut node = self;
        while let Some(next) = node.settled_constanic_result(storage) {
            node = next;
        }
        node
    }

    /// The original recursive definition, kept to test against (random chains, `chain_tests.rs`).
    #[cfg(test)]
    pub(crate) fn value_reference(self, storage: &FVMStorage) -> FirPointer {
        match self.settled_constanic_result(storage) {
            Some(child) => child.value_reference(storage),
            None => self,
        }
    }

    /// Whether `self`, read as the ANCHOR of a search, is still waiting to become a brane: it settled
    /// `Econstanic` or `Woconstanic` and what it resolves to is not yet a brane to scan.
    ///
    /// A search over such an anchor has not missed — its scan never ran — so it waits too (`Woconstanic`)
    /// rather than settling NK (FOOP-07 §4.2, required by FOOP-37 §8: beneath an SFF an anchored search
    /// steps while the name it is anchored on is still unresolved). A concatenation that has not joined
    /// reports itself brane-like with no lines, so it is named explicitly.
    pub(crate) fn is_waiting_anchor(self, storage: &FVMStorage) -> bool {
        let resolved = self.value(storage);
        let is_waiting = |nyes: Nyes| matches!(nyes, Nyes::Econstanic | Nyes::Woconstanic);
        (is_waiting(storage.get_nyes(self)) || is_waiting(storage.get_nyes(resolved)))
            && (matches!(storage.get(resolved), FirSpec::Concatenation { .. })
                || !FirCursor::new(resolved, storage).is_brane_like())
    }

    /// Performs ONE stepping action: if the front task is already constanic, pop it; otherwise descend into
    /// it. Once there is no front task left, calls this node's own `fir_op_step`.
    ///
    /// Resumes from the path the previous step left (`stepper.rs`) instead of re-descending from `self`, and
    /// has no depth cap beyond a runaway guard. In a debug build each step is checked against
    /// [`Self::step_reference`]. `FOOLISH_STEPPER=reference` makes this call the reference instead.
    pub fn step(self, storage: &mut FVMStorage) -> FirPointer {
        stepper::step(self, storage);
        self
    }

    /// The original stepper: re-descends from `self` on every step, and does nothing at depth
    /// `FOOLISH_MAX_DEPTH` (default 100) or more. Kept as the definition the resumable stepper must equal
    /// and as the "before" of the async-FVM measurements.
    pub fn step_reference(self, storage: &mut FVMStorage) -> FirPointer {
        stepper::step_reference(self, storage);
        self
    }

    /// The display name a `Creation` reports when read from `viewed_from`,
    /// if any. `self` must be a `FirSpec::Creation` pointer.
    ///
    /// Two conditions must both hold (FOOP-33): (1) `viewed_from` is
    /// somewhere OTHER than the creation's own defining statement — that
    /// statement is where it was born, and reporting the same name back
    /// there would read as self-referential; (2) the defining statement's
    /// name is null-characterized — only a protected constant like `'True`
    /// qualifies.
    #[must_use]
    pub fn get_display_name(self, storage: &FVMStorage, viewed_from: FirPointer) -> Option<String> {
        let parent = storage.parent(self);
        // A self-parenting node is the root; it has no defining statement.
        if parent == self {
            return None;
        }
        let identifier = FirCursor::new(parent, storage).as_stmt_identifier()?;
        let body = storage.foolish_children(parent).first().copied()?;
        if body != self {
            return None;
        }
        // Condition 2: only a null-characterized (protected-constant) name qualifies at all.
        if !identifier.is_nully_characterizing_coordinate_name() {
            return None;
        }
        let name = identifier.searchable_name().to_owned();
        // Condition 1: never report the name when viewed from the creation's own defining statement -- only
        // from a different statement (a reference reached elsewhere).
        if parent == viewed_from {
            return None;
        }
        Some(name)
    }

    /// The index of `stmt` among `self`'s statements, by identity. `self`
    /// must be brane-like.
    ///
    /// An ordinary Rust-side walk, not a Foolish search — the `sift_*`
    /// naming convention would apply, but `find_stmt_index` is kept to match
    /// this operation's established name elsewhere in the crate.
    pub fn find_stmt_index(self, storage: &FVMStorage, stmt: FirPointer) -> Option<usize> {
        if matches!(storage.get(self), FirSpec::Brane { .. } | FirSpec::ConcatHelper) {
            // The statements of these two kinds are exactly their `foolish_children`.
            return storage.foolish_children(self).iter().position(|&s| s == stmt);
        }
        let cursor = FirCursor::new(self, storage);
        let count = cursor.stmt_count()?;
        (0..count).find(|&i| cursor.stmt_at(i) == Some(stmt))
    }

    /// Climbs the parent chain from `self` until a `Statement` kind is found, then returns that statement
    /// together with its home brane. `None` if the climb reaches the structural root without finding one.
    pub fn find_enclosing_stmt_and_brane(self, storage: &FVMStorage) -> Option<(FirPointer, FirPointer)> {
        let mut current = storage.parent(self);
        let mut prev = self;
        loop {
            if current.is_statement(storage) {
                let brane = current.home_brane(storage)?;
                return Some((current, brane));
            }
            if current == prev {
                return None;
            }
            prev = current;
            current = storage.parent(current);
        }
    }
}

/// Whether the backward search `?<name>=<creation>` performed at
/// `viewed_from` finds `creation` -- "is this original name in context HERE,
/// and does it mean THIS creation?".
///
/// This is a RENDERING question (FOOP-36 §N4), deliberately kept OUT of
/// [`FirPointer::get_display_name`]. That method answers a different, FOOP-33
/// question -- "what is this creation's original name?" -- and the no-rename
/// rule (`check_rename_of_named_creation`) uses it as an identity oracle.
/// Narrowing it by context would silently disable that language rule.
///
/// This runs the real search engine ([`search_engine::contextful_search_scan`]
/// with [`SearchPredicate::NameValue`]), not a hand-rolled walk, so the name
/// gate and the identity gate are applied together on each candidate exactly
/// as an atomic `?name=value` search applies them (FOOP-23 §C.3.1). The value
/// gate reduces to arena-pointer identity for creations, via `default_equal`.
///
/// No `Search` FIR is constructed and no node is mutated: the engine's scan
/// takes `&FVMStorage`, which is what lets the sequencer -- whose whole
/// contract is to read already-constanic FIR -- ask a real search question.
///
/// The scan walks the viewing statement's home brane backward from its own
/// position (Foolish cannot look forward), then repeats outward through
/// enclosing branes, unanchored-search style. A nearer statement of the same
/// name SHADOWS a farther one, and a shadowed name simply fails to match --
/// which is precisely the case that makes rendering a bare original name
/// unsound.
pub(crate) fn search_name_finds_this_creation(
    storage: &FVMStorage,
    viewed_from: FirPointer,
    name: &str,
    creation: FirPointer,
) -> bool {
    use search_engine::{BraneNavigator, ScanOutcome, SearchPredicate, contextful_search_scan};

    let predicate = SearchPredicate::NameValue {
        name: name.to_owned(),
        value: creation,
    };
    let mut stmt = viewed_from;
    for _ in 0..MAX_DEPTH {
        let Some(brane) = stmt.home_brane(storage) else {
            return false;
        };
        let cursor = FirCursor::new(brane, storage);
        let Some(count) = cursor.stmt_count() else {
            return false;
        };
        if count > 0 {
            let mut nav = BraneNavigator::new(storage, brane, false);
            // Backward from just before our own position; the whole brane
            // when we entered it from a nested one.
            let upper = brane.find_stmt_index(storage, stmt).unwrap_or(count);
            if upper > 0 {
                nav.set_range(0, upper - 1);
                match contextful_search_scan(storage, &mut nav, &predicate) {
                    ScanOutcome::Found(_) => return true,
                    // An Nk candidate halts the scan, exactly as it would halt a real search: the answer is
                    // not knowable, so the name cannot be justified here.
                    ScanOutcome::NkStop => return false,
                    // Not reachable with a NameValue predicate (its body gate is `default_equal`); stated so
                    // that a changed predicate cannot slip into a panic or a wrong answer.
                    ScanOutcome::Pending(_) => return false,
                    ScanOutcome::Miss => {}
                }
            }
        }
        match brane.find_enclosing_stmt_and_brane(storage) {
            Some((outer_stmt, _)) => stmt = outer_stmt,
            None => return false,
        }
    }
    false
}

/// Guard against runaway recursion on pathologically deep trees: the reference stepper's depth cap, and the
/// bound on `search_name_finds_this_creation`'s climb. The resumable stepper does NOT use it
/// (`stepper::MAX_PATH_DEPTH`).
const MAX_DEPTH: usize = 100;

/// Carries `step`'s scope down the tree: `current_statement`/`current_brane` (the IB/AB search anchors),
/// `has_ancestral_sfm` (threaded through to `clone_stmt_result`/`revive_constanic` by `IndexFir`'s
/// contexted/anchored dispatch) and `under_sff`.
///
/// The two mark fields are step PARAMETERS, not flags on a node (FOOP-37 §4): a node copied out from
/// beneath a mark is simply no longer beneath it, so a constanic copy has nothing to maintain.
///
/// - `has_ancestral_sfm` — set on descending through a `StayFoolish`. Everything beneath still steps and
///   every search still scans; the copy a search takes of what it found keeps state.
/// - `under_sff` — set on descending through a `StayFullyFoolish`. Everything beneath still steps; an
///   UNANCHORED search (`Search`/`Index` with `anchored: false`) is intercepted at the moment it would
///   scan and settles `Econstanic` instead.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct ArenaScope {
    current_statement: Option<FirPointer>,
    current_brane: Option<FirPointer>,
    has_ancestral_sfm: bool,
    under_sff: bool,
    /// Set on descending into the COPY a `UnstayFoolish` made (FOOP-26 §3, FOOP-37 Part V). It is
    /// absorbing: beneath it `has_ancestral_sfm` is never set, so every further copy resets state.
    under_ufm: bool,
}

/// The original root descent: the recursion behind [`FirPointer::step_reference`], carrying the depth counter.
/// Unchanged in behaviour from before the resumable stepper; the child scope now comes from the shared
/// `stepper::child_scope`, and the cap from `stepper::reference_depth_cap()` (`MAX_DEPTH` by default).
fn step_inner(ptr: FirPointer, storage: &mut FVMStorage, scope: ArenaScope, depth: usize) -> FirPointer {
    storage.stats.descent_visits += 1;
    storage.stats.max_path_depth = storage.stats.max_path_depth.max(depth);
    if depth > stepper::reference_depth_cap() {
        return ptr;
    }
    // FOOP-86 §6.3 — THE HALT, checked BEFORE draining the next task. A statement that became unsteppable
    // recorded itself as this brane's cause while IT was being stepped; the remaining tasks in the queue
    // are the statements after it, and they must never be stepped. Checking here (rather than in the
    // brane's own `fir_op_step` arm, which only runs once the queue is already empty) is what makes "never
    // stepped" true.
    if halt_if_unsteppable(ptr, storage) {
        return ptr;
    }
    let front = storage.with_mut(ptr, |fir| fir.front_task());
    match front {
        Some(front_ptr) => {
            if storage.get_nyes(front_ptr).is_constanic() {
                storage.with_mut(ptr, |fir| fir.pop_front_task());
            } else {
                let child_scope = stepper::child_scope(storage, ptr, front_ptr, scope);
                step_inner(front_ptr, storage, child_scope, depth + 1);
            }
            ptr
        }
        None => {
            fir_op_step(ptr, storage, scope);
            ptr
        }
    }
}

/// Enum dispatch for `fir_op_step`, one arm per [`FirSpec`] variant (rust_instructions.md §7: preferred
/// over `dyn` when the variant set is closed and known). The match is exhaustive with no fallback arm, so a
/// future 15th kind added without its own arm is a compile error naming the missing variant, not a silent
/// or panicking catch-all.
fn fir_op_step(ptr: FirPointer, storage: &mut FVMStorage, scope: ArenaScope) {
    let spec = storage.get(ptr).clone();
    match spec {
        // An IndepInt has no children or tasks, so there is no Braning phase — one step settles it.
        FirSpec::IndepInt { .. } => {
            if !storage.get_nyes(ptr).is_constanic() {
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Constant));
            }
        }
        FirSpec::Nk { .. } => {
            if !storage.get_nyes(ptr).is_constanic() {
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
            }
        }
        // `Operator` is not brane-like — it has no `stmt_count`/ `is_brane_like` override.
        FirSpec::Operator { .. } => match storage.get_nyes(ptr) {
            Nyes::Prembrionic | Nyes::Embryonic => {
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                let all_foolish_children_conclusive =
                    children.iter().all(|&c| storage.get_nyes(c).is_conclusive());
                if !all_foolish_children_conclusive {
                    for child in children {
                        storage.with_mut(ptr, |fir| fir.push_task(child));
                    }
                }
            }
            Nyes::Braning => combine(ptr, storage),
            _ => {}
        },
        // Push the body as a task; once it's constanic, adopt its NYES. If this statement's name is
        // null-characterized, run the FOOP-33 §4 refusal checks (`check_null_const_conflict`/
        // `check_rename_of_named_creation`) first — a name-constant redefinition or a named-creation rename
        // is caught and recorded via `nf_reason` before the body's value is adopted.
        FirSpec::Statement { .. } => match storage.get_nyes(ptr) {
            Nyes::Prembrionic | Nyes::Embryonic => {
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                for child in children {
                    storage.with_mut(ptr, |fir| fir.push_task(child));
                }
            }
            Nyes::Braning => {
                if let Some(&body) = storage.foolish_children(ptr).first() {
                    let body_nyes = storage.get_nyes(body);
                    if body_nyes.is_constanic() {
                        let is_nully = match storage.get(ptr) {
                            FirSpec::Statement { identifier, .. } => {
                                identifier.is_nully_characterizing_coordinate_name()
                            }
                            _ => false,
                        };
                        if is_nully {
                            // `check_null_const_conflict`'s `ib_search_by_pattern` call wants the SEARCHING
                            // STATEMENT (it derives the home brane and index from `ptr` itself), but its
                            // `ab_search_by_pattern` call wants the STARTING BRANE that `_ab_search` climbs
                            // from. Passing the statement itself there would make
                            // `current_brane.get_my_statement() == current_brane` trivially true (a
                            // statement's own home statement is itself) and short-circuit to `None`
                            // immediately — so `ptr`'s home brane, not `ptr`, goes to the
                            // `ab_search_by_pattern` call.
                            let home_brane = ptr.home_brane(storage);
                            search_dispatch::check_null_const_conflict(
                                storage,
                                ptr,
                                body,
                                Some(ptr),
                                home_brane,
                            );
                            search_dispatch::check_rename_of_named_creation(storage, ptr, body);
                        }
                        // Route 3 (FOOP-86 §6.2) — recoordination. A statement whose settled VALUE is a
                        // brane brings that brane's members into this context. If one of them is a
                        // null-characterized name already defined here, the brane cannot be coordinated in:
                        // THIS STATEMENT is the unsteppable one, so the check runs on the statement holding
                        // the value, not on the members it would have introduced.
                        search_dispatch::check_recoordinated_null_const_conflict(storage, ptr, body);
                        // Do NOT clobber a terminal state the route checks above already reached.
                        // `check_recoordinated_null_const_conflict` settles THIS statement NK (FOOP-86 §6.2
                        // route 3) and the route 1/4 checks may have halted the brane; writing `body_nyes`
                        // unconditionally would erase either. Same clobbering class as the
                        // `name_search_step` Embryonic bug.
                        if !storage.get_nyes(ptr).is_constanic() {
                            storage.with_mut(ptr, |fir| fir.set_nyes(body_nyes));
                        }
                    }
                }
            }
            _ => {}
        },
        FirSpec::Brane { .. } => match storage.get_nyes(ptr) {
            Nyes::Prembrionic | Nyes::Embryonic => {
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                if children.is_empty() {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Constant));
                } else {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                    for child in children {
                        storage.with_mut(ptr, |fir| fir.push_task(child));
                    }
                }
            }
            Nyes::Braning => {
                // FOOP-86 §6.3's halt is checked in `step_inner`, before each task is drained — see
                // there. `decide_brane_nyes` re-asserts it anyway: the classifier never returns NK, so
                // a halted brane reaching here must not be reclassified.
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                if let Some(nyes) = decide_brane_nyes(storage, ptr, &children) {
                    storage.with_mut(ptr, |fir| fir.set_nyes(nyes));
                }
            }
            _ => {}
        },
        // A no-op — a `FoolRef` is born `Constant` at construction (see
        // `push_search_result_pair`) and never needs stepping.
        FirSpec::FoolRef { .. } => {}
        // Once its wrapped `expr` is constanic, expose EXPR'S OWN resolved value (its `ubc_children[0]`, or
        // `expr` itself if it has none) as this node's own `ubc_children[0]`, adopting that value's `Nyes`.
        // SF unwraps to a shared value; it never produces a genuinely new node of its own.
        FirSpec::StayFoolish => match storage.get_nyes(ptr) {
            Nyes::Prembrionic | Nyes::Embryonic => {
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                if children.is_empty() {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Constant));
                } else {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                    for child in children {
                        storage.with_mut(ptr, |fir| fir.push_task(child));
                    }
                }
            }
            Nyes::Braning => {
                if let Some(&expr) = storage.foolish_children(ptr).first() {
                    let expr_nyes = storage.get_nyes(expr);
                    if expr_nyes.is_constanic() {
                        let (result, result_nyes) =
                            match FirCursor::new(expr, storage).ubc_children().first().copied() {
                                Some(r) => (r, storage.get_nyes(r)),
                                None => (expr, expr_nyes),
                            };
                        let me = storage.get_mut(ptr);
                        me.push_ubc_child(result, result_nyes);
                        me.set_nyes(result_nyes);
                    }
                }
            }
            _ => {}
        },
        // Same value-unwrap shape as `StayFoolish`, with two differences: (1) SFF always moves to `Braning`
        // and pushes tasks unconditionally — there is no empty-children short-circuit; (2) the constanic
        // `Nyes` goes through `nyes_from_found`: an SFF wrapper can never itself be Econstanic — an
        // Econstanic result means SFF is still WAITING on it (Woconstanic), while the pushed result keeps
        // its own Econstanic unchanged.
        // UFM (FOOP-26 §3; FOOP-37 Part V): step the written content; then take a constanic copy of what
        // it resolved to with every SF and SFF mark removed at every depth and every state reset; then
        // step that copy and adopt its result. The mark is consumed producing the result.
        FirSpec::UnstayFoolish => match storage.get_nyes(ptr) {
            Nyes::Prembrionic | Nyes::Embryonic => {
                let content = storage.foolish_children(ptr).first().copied();
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                if let Some(content) = content {
                    storage.with_mut(ptr, |fir| fir.push_task(content));
                }
            }
            Nyes::Braning => {
                let Some(&content) = storage.foolish_children(ptr).first() else {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
                    return;
                };
                if !storage.get_nyes(content).is_constanic() {
                    return;
                }
                let copy = match FirCursor::new(ptr, storage).ubc_children().first().copied() {
                    Some(copy) => copy,
                    None => {
                        let copy = storage.revive_unstaying(content.value(storage), ptr);
                        FirCursorMut::new(ptr, storage).push_ubc_child(copy);
                        copy
                    }
                };
                let copy_nyes = storage.get_nyes(copy);
                if copy_nyes.is_constanic() {
                    storage.with_mut(ptr, |fir| fir.set_nyes(nyes_from_found(copy_nyes)));
                }
            }
            _ => {}
        },
        FirSpec::StayFullyFoolish => match storage.get_nyes(ptr) {
            Nyes::Prembrionic | Nyes::Embryonic => {
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                for child in children {
                    storage.with_mut(ptr, |fir| fir.push_task(child));
                }
            }
            Nyes::Braning => {
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                if decide_nyes_due_to_children(storage, &children).is_some()
                    && let Some(&expr) = children.first()
                {
                    let expr_nyes = storage.get_nyes(expr);
                    let (result, result_nyes) =
                        match FirCursor::new(expr, storage).ubc_children().first().copied() {
                            Some(r) => (r, storage.get_nyes(r)),
                            None => (expr, expr_nyes),
                        };
                    let constanic_nyes = nyes_from_found(result_nyes);
                    let me = storage.get_mut(ptr);
                    me.push_ubc_child(result, result_nyes);
                    me.set_nyes(constanic_nyes);
                }
            }
            _ => {}
        },
        // Same shape as `Brane`'s arm — a `ConcatHelper` is transparent, inheriting brane-shaped stepping.
        FirSpec::ConcatHelper => match storage.get_nyes(ptr) {
            Nyes::Prembrionic | Nyes::Embryonic => {
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                if children.is_empty() {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Constant));
                } else {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                    for child in children {
                        storage.with_mut(ptr, |fir| fir.push_task(child));
                    }
                }
            }
            Nyes::Braning => {
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                if let Some(nyes) = decide_brane_nyes(storage, ptr, &children) {
                    storage.with_mut(ptr, |fir| fir.set_nyes(nyes));
                }
            }
            _ => {}
        },
        // Every element must resolve to a brane, or the whole concatenation is NK (with the offending
        // indexes named); if some elements are still unresolved (not yet brane-like but not a type error
        // either) the concatenation waits (`Woconstanic`). Once every element is brane-like,
        // `populate_concat_helpers` builds and joins the merged lines exactly once (`helpers_populated`
        // below is that gate).
        FirSpec::Concatenation { .. } => match storage.get_nyes(ptr) {
            Nyes::Prembrionic | Nyes::Embryonic => {
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                if children.is_empty() {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Constant));
                } else {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                    for child in children {
                        storage.with_mut(ptr, |fir| fir.push_task(child));
                    }
                }
            }
            Nyes::Braning => {
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                let mut all_brane_like = true;
                let mut type_errors: Vec<usize> = Vec::new();
                for (idx, &elem) in children.iter().enumerate() {
                    let resolved = elem.value(storage);
                    let brane_like = FirCursor::new(resolved, storage).is_brane_like();
                    all_brane_like &= brane_like;
                    if !brane_like && storage.get_nyes(elem).is_constantew() {
                        type_errors.push(idx);
                    }
                }

                if !type_errors.is_empty() {
                    let list = type_errors
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(",");
                    let nk_ptr = storage.make_orphan_child(
                        ptr,
                        FirSpec::Nk {
                            reason: format!(
                                "concatenation constituent indexes where it's not a brane: {list}"
                            ),
                        },
                    );
                    let me = storage.get_mut(ptr);
                    me.push_ubc_child(nk_ptr, Nyes::Nk);
                    me.set_nyes(Nyes::Nk);
                    return;
                }
                if !all_brane_like {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
                    return;
                }

                // Two-pass: the first pass builds the helper(s) and pushes them as tasks, staying
                // pre-constanic so the driver drains the helpers' own stepping before re-entry; the second
                // pass settles from the DRAINED helper results (the joined/recoordinated copies), not the
                // raw elements.
                let already_populated = storage.get_mut(ptr).helpers_populated();
                if !already_populated {
                    storage.get_mut(ptr).set_helpers_populated();
                    search_dispatch::populate_concat_helpers(storage, ptr);
                    let helpers: Vec<FirPointer> = FirCursor::new(ptr, storage).ubc_children().to_vec();
                    for helper in helpers {
                        storage.with_mut(ptr, |fir| fir.push_task(helper));
                    }
                } else {
                    let helpers: Vec<FirPointer> = FirCursor::new(ptr, storage).ubc_children().to_vec();
                    // A MERGED brane halted by a conflicting null-const (FOOP-86 §6.2 route 2)
                    // carries the cause on the HELPER, not on this node, so the halt must be read
                    // from the helpers. Without this a halted merge would be reclassified CONSTANT
                    // and lose its `!! NK:` annotation — the classifier never returns NK.
                    let decided_nyes = if helpers.is_empty() {
                        Nyes::Constant
                    } else if helpers.iter().any(|&h| storage.unsteppable_cause(h).is_some()) {
                        Nyes::Nk
                    } else {
                        decide_nyes_due_to_children(storage, &helpers).unwrap_or(Nyes::Constant)
                    };
                    storage.with_mut(ptr, |fir| fir.set_nyes(decided_nyes));
                }
            }
            _ => {}
        },
        // A no-op — a creation is born `Independent` at construction and never needs stepping.
        FirSpec::Creation => {}
        // Same two-phase shape as `Operator`: push operands, then combine once Braning.
        FirSpec::Comparison { op } => match storage.get_nyes(ptr) {
            Nyes::Prembrionic | Nyes::Embryonic => {
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                for child in children {
                    storage.with_mut(ptr, |fir| fir.push_task(child));
                }
            }
            Nyes::Braning => {
                let operands: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();
                let any_unevaluated_here = operands.iter().any(|&o| {
                    storage
                        .foolish_children(o)
                        .first()
                        .is_some_and(|&inner| storage.get_nyes(inner) == Nyes::Econstanic)
                });
                if any_unevaluated_here {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic));
                    return;
                }

                // An operand that resolved to something still WAITING is not a non-integer: the comparison
                // waits with it (FOOP-37 §8 — beneath an SFF this runs while its operands are unresolved).
                let any_waiting = operands.iter().any(|&o| {
                    matches!(
                        storage.get_nyes(o.value(storage)),
                        Nyes::Econstanic | Nyes::Woconstanic
                    )
                });
                if any_waiting {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
                    return;
                }

                // Read each operand THROUGH its SFF wrapper: `.value()` follows the constanic chain to
                // whatever the recoordinated index landed on.
                let values: Vec<Option<i64>> = operands
                    .iter()
                    .map(|&o| {
                        let resolved = o.value(storage);
                        FirCursor::new(resolved, storage).as_i64()
                    })
                    .collect();

                let (Some(&Some(left)), Some(&Some(right))) = (values.first(), values.get(1)) else {
                    // The operands DID evaluate here, and at least one is not an integer. Only integers are
                    // comparable (FOOP-33 §5, same principle `default_equal` follows).
                    let nk_ptr = storage.make_orphan_child(
                        ptr,
                        FirSpec::Nk {
                            reason: "comparison: non-integer operand".to_string(),
                        },
                    );
                    storage.with_mut(nk_ptr, |fir| fir.set_nyes(Nyes::Nk));
                    let me = storage.get_mut(ptr);
                    me.push_ubc_child(nk_ptr, Nyes::Nk);
                    me.set_alarm_reason("comparison: non-integer operand".to_string());
                    me.set_nyes(Nyes::Nk);
                    return;
                };

                let verdict = op.compare(left, right);
                // Resolve `'True`/`'False` by ordinary ancestral search from THIS comparison's own position
                // — it lives inside system.foo, so the search finds the very creations system.foo declares
                // (FOOP-33 §5: referentially identical to a user's own `'True` reference).
                let name = if verdict { "'True" } else { "'False" };
                let home_brane = ptr.home_brane(storage);
                let boolean = search_dispatch::ab_search_by_pattern(storage, name, home_brane)
                    .and_then(|(found, _)| search_dispatch::statement_value_for_comparison(storage, found))
                    .map(|body| body.value(storage));
                let Some(boolean) = boolean else {
                    // system.foo always defines 'True/'False; failing to find one means the prelude itself
                    // is malformed — an interpreter defect, not an unevaluable program. No `Result` to
                    // propagate through `fir_op_step`'s arena signature yet (same convention as
                    // `IndexFir`'s unanchored-offset invariant panic above), so this states the same
                    // invariant via `panic!`.
                    panic!(
                        "system.foo must define 'True and 'False, but {} could not resolve one",
                        op.searchable_name()
                    );
                };
                let clone = storage.revive_constanic(boolean, ptr, 0, scope.has_ancestral_sfm, false);
                let mut cursor = FirCursorMut::new(ptr, storage);
                cursor.push_ubc_child(clone);
                cursor.set_nyes(Nyes::Constant);
            }
            _ => {}
        },
        FirSpec::Search { is_value_search, .. } => {
            if is_value_search {
                search_dispatch::value_search_step(storage, ptr, scope.has_ancestral_sfm, scope.under_sff);
            } else {
                search_dispatch::name_search_step(
                    storage,
                    ptr,
                    scope.current_statement,
                    scope.current_brane,
                    scope.has_ancestral_sfm,
                    scope.under_sff,
                );
            }
        }
        FirSpec::Index {
            offset,
            anchored,
            contexted,
            by_ref: _,
            edge,
        } => {
            // FOOP-37 §5: only what an UNANCHORED search brings back is carried in suspension.
            let keep_state = scope.has_ancestral_sfm && !anchored;
            match storage.get_nyes(ptr) {
                Nyes::Prembrionic | Nyes::Embryonic => {
                    if anchored {
                        let anchor = storage.foolish_children(ptr)[0];
                        storage.with_mut(ptr, |fir| {
                            fir.push_task(anchor);
                            fir.set_nyes(Nyes::Braning);
                        });
                    } else if !FirCursor::new(ptr, storage).ubc_children().is_empty() {
                        // An index that a constanic copy reset arrives here already holding what it found.
                        // Scanning again would push a second result — searches hold exactly one — so it
                        // settles from the one it has, as a reset name search does.
                        storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                    } else if scope.under_sff {
                        // FOOP-37 §4: beneath an SFF an unanchored index does not scan.
                        storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic));
                    } else {
                        // An unanchored non-negative offset is a construction-time invariant violation the
                        // compiler itself should never produce — only
                        // `Astn::HeadTail`/`Astn::UnanchoredSeek` build unanchored `Index` nodes, and
                        // always with negative offsets — so this is a bug to panic on, not a reachable
                        // runtime program state.
                        assert!(offset < 0, "unanchored index requires negative offset");
                        match ptr.find_enclosing_stmt_and_brane(storage) {
                            Some((stmt_ref, brane_ref)) => {
                                match brane_ref.find_stmt_index(storage, stmt_ref) {
                                    Some(idx) => {
                                        // Saturating: an index literal may be any i32, and an overflowed target must MISS, not panic.
                                        let target = (idx as i32).saturating_add(offset);
                                        let len =
                                            FirCursor::new(brane_ref, storage).stmt_count().unwrap_or(0)
                                                as i32;
                                        if target < 0 || target >= len {
                                            // FOOP-37 ruling R7 (2026-12-17, reversing R1): an unanchored
                                            // `#-N` that runs off the front of its brane has MISSED, as an
                                            // unanchored name search misses. It settles ECONSTANIC and
                                            // counts again when its brane is joined behind another.
                                            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic));
                                        } else {
                                            let mut nav = search_engine::BraneNavigator::new(
                                                storage, brane_ref, true,
                                            );
                                            let predicate = search_engine::SearchPredicate::Index(target);
                                            match search_engine::contextful_search_scan_no_body_check(
                                                storage, &mut nav, &predicate,
                                            ) {
                                                search_engine::ScanOutcome::Found(stmt) => {
                                                    let body =
                                                        storage.foolish_children(stmt).first().copied();
                                                    match body {
                                                        Some(_)
                                                            if search_dispatch::found_by_reference(
                                                                storage, ptr, stmt,
                                                            ) => {}
                                                        Some(_) => {
                                                            let clone = search_dispatch::clone_stmt_result(
                                                                storage, stmt, ptr, keep_state,
                                                            );
                                                            let mut cursor =
                                                                FirCursorMut::new(ptr, storage);
                                                            cursor.push_search_result_pair(clone, stmt);
                                                            cursor.set_nyes(Nyes::Braning);
                                                        }
                                                        None => storage
                                                            .with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk)),
                                                    }
                                                }
                                                _ => storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk)),
                                            }
                                        }
                                    }
                                    None => storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk)),
                                }
                            }
                            None => storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk)),
                        }
                    }
                }
                Nyes::Braning => {
                    if !FirCursor::new(ptr, storage).ubc_children().is_empty() {
                        search_dispatch::settle_from_ubc_result(storage, ptr);
                    } else if contexted && anchored {
                        let anchor = storage.foolish_children(ptr)[0];
                        let fool_ref_fir = FirCursor::new(anchor, storage).ubc_children().get(1).copied();
                        let contexted_result = fool_ref_fir.and_then(|frf| {
                            let referent = FirCursor::new(frf, storage).as_fool_ref_referent()?;
                            let h_brane = referent.home_brane(storage)?;
                            let p = h_brane.find_stmt_index(storage, referent)?;
                            let len = FirCursor::new(h_brane, storage).stmt_count().unwrap_or(0) as i32;
                            // `X&^` / `X&$` address the edge of the home brane itself (FOOP-23 §C.3), not a
                            // place relative to the anchor; `edge` offsets are absolute (`-1` is the tail).
                            // `&#N` is relative. Saturating: an overflowed target is out of the brane and
                            // must MISS, not panic.
                            let target = if !edge {
                                (p as i32).saturating_add(offset)
                            } else if offset < 0 {
                                len + offset
                            } else {
                                offset
                            };
                            if target < 0 || target >= len {
                                return None;
                            }
                            let mut nav = search_engine::BraneNavigator::new(storage, h_brane, true);
                            let predicate = search_engine::SearchPredicate::Index(target);
                            match search_engine::contextful_search_scan_no_body_check(
                                storage, &mut nav, &predicate,
                            ) {
                                search_engine::ScanOutcome::Found(stmt) => Some(stmt),
                                _ => None,
                            }
                        });
                        match contexted_result {
                            Some(stmt) if search_dispatch::found_by_reference(storage, ptr, stmt) => {}
                            Some(stmt) => {
                                let clone =
                                    search_dispatch::clone_stmt_result(storage, stmt, ptr, keep_state);
                                let mut cursor = FirCursorMut::new(ptr, storage);
                                cursor.push_search_result_pair(clone, stmt);
                            }
                            None => {
                                if !storage.get_nyes(anchor).is_constanic() {
                                    // Anchor still stepping — no progress this call; leave NYES as-is.
                                } else if anchor.is_waiting_anchor(storage) {
                                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
                                } else {
                                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
                                }
                            }
                        }
                    } else if anchored {
                        let anchor = storage.foolish_children(ptr)[0];
                        let resolved = anchor.value(storage);
                        // FOOP-86 §6.4b: an anchor that resolves to a HALTED brane cannot be indexed into —
                        // the brane has no meaning, so no position in it can be meaningfully addressed.
                        // Checked before `is_brane_like`, which a halted brane still satisfies.
                        if storage.unsteppable_cause(resolved).is_some() {
                            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
                            return;
                        }
                        if anchor.is_waiting_anchor(storage) {
                            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
                            return;
                        }
                        if !FirCursor::new(resolved, storage).is_brane_like() {
                            // FOOP-75 §7: settling NK is only half the answer — name the offending anchor
                            // when it is itself nameable (an integer literal), so the rendered output reads
                            // `d =$ ??? (4 is not a brane)` instead of a bare miss. When the anchor is some
                            // other FIR (commonly a search that itself settled NK), there is no value to
                            // name — leave the result unset so the existing failed-anchor rendering shows
                            // through unchanged.
                            let named = FirCursor::new(resolved, storage).as_i64().map(|v| v.to_string());
                            if let Some(shown) = named {
                                let reason = format!("{shown} is not a brane");
                                let nk_ptr = storage.make_orphan_child(
                                    ptr,
                                    FirSpec::Nk {
                                        reason: reason.clone(),
                                    },
                                );
                                storage.with_mut(nk_ptr, |fir| fir.set_nyes(Nyes::Nk));
                                let me = storage.get_mut(ptr);
                                me.push_ubc_child(nk_ptr, Nyes::Nk);
                                me.set_alarm_reason(reason);
                            }
                            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
                            return;
                        }
                        let mut nav = search_engine::BraneNavigator::new(storage, resolved, true);
                        let predicate = search_engine::SearchPredicate::Index(offset);
                        match search_engine::contextful_search_scan_no_body_check(
                            storage, &mut nav, &predicate,
                        ) {
                            search_engine::ScanOutcome::Found(stmt) => {
                                let body = storage.foolish_children(stmt).first().copied();
                                match body {
                                    Some(_) if search_dispatch::found_by_reference(storage, ptr, stmt) => {}
                                    Some(_) => {
                                        let clone = search_dispatch::clone_stmt_result(
                                            storage, stmt, ptr, keep_state,
                                        );
                                        let mut cursor = FirCursorMut::new(ptr, storage);
                                        cursor.push_search_result_pair(clone, stmt);
                                    }
                                    None => storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk)),
                                }
                            }
                            _ => storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk)),
                        }
                    } else {
                        storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
                    }
                }
                _ => {}
            }
        }
    }
}

/// Remaps a found node's `Nyes` for the caller's own settlement: Econstanic/Woconstanic → Woconstanic;
/// Constant/Independent → Constant; Nk → Nk; anything else (pre-constanic) passes through unchanged.
fn nyes_from_found(found: Nyes) -> Nyes {
    match found {
        Nyes::Econstanic | Nyes::Woconstanic => Nyes::Woconstanic,
        Nyes::Constant | Nyes::Independent => Nyes::Constant,
        Nyes::Nk => Nyes::Nk,
        other => other,
    }
}

/// FOOP-86 §6.3's halt. Returns `true` when `brane` has an unsteppable cause
/// and the halt was performed, `false` when there is nothing to halt.
///
/// What the halt does, in the order §6.3 specifies:
///
/// 1. **Stepping stops** — the remaining task queue is discarded, so no
///    statement after the cause is ever stepped.
/// 2. **The remainder settles `Nk`** — every statement strictly after the
///    cause that has not reached a constanic state. This is BOOKKEEPING, not
///    evaluation: no stepping is performed for them, no per-statement finding
///    is computed. It is required because a literally-untouched statement sits
///    at `Prembrionic`, which is pre-constanic — `decide_nyes_due_to_children`
///    would then hold the brane at `Braning` forever (spinning to the
///    iteration cap) and the renderer would annotate `!! PREMBRIONIC` instead
///    of the NK §6.5a specifies. See §6.4's "⚠ Implementation tension".
/// 3. **The brane takes `Nk` DIRECTLY** — not through
///    `decide_nyes_due_to_children`. The brane is NK because it failed to
///    finish its own work, not because a member is NK (§6.4c); a brane
///    containing an NK value is perfectly valid. Setting it here rather than
///    letting the rollup infer it also keeps this rule correct if the rollup's
///    own NK-propagation is ever changed (§6.6b).
///
/// The statement named by `unsteppable_cause` is NOT touched — it stepped
/// normally and reverts to Foolish with its honest value (§6.3).
fn halt_if_unsteppable(brane: FirPointer, storage: &mut FVMStorage) -> bool {
    let Some(cause) = storage.unsteppable_cause(brane) else {
        return false;
    };
    if storage.get_nyes(brane) == Nyes::Nk {
        return true; // already halted; nothing left to do, but still halted.
    }
    while storage.with_mut(brane, |fir| fir.front_task()).is_some() {
        storage.with_mut(brane, |fir| fir.pop_front_task());
    }
    let statements: Vec<FirPointer> = storage.foolish_children(brane).to_vec();
    let after_cause = statements
        .iter()
        .position(|&s| s == cause)
        .map_or(statements.len(), |i| i + 1);
    for &stmt in &statements[after_cause..] {
        // The statement AND its body: the renderer annotates from the body (§6.5a), and
        // `decide_nyes_due_to_children` walks statements, so both must leave the pre-constanic states or
        // the brane spins and the output reads `!! PREMBRIONIC` instead of the specified NK.
        let bodies: Vec<FirPointer> = storage.foolish_children(stmt).to_vec();
        for body in bodies {
            if !storage.get_nyes(body).is_constanic() {
                storage.with_mut(body, |fir| fir.set_nyes(Nyes::Nk));
            }
        }
        if !storage.get_nyes(stmt).is_constanic() {
            storage.with_mut(stmt, |fir| fir.set_nyes(Nyes::Nk));
        }
    }
    storage.with_mut(brane, |fir| fir.set_nyes(Nyes::Nk));
    true
}

/// Classifies a Braning node's decided `Nyes` from its children's states, in priority order:
/// all-Independent → Independent; all-Constant (nothing pending) → Constant; any pre-constanic child →
/// Braning (keep waiting — this is the one outcome that is NOT constanic); else any Econstanic/ Woconstanic
/// → Woconstanic; else any Nk → Nk.
/// Classifies a brane-like node's settled `Nyes` from its children's states.
///
/// **This function never returns NK.** A brane is NK if and only if it contains an unsteppable
/// statement (FOOP-94, as amended by the human 2026-09-23), and that NK is written directly by
/// `halt_if_unsteppable` rather than derived here. Brane NK is therefore a record of a run-time
/// error (FOOP-86 §6.2a), not a rollup of member states.
///
/// So an NK member never contaminates its brane, however many there are: a brane holding one
/// failed division — or holding nothing but failed divisions — still classifies conclusively,
/// because it did its own part correctly (§6.4c). The members stay NK and stay searchable; only
/// the container's classification changes.
///
/// NK does **not** count as Independent-like. A brane of Independents plus one NK classifies
/// CONSTANT, not INDEPENDENT — deliberately conservative: INDEPENDENT asserts "no context
/// dependencies at all", which an NK member's unresolved history does not support.
///
/// Cascade, first match wins:
///
/// | # | Condition | Result |
/// |---|-----------|--------|
/// | 1 | all INDEPENDENT | INDEPENDENT |
/// | 2 | all ∈ {CONSTANT, INDEPENDENT, NK} | CONSTANT |
/// | 3 | any pre-constanic | BRANING (keep stepping) |
/// | 4 | any ECONSTANIC/WOCONSTANIC | WOCONSTANIC |
fn decide_nyes_due_to_children(storage: &FVMStorage, children: &[FirPointer]) -> Option<Nyes> {
    let mut all_independent = true;
    let mut conclusive_or_nk = true;
    let mut preconstanic_count = 0usize;
    let mut econstanic_woconstanic_count = 0usize;

    for &c in children {
        let nyes = storage.get_nyes(c);
        if nyes != Nyes::Independent {
            all_independent = false;
        }
        match nyes {
            Nyes::Prembrionic | Nyes::Embryonic | Nyes::Braning => {
                preconstanic_count += 1;
                conclusive_or_nk = false;
            }
            Nyes::Econstanic | Nyes::Woconstanic => {
                econstanic_woconstanic_count += 1;
                conclusive_or_nk = false;
            }
            Nyes::Nk | Nyes::Constant | Nyes::Independent => {}
        }
    }

    if all_independent {
        Some(Nyes::Independent)
    } else if conclusive_or_nk {
        Some(Nyes::Constant)
    } else if preconstanic_count > 0 {
        Some(Nyes::Braning)
    } else if econstanic_woconstanic_count > 0 {
        Some(Nyes::Woconstanic)
    } else {
        unreachable!("ALARM: decide_nyes_due_to_children: no decision made.")
    }
}

/// `decide_nyes_due_to_children` for a BRANE, with the halt honoured.
///
/// A brane halted by an unsteppable statement is NK, and that NK is the record of a run-time
/// error rather than a classification of its members (FOOP-86 §6.2a, FOOP-94 as amended
/// 2026-09-23). Reclassifying it would erase the halt: since the classifier never returns NK,
/// a halted brane would be relabelled CONSTANT and its `!! NK:` annotation would vanish.
///
/// This was a live regression, caught by `foop/86/unsteppable_concat_merge`. It was previously
/// MASKED: the old any-NK-child rule happened to re-derive the same NK the halt had written, so
/// nothing appeared to depend on the ordering. Removing that rule exposed the overwrite.
fn decide_brane_nyes(storage: &FVMStorage, brane: FirPointer, children: &[FirPointer]) -> Option<Nyes> {
    if storage.unsteppable_cause(brane).is_some() {
        return Some(Nyes::Nk);
    }
    decide_nyes_due_to_children(storage, children)
}

/// NK reason of an operator whose `i64` result is not representable (README §"NK from arithmetic").
const OVERFLOW: &str = "integer overflow";

/// Resolves an `Operator` node once all its operands are known: an NK
/// operand short-circuits to NK, a non-integer operand yields `Woconstanic`
/// (not yet resolvable), division/modulo by zero and `i64` overflow produce NK, and otherwise
/// the arithmetic result becomes a fresh `Constant` `IndepInt` child.
///
/// Building the result node directly under `ptr` needs no separate
/// build-standalone-then-reparent step: `create_child`/`make_orphan_child`
/// already produce an already-parented node, so `revive_constanic` (which
/// exists for relocating an *existing* subtree into a new context) has
/// nothing to do here.
fn combine(ptr: FirPointer, storage: &mut FVMStorage) {
    let op = match storage.get(ptr) {
        FirSpec::Operator { op } => op.clone(),
        other => unreachable!("combine called on non-Operator spec: {other:?}"),
    };
    let children: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();

    let any_nk = children.iter().any(|&c| storage.get_nyes(c) == Nyes::Nk);
    if any_nk {
        let reason = children
            .iter()
            .find_map(|&c| {
                if storage.get_nyes(c) == Nyes::Nk {
                    let cursor = FirCursor::new(c, storage);
                    cursor.as_nk_reason().map(str::to_string)
                } else {
                    None
                }
            })
            .unwrap_or_else(|| "operator nk".to_string());
        let nk_ptr = storage.make_orphan_child(ptr, FirSpec::Nk { reason });
        let me = storage.get_mut(ptr);
        me.push_ubc_child(nk_ptr, Nyes::Nk);
        me.set_nyes(Nyes::Nk);
        return;
    }

    let values: Vec<i64> = children
        .iter()
        .filter_map(|&c| FirCursor::new(c, storage).as_i64())
        .collect();

    if values.len() != children.len() {
        storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
        return;
    }

    // `None` is an arithmetic fault (division by zero, or an `i64` overflow); the operator then settles NK
    // with the matching reason instead of panicking (debug) or wrapping (release).
    let outcome: Result<i64, &str> = match (op.as_str(), values.as_slice()) {
        ("+", &[x, y]) => x.checked_add(y).ok_or(OVERFLOW),
        ("-", &[x, y]) => x.checked_sub(y).ok_or(OVERFLOW),
        ("*", &[x, y]) => x.checked_mul(y).ok_or(OVERFLOW),
        ("/" | "%", &[_, 0]) => Err("division by zero"),
        ("/", &[x, y]) => x.checked_div(y).ok_or(OVERFLOW),
        ("%", &[x, y]) => x.checked_rem(y).ok_or(OVERFLOW),
        ("-", &[x]) => x.checked_neg().ok_or(OVERFLOW),
        _ => {
            // The compiler is the only producer of `Operator` specs and only ever uses known operators, so
            // an unknown one here means the compiler and this dispatch have fallen out of sync — an
            // internal-consistency bug, not a runtime error to propagate.
            unreachable!("combine: unknown operator {op:?} ({} operands)", values.len())
        }
    };
    let result = match outcome {
        Ok(result) => result,
        Err(reason) => {
            let nk_ptr = storage.make_orphan_child(
                ptr,
                FirSpec::Nk {
                    reason: reason.to_string(),
                },
            );
            let me = storage.get_mut(ptr);
            me.push_ubc_child(nk_ptr, Nyes::Nk);
            me.set_nyes(Nyes::Nk);
            return;
        }
    };

    let result_ptr = storage.make_orphan_child(ptr, FirSpec::IndepInt { value: result });
    storage.with_mut(result_ptr, |fir| fir.set_nyes(Nyes::Constant));
    let me = storage.get_mut(ptr);
    me.push_ubc_child(result_ptr, Nyes::Constant);
    me.set_nyes(Nyes::Constant);
}

/// A [`FirPointer`] paired with a borrow of the [`FVMStorage`] to read it through. Captures storage once so
/// a run of navigation calls on one node doesn't repeat `&storage` at every call. Read-only: cheap to
/// construct and multiple calls through one (or several at once) compose freely, the same as any shared
/// borrow.
#[derive(Clone, Copy)]
pub struct FirCursor<'s> {
    ptr: FirPointer,
    storage: &'s FVMStorage,
}

impl<'s> FirCursor<'s> {
    /// Wraps `ptr` for reading through `storage`.
    pub fn new(ptr: FirPointer, storage: &'s FVMStorage) -> Self {
        Self { ptr, storage }
    }

    /// The pointer this cursor wraps — for callers that need pointer IDENTITY (e.g. cycle detection while
    /// walking a pre-constanic, possibly self-referential tree), not just the node it addresses.
    pub fn ptr(&self) -> FirPointer {
        self.ptr
    }

    /// This node's [`FirSpec`].
    pub fn node(&self) -> &'s FirSpec {
        self.storage.get(self.ptr)
    }

    pub fn foolish_children(&self) -> &'s [FirPointer] {
        self.storage.foolish_children(self.ptr)
    }

    pub fn ubc_children(&self) -> &'s [FirPointer] {
        let index = self.storage.validate(self.ptr);
        self.storage.slots[index].payload.ubc_children()
    }

    /// `ubc_children` first (the evaluator renders these as `result=`), then
    /// `foolish_children` — this render order is load-bearing for output.
    pub fn all_children(&self) -> impl Iterator<Item = FirPointer> + 's {
        self.ubc_children().iter().chain(self.foolish_children()).copied()
    }

    /// `None` only for the true structural root — see [`FirPointer::get_parent`].
    pub fn parent(&self) -> Option<FirPointer> {
        self.ptr.get_parent(self.storage)
    }

    pub fn is_root(&self) -> bool {
        self.ptr.is_root(self.storage)
    }

    pub fn get_nyes(&self) -> Nyes {
        self.storage.get_nyes(self.ptr)
    }

    pub fn front_task(&self) -> Option<FirPointer> {
        let index = self.storage.validate(self.ptr);
        self.storage.slots[index].payload.front_task()
    }

    pub fn home_brane(&self) -> Option<FirCursor<'s>> {
        self.ptr
            .home_brane(self.storage)
            .map(|p| FirCursor::new(p, self.storage))
    }

    pub fn statement(&self) -> FirCursor<'s> {
        FirCursor::new(self.ptr.get_my_statement(self.storage), self.storage)
    }

    /// Applies the constanic gate itself: `None` unless this node is constanic.
    pub fn settled_constanic_result(&self) -> Option<FirCursor<'s>> {
        self.ptr
            .settled_constanic_result(self.storage)
            .map(|p| FirCursor::new(p, self.storage))
    }

    /// `IndepInt` reports its own value directly; every other kind falls through to its constanic result. A
    /// kind with no constanic result answers `None`.
    pub fn as_i64(&self) -> Option<i64> {
        let end = FirCursor::new(self.ptr.value(self.storage), self.storage);
        let found = match end.node() {
            FirSpec::IndepInt { value } => Some(*value),
            _ => None,
        };
        #[cfg(debug_assertions)]
        if stepper::shadow_enabled() {
            assert_eq!(
                found,
                self.as_i64_walk(),
                "as_i64: the chain end disagrees with the plain walk"
            );
        }
        found
    }

    /// The old definition, iteratively: `Some` at the first `IndepInt` along the chain.
    #[cfg(debug_assertions)]
    fn as_i64_walk(&self) -> Option<i64> {
        let mut node = self.ptr;
        loop {
            if let FirSpec::IndepInt { value } = FirCursor::new(node, self.storage).node() {
                return Some(*value);
            }
            node = node.settled_constanic_result(self.storage)?;
        }
    }

    pub fn as_nk_reason(&self) -> Option<&'s str> {
        match self.node() {
            FirSpec::Nk { reason } => Some(reason),
            _ => None,
        }
    }

    pub fn as_op_name(&self) -> Option<&'s str> {
        match self.node() {
            FirSpec::Operator { op } => Some(op),
            FirSpec::Comparison { op } => Some(op.searchable_name()),
            _ => None,
        }
    }

    pub fn as_stmt_identifier(&self) -> Option<&'s Identifier> {
        match self.node() {
            FirSpec::Statement { identifier, .. } => Some(identifier),
            _ => None,
        }
    }

    pub fn as_stmt_line_number(&self) -> Option<usize> {
        match self.node() {
            FirSpec::Statement { line_number, .. } => Some(*line_number),
            _ => None,
        }
    }

    /// `Brane` and `ConcatHelper` report their foolish-children count. `Concatenation` is `Some(0)` only
    /// when genuinely empty (no helper populated and no elements); otherwise it's the sum of every
    /// `ubc_children` helper's own `stmt_count` (summed generally, though in practice there is at most one
    /// helper). Every other kind is `None` (not brane-like).
    pub fn stmt_count(&self) -> Option<usize> {
        match self.node() {
            FirSpec::Brane { .. } | FirSpec::ConcatHelper => Some(self.foolish_children().len()),
            FirSpec::Concatenation { .. } => {
                if self.ubc_children().is_empty() && self.foolish_children().is_empty() {
                    return Some(0);
                }
                Some(
                    self.ubc_children()
                        .iter()
                        .map(|&h| FirCursor::new(h, self.storage).stmt_count().unwrap_or(0))
                        .sum(),
                )
            }
            _ => None,
        }
    }

    /// `Brane` and `ConcatHelper` index their foolish children directly. `Concatenation` walks its
    /// `ubc_children` helpers in order, subtracting each helper's own `stmt_count` from `idx` until it
    /// lands inside one, then delegates to that helper's `stmt_at`.
    pub fn stmt_at(&self, idx: usize) -> Option<FirPointer> {
        match self.node() {
            FirSpec::Brane { .. } | FirSpec::ConcatHelper => self.foolish_children().get(idx).copied(),
            FirSpec::Concatenation { .. } => {
                let mut remaining = idx;
                for &helper in self.ubc_children() {
                    let helper_cursor = FirCursor::new(helper, self.storage);
                    let count = helper_cursor.stmt_count().unwrap_or(0);
                    if remaining < count {
                        return helper_cursor.stmt_at(remaining);
                    }
                    remaining -= count;
                }
                None
            }
            _ => None,
        }
    }

    /// Mirrors `crate::fir_trait::Fir::as_brane_characterizations`: `Brane`'s own override returns its
    /// characterizations' components.
    pub fn as_brane_characterizations(&self) -> &'s [String] {
        match self.node() {
            FirSpec::Brane { characterizations } => characterizations.components(),
            _ => &[],
        }
    }

    pub fn is_brane_like(&self) -> bool {
        self.stmt_count().is_some()
    }

    pub fn as_search_pattern(&self) -> Option<&'s str> {
        match self.node() {
            FirSpec::Search { pattern, .. } => Some(pattern),
            _ => None,
        }
    }

    pub fn as_search_anchored(&self) -> bool {
        matches!(self.node(), FirSpec::Search { anchored: true, .. })
    }

    pub fn as_search_is_value(&self) -> bool {
        matches!(
            self.node(),
            FirSpec::Search {
                is_value_search: true,
                ..
            }
        )
    }

    pub fn as_search_contexted(&self) -> bool {
        match self.node() {
            FirSpec::Search { contexted, .. } | FirSpec::Index { contexted, .. } => *contexted,
            _ => false,
        }
    }

    pub fn as_index_offset(&self) -> i32 {
        match self.node() {
            FirSpec::Index { offset, .. } => *offset,
            _ => 0,
        }
    }

    pub fn as_index_anchored(&self) -> bool {
        matches!(self.node(), FirSpec::Index { anchored: true, .. })
    }

    pub fn as_fool_ref_referent(&self) -> Option<FirPointer> {
        match self.node() {
            FirSpec::FoolRef { referent } => Some(*referent),
            _ => None,
        }
    }

    pub fn as_concat_provenance(&self) -> ConcatProvenance {
        match self.node() {
            FirSpec::Concatenation { provenance, .. } => *provenance,
            _ => ConcatProvenance::Juxtaposition,
        }
    }

    pub fn as_creation_display_name(&self, viewed_from: Option<FirPointer>) -> Option<String> {
        if !matches!(self.node(), FirSpec::Creation) {
            return None;
        }
        self.ptr.get_display_name(self.storage, viewed_from?)
    }
}

/// The mutating counterpart of [`FirCursor`]. Rust allows only one `&mut` at
/// a time, so unlike `FirCursor` this does NOT support "wrap once, call five
/// mutating methods" — each mutating call still needs its own `&mut`
/// reborrow under the hood. Its value is bundling `ptr`+`storage` for ONE
/// logical mutating operation, not batching several ([`FVMStorage::get_mut`]
/// is for "several writes with nothing storage-needing in between").
///
/// **Must never be held live across a call into [`FirPointer::step`].**
/// Rust's borrow checker enforces this at compile time: holding a live
/// `FirCursorMut` (or any `&mut FVMStorage` borrow) across a recursive
/// `step` call simply fails to compile.
pub struct FirCursorMut<'s> {
    ptr: FirPointer,
    storage: &'s mut FVMStorage,
}

impl<'s> FirCursorMut<'s> {
    /// Wraps `ptr` for mutating through `storage`.
    pub fn new(ptr: FirPointer, storage: &'s mut FVMStorage) -> Self {
        Self { ptr, storage }
    }

    /// A FIR owns its own `nyes`; it must never be changed from outside the FIR. The ONLY sanctioned
    /// writers are (1) a FIR on ITSELF, inside its own `fir_op_step`, and (2) construction. `pub(crate)`,
    /// not `pub`, is the enforcement.
    pub(crate) fn set_nyes(&mut self, n: Nyes) {
        self.storage.get_mut(self.ptr).set_nyes(n);
    }

    pub fn create_child(&mut self, spec: FirSpec) -> FirPointer {
        self.ptr.create_child(self.storage, spec)
    }

    pub fn push_ubc_child(&mut self, child: FirPointer) {
        let child_nyes = self.storage.get_nyes(child);
        self.storage.get_mut(self.ptr).push_ubc_child(child, child_nyes);
    }

    pub fn push_search_result(&mut self, result: FirPointer) {
        let result_nyes = self.storage.get_nyes(result);
        self.storage
            .get_mut(self.ptr)
            .push_search_result(result, result_nyes);
    }

    /// Pushes a search RESULT and its `FoolRef` bookkeeping entry to `ubc_children`, in that order — the
    /// FoolRef two-child invariant: `[0]` is the value every reader accesses via `.first()`, `[1]` is
    /// invisible to them. `referent` is the ORIGINAL found statement, not the cloned result — a genuinely
    /// shared `FirPointer` (see `revive_constanic`'s `FoolRef`-always-shares rule, which this invariant
    /// depends on).
    pub fn push_search_result_pair(&mut self, result: FirPointer, referent: FirPointer) {
        let fool_ref = self.create_child(FirSpec::FoolRef { referent });
        self.storage
            .with_mut(fool_ref, |fir| fir.set_nyes(Nyes::Constant));
        self.push_search_result(result);
        self.push_ubc_child(fool_ref);
    }

    pub fn clear_ubc_children(&mut self) {
        self.storage.get_mut(self.ptr).clear_ubc_children();
    }

    pub fn pop_front_task(&mut self) {
        self.storage.get_mut(self.ptr).pop_front_task();
    }

    pub fn push_task(&mut self, t: FirPointer) {
        self.storage.get_mut(self.ptr).push_task(t);
    }
}

/// Ends `$handle`'s borrow, evaluates `$reacquire` (which may itself need
/// `&mut FVMStorage` — e.g. a nested `create_child` call), then re-acquires a
/// fresh handle via the same accessor and binds it back to `$handle`. No
/// `unsafe`, no magic: pure sugar over "drop the borrow, do the
/// storage-needing thing, get the borrow back," which is otherwise legal
/// Rust but visually noisy to write out by hand at every site that needs it.
///
/// `$handle` is a `&mut`-typed borrow (e.g. `&mut ProtoBrane` from
/// `FVMStorage::get_mut`), so ending its borrow is `let _ = $handle;`, not
/// `drop($handle)` — `drop` on a `&mut T` reference is a no-op (it drops the
/// reference value itself, a `Copy`-free but trivially-droppable pointer, not
/// the pointee), which `clippy::drop_ref`/rustc's own `dropping_references`
/// lint catches. `let _ = ...` genuinely ends the borrow's lifetime at that
/// point under NLL, which is the actual effect this macro needs.
#[macro_export]
macro_rules! temporary_release {
    ($handle:ident, $reacquire:expr, $body:expr) => {{
        let _ = $handle;
        let __result = $body;
        let $handle = $reacquire;
        (__result, $handle)
    }};
}

impl FVMStorage {
    /// Also known as **"constanic clone."** "Revival" is the right word for
    /// what this does: it makes a
    /// copy of an already-constanic FIR for use in a new context
    /// (AB/IB recoordination — a named brane referenced elsewhere and
    /// detached/recloned into that new site), and the copy is given an
    /// EARLIER `Nyes` than the original whenever the original's constanic
    /// state was *context-dependent* rather than self-contained: an `Econstanic`/
    /// `Woconstanic` node (typically a constanic search result) is regressed
    /// back to `Embryonic` in the copy — brought back to an earlier point in
    /// its own lifecycle — so it re-settles fresh against its new home
    /// rather than carrying over an answer that was only ever valid in the
    /// old one (see `Nyes::transform_for_clone`). A context-independent
    /// constanic value (`Constant`/`Independent`/`Nk`) needs no such
    /// revival — its answer doesn't depend on where it lives — and is
    /// simply shared as-is (case 1 below), never rebuilt with a new `Nyes`.
    ///
    /// Recursive, per-node, matching on the source's [`FirSpec`] — NOT a
    /// bulk subtree copy. Preserves:
    ///
    /// 1. **Share-not-clone.** `Constant`/`Independent` non-`Brane` nodes
    ///    return the SAME `FirPointer`, not a new slot. `FoolRef` and
    ///    `Creation` kinds ALWAYS share, unconditionally, regardless of NYES
    ///    state — this is what keeps the `FoolRefFir` two-child invariant's
    ///    original-statement reference genuinely shared, and a named
    ///    creation's identity intact.
    /// 2. **Marks** (FOOP-37 §6) — checked FIRST, before the share-not-clone check. A mark is
    ///    removed by the copy only once it has done its work; see [`MarkPlace`] and
    ///    [`Self::revive_as_written`]. In short: an `StayFoolish` that FOUND something is replaced by
    ///    what it found; an `StayFullyFoolish` written directly in the statement being used is replaced
    ///    by its content, copied as written. A mark that is a concatenation's constituent, an SFF
    ///    inside a nested brane, and an SF that has found nothing are all reproduced as written.
    /// 3. **Recursive per-node rebuild** for every other kind (this is where
    ///    the `Nyes`-regressing revival above actually happens, via
    ///    `Nyes::transform_for_clone`): children come from cloning each
    ///    `foolish_children`/`ubc_children` entry in turn, so the whole
    ///    subtree is rebuilt top-down, one recursive call per surviving node.
    ///
    /// `index` becomes a cloned `Statement`'s new `line_number` — used
    /// directly as the position, not carried over from the original.
    ///
    /// A pointer into the original subtree remains valid after a clone: this
    /// method only ADDS new slots for the freshly-rebuilt nodes; the
    /// original subtree's slots are untouched.
    pub fn revive_constanic(
        &mut self,
        root: FirPointer,
        new_parent: FirPointer,
        index: usize,
        sfm: bool,
        skip_foolish_children: bool,
    ) -> FirPointer {
        let outermost = !self.copy_in_progress;
        if outermost {
            self.copy_in_progress = true;
        }
        let copy = self.revive_at(
            root,
            new_parent,
            index,
            sfm,
            skip_foolish_children,
            MarkPlace::default(),
        );
        if outermost {
            self.copy_in_progress = false;
            self.copied_statements.clear();
        }
        copy
    }

    /// The copy a UFM `<<<…>>>` takes of what its content resolved to (FOOP-26 §3; FOOP-37 Part V):
    /// an ordinary state-resetting copy, except that EVERY SF, SFF and UFM mark met is removed, at every
    /// depth, nested branes included. One exception is kept from the ordinary copy: a mark standing as a
    /// concatenation's constituent is how that concatenation is written, and stays.
    ///
    /// The copy is a RESULT of `ufm`, so it is taken off `ufm`'s written children again; the caller puts
    /// it in `ubc_children`.
    pub(crate) fn revive_unstaying(&mut self, root: FirPointer, ufm: FirPointer) -> FirPointer {
        let written = self.foolish_children(ufm).len();
        let outermost = !self.copy_in_progress;
        if outermost {
            self.copy_in_progress = true;
        }
        let place = MarkPlace {
            unstaying: true,
            ..MarkPlace::default()
        };
        let copy = self.revive_at(root, ufm, 0, false, false, place);
        if outermost {
            self.copy_in_progress = false;
            self.copied_statements.clear();
        }
        let index = self.validate(ufm);
        self.touch();
        self.slots[index].foolish_children.truncate(written);
        copy
    }

    /// [`Self::revive_constanic`]'s recursion, carrying where `root` sits relative to the marks around
    /// it.
    fn revive_at(
        &mut self,
        root: FirPointer,
        new_parent: FirPointer,
        index: usize,
        sfm: bool,
        skip_foolish_children: bool,
        place: MarkPlace,
    ) -> FirPointer {
        stepper::bump(&stepper::HOT.copied_nodes, 1);
        let spec = self.get(root).clone();
        match spec {
            FirSpec::StayFoolish => {
                let found = self.sf_found(root);
                return match found {
                    Some(result) if !place.concat_constituent => {
                        self.revive_at(result, new_parent, index, sfm, skip_foolish_children, place)
                    }
                    // Beneath an SF the copy is verbatim — "shipped in suspension" — so a mark met there
                    // travels whole. Otherwise this SF has only what was written, and a state-resetting
                    // copy un-quotes what it carries on the way.
                    _ if sfm => self.revive_mark_verbatim(root, new_parent, place),
                    _ => self.revive_as_written(root, new_parent, index, true, place),
                };
            }
            // "A UFM does not survive its own copy" (FOOP-26 §3): once it has produced a result, a copy
            // carries the result. One that has not stepped has only what was written and is reproduced,
            // unless the copy is itself a UFM's, which removes it.
            FirSpec::UnstayFoolish => {
                if let Some(result) = FirCursor::new(root, self).ubc_children().first().copied() {
                    return self.revive_at(
                        result,
                        new_parent,
                        index,
                        sfm,
                        skip_foolish_children,
                        place.as_result(),
                    );
                }
                if !sfm {
                    return self.revive_as_written(root, new_parent, index, true, place);
                }
            }
            // Only a state-resetting copy can end an SFF's deferral.
            FirSpec::StayFullyFoolish => {
                return if sfm {
                    self.revive_mark_verbatim(root, new_parent, place)
                } else {
                    self.revive_as_written(root, new_parent, index, true, place)
                };
            }
            _ => {}
        }

        let nyes = self.get_nyes(root);

        // FOOP-37 §19 — a resetting copy of a search to VALUE whose carried result reaches a label by
        // reference that has no value yet. The carried result has left the brane that label lives in,
        // so stepping it again here could not find the label, or would find another statement of the
        // same name. The result is discarded and the search is copied as written: it scans again, and
        // takes its result from where the copy now stands.
        if !sfm
            && self.has_references
            && matches!(spec, FirSpec::Search { .. } | FirSpec::Index { .. })
            && self.reference_of(root).is_none()
            && !self.is_shared_by_a_copy(root)
            && self.carried_result_holds_a_valueless_reference(root)
            && (!self.carried_result_counts_by_position(root)
                || self.carried_result_mentions_an_enclosing_statement(root))
        {
            return self.revive_as_written(root, new_parent, index, true, place);
        }

        // FOOP-37 §19 — the copy of a search that read by reference and has not concluded.
        //
        // - Target INSIDE what is being copied: the search forgets it and looks its label up again when
        //   the copy is stepped. The copy has the shape of the original, so the label resolves to the
        //   corresponding statement of the copy; nothing is re-pointed.
        // - Target OUTSIDE and NK: carried by the ordinary path below, as a search to value carries
        //   what it found.
        // - Target OUTSIDE and without a value (ECONSTANIC or WOCONSTANIC): the copy keeps the pointer.
        //   The target is not in the copy, so there is nothing to find again; carrying a copy of it would
        //   run its waiting parts again in the new place — the relocation `@` exists to prevent — and
        //   looking the label up again would bind to whatever carries that name where the copy lands. The
        //   copy waits on the statement the original was bound to, whatever the copy is rooted at.
        //
        // A search that concluded is shared like any concluded node and never reaches here.
        if let Some((held, target)) = self.reference_of(root)
            && !self.is_shared_by_a_copy(root)
        {
            // "Inside" is exact: the statement has itself been copied by this copy. A reader follows what
            // it reads, so a target that is part of the copy is in the map by now. (The parent chain
            // would be wrong: a statement can hang beneath the copy's root in a carried result that this
            // copy never visits.)
            let inside = self.copied_statements.contains_key(&target);
            let held_nyes = self.get_nyes(held);
            if inside || held_nyes != Nyes::Nk {
                let child_place = place.beneath(&spec);
                let new_ptr = new_parent.create_child(self, spec);
                self.with_mut(new_ptr, |fir| fir.set_nyes(nyes.transform_for_clone(sfm)));
                let children: Vec<FirPointer> = self.foolish_children(root).to_vec();
                for (i, child) in children.into_iter().enumerate() {
                    self.revive_at(child, new_ptr, i, sfm, false, child_place);
                }
                // What the copy holds: the same statement when it lies outside; the COPY of that statement
                // when it lies inside and this copy keeps state, since a kept state is never stepped
                // again and so could not find its label anew. A resetting copy holds nothing and looks up.
                let kept = if !inside {
                    Some((held, target))
                } else if sfm {
                    self.copied_statements
                        .get(&target)
                        .copied()
                        .and_then(|new_target| {
                            let new_held = self.foolish_children(new_target).first().copied()?;
                            Some((new_held, new_target))
                        })
                } else {
                    None
                };
                if let Some((held, target)) = kept {
                    let mut cursor = FirCursorMut::new(new_ptr, self);
                    let fool_ref = cursor.create_child(FirSpec::FoolRef { referent: target });
                    self.with_mut(fool_ref, |fir| fir.set_nyes(Nyes::Constant));
                    let me = self.get_mut(new_ptr);
                    // Pushed as constanic so that the shared body is not queued as this node's task.
                    me.push_search_result(held, Nyes::Woconstanic);
                    me.push_ubc_child(fool_ref, Nyes::Constant);
                }
                return new_ptr;
            }
        }

        // Share-not-clone: Constant/Independent non-Brane always shares; FoolRef/Creation always share
        // regardless of NYES. The shared pointer is NOT reparented (its own `.parent` stays exactly as it
        // was) but IS appended to `new_parent`'s `foolish_children` list (`attach_shared_foolish_child`) —
        // without this append, a caller like `populate_concat_helpers` that walks `new_parent`'s
        // `foolish_children` afterward would silently see the shared child missing, even though
        // `revive_constanic` reported success.
        if self.is_shared_by_a_copy(root) {
            self.attach_shared_foolish_child(new_parent, root);
            return root;
        }

        // Recursive per-node rebuild. The new node's own spec is the source's spec, with a Statement's
        // line_number renumbered to `index`.
        let child_place = place.beneath(&spec);
        let new_spec = match spec {
            FirSpec::Statement { identifier, .. } => FirSpec::Statement {
                identifier,
                line_number: index,
            },
            other => other,
        };
        let clone_nyes = nyes.transform_for_clone(sfm);
        let new_ptr = new_parent.create_child(self, new_spec);
        self.with_mut(new_ptr, |fir| fir.set_nyes(clone_nyes));
        // FOOP-86 §6.4b: a clone of a HALTED brane is still a halted brane. Without carrying the
        // cause, an access whose anchor resolves through a clone (`A^`, `A#0`, a plain `r = A`) would
        // find an ordinary brane and read its contents, when §6.4b requires every access into an NK
        // brane to settle NK. The cause travels with the clone so it answers "I am unsteppable"
        // exactly as the original does.
        if let Some(cause) = self.unsteppable_cause(root) {
            self.set_unsteppable_cause(new_ptr, cause);
        }
        if self.has_references && matches!(self.get(new_ptr), FirSpec::Statement { .. }) {
            self.copied_statements.insert(root, new_ptr);
        }

        // What each written child became, so that a result which is ALSO a written child (a search keeps
        // the copy it took in both lists) is copied once and stays one node in the copy, as it is in the
        // original. Copied twice, each copy of a waiting search doubled what it held, and a call nested
        // in a call over a name not yet defined cost twice as much with every level.
        let mut copied_children: Vec<(FirPointer, FirPointer)> = Vec::new();
        if !skip_foolish_children {
            let children: Vec<FirPointer> = self.foolish_children(root).to_vec();
            for (i, child) in children.into_iter().enumerate() {
                let copy = self.revive_at(child, new_ptr, i, sfm, false, child_place);
                copied_children.push((child, copy));
            }
        }
        // A concatenation that a copy has RESET joins again when it is stepped, from its copied
        // constituents (FOOP-37 §7). The join it made where it stood before is not carried: a carried
        // joined brane beside the fresh one doubles every statement, and the node — its "joined already"
        // gate reset with it — never settles. A copy that keeps state keeps the join and the gate.
        let rejoins =
            matches!(self.get(new_ptr), FirSpec::Concatenation { .. }) && clone_nyes.is_preconstanic();
        if matches!(self.get(new_ptr), FirSpec::Concatenation { .. })
            && !rejoins
            && self.get_mut(root).helpers_populated()
        {
            self.get_mut(new_ptr).set_helpers_populated();
        }
        // An ANCHORED search or index that a copy has reset scans again once its anchor — copied and
        // reset with it — has settled. What it found before is a function of the anchor as it stood
        // there; carried along, it would run again at the reader, out of reach of the labels of the
        // brane it was taken from (`r = ({q} inc)$` read `p + 1` out of a join that the copy makes anew).
        // An unanchored search still rests at its result: what it found lies outside the copy.
        let rescans = clone_nyes.is_preconstanic()
            && matches!(
                self.get(new_ptr),
                FirSpec::Search { anchored: true, .. } | FirSpec::Index { anchored: true, .. }
            );
        let ubc_children: Vec<FirPointer> = if rejoins || rescans {
            Vec::new()
        } else {
            let index_in_slots = self.validate(root);
            self.slots[index_in_slots].payload.ubc_children().to_vec()
        };
        for ubc in ubc_children {
            if let Some(&(_, copy)) = copied_children.iter().find(|(written, _)| *written == ubc) {
                let copy_nyes = self.get_nyes(copy);
                self.with_mut(new_ptr, |fir| fir.push_ubc_child(copy, copy_nyes));
                continue;
            }
            // `create_child`'s parent construction path always appends the new pointer to `new_parent`'s
            // `foolish_children` — correct for rebuilding parse-time topology, but a UBC-CHILD clone
            // belongs ONLY in `ubc_children`, never `foolish_children`. Pop the wrongly-appended entry back
            // off before recording it correctly below.
            let cloned = self.revive_at(ubc, new_ptr, 0, sfm, false, child_place.as_result());
            let index_in_slots = self.validate(new_ptr);
            self.touch();
            let fc = &mut self.slots[index_in_slots].foolish_children;
            if fc.last() == Some(&cloned) {
                fc.pop();
            }
            let cloned_nyes = self.get_nyes(cloned);
            self.with_mut(new_ptr, |fir| fir.push_ubc_child(cloned, cloned_nyes));
        }

        new_ptr
    }

    /// FOOP-37 §18: what `node` holds by reference and the statement it belongs to, if `node` is a
    /// search that found a statement and took no copy of it. Such a search is recognised by what it
    /// holds — the found statement's OWN body — which covers a search written beneath `@` and one that
    /// found a statement written `@name = e`.
    pub(crate) fn reference_of(&self, node: FirPointer) -> Option<(FirPointer, FirPointer)> {
        if !matches!(self.get(node), FirSpec::Search { .. } | FirSpec::Index { .. }) {
            return None;
        }
        let cursor = FirCursor::new(node, self);
        let held = cursor.ubc_children().first().copied()?;
        let fool_ref = cursor.ubc_children().get(1).copied()?;
        let target = FirCursor::new(fool_ref, self).as_fool_ref_referent()?;
        (self.foolish_children(target).first() == Some(&held)).then_some((held, target))
    }

    /// The body a search to reference holds; see [`Self::reference_of`]. Used by the unit tests.
    #[cfg(test)]
    pub(crate) fn held_by_reference(&self, node: FirPointer) -> Option<FirPointer> {
        self.reference_of(node).map(|(held, _)| held)
    }

    /// FOOP-37 §19 (c), the exception: whether `search` is an unanchored search whose carried result
    /// reads its operands BY POSITION — the written structure of what it found holds an unanchored `#-N`.
    /// That is what a system comparison or operator is (`'gt` finds `#-2 > #-1`), and `{i, n, 'gt}$`
    /// extracts its tail.
    ///
    /// The `#-N` counts from the statement the search was written in, and the carried result holds the
    /// operands as they were found THERE. Scanning again from where a copy of the tail now stands (the
    /// `$` that extracted it, in the statement that holds that `$`) counts that statement's neighbours
    /// instead, and compares the wrong things. Such a result is carried, as the one that holds no
    /// reference is; the operands it carries that wait are copied, and scan again, one by one.
    fn carried_result_counts_by_position(&self, search: FirPointer) -> bool {
        match self.get(search) {
            FirSpec::Search { anchored: false, .. } => {}
            // An unanchored `#-N` itself: its position is where it was written.
            FirSpec::Index { anchored: false, .. } => return true,
            _ => return false,
        }
        let Some(result) = FirCursor::new(search, self).ubc_children().first().copied() else {
            return false;
        };
        let mut stack = vec![result];
        while let Some(node) = stack.pop() {
            match self.get(node) {
                FirSpec::Index { anchored: false, .. } => return true,
                // A nested brane counts its own lines; a concatenation is a brane in the making.
                FirSpec::Brane { .. } | FirSpec::Concatenation { .. } => {}
                _ => stack.extend(self.foolish_children(node).iter().copied()),
            }
        }
        false
    }

    /// The nodes of the result `search` carries that are its own operands: every node reached without
    /// entering a nested brane or concatenation, through written children and carried results alike.
    /// The region [`Self::carried_result_mentions_an_enclosing_statement`] reads. A nested brane (or a
    /// concatenation) is not entered: a name inside a brane an operand brought along belongs to the
    /// statement it is written in, and that statement scans again when it is copied and stepped (the pin
    /// `docs/todo/nested-call/top_statement_with_nested_call_in_loop.foo`).
    fn carried_result_own_operands(&self, search: FirPointer) -> Vec<FirPointer> {
        let Some(result) = FirCursor::new(search, self).ubc_children().first().copied() else {
            return Vec::new();
        };
        let mut stack = vec![result];
        let mut seen = std::collections::HashSet::new();
        let mut operands = Vec::new();
        while let Some(node) = stack.pop() {
            if !seen.insert(node) {
                continue;
            }
            if matches!(
                self.get(node),
                FirSpec::Brane { .. } | FirSpec::Concatenation { .. }
            ) {
                continue;
            }
            operands.push(node);
            stack.extend(self.foolish_children(node).iter().copied());
            stack.extend(FirCursor::new(node, self).ubc_children().first().copied());
        }
        operands
    }

    /// FOOP-37 §19b / FOOP-37 (key-nk): whether an operand of the result `search` carries, written as a
    /// plain name search (quoted or not), the name of a statement that ENCLOSES `search`: the carried
    /// result mentions the statement it lives in (`f = {@c, <f>, 'eq}$`). Carrying such a result takes
    /// another copy of that statement each time round, which a rescan stops. A result that mentions no
    /// enclosing statement has no such regress (`docs/todo/key-nk/README.md`).
    fn carried_result_mentions_an_enclosing_statement(&self, search: FirPointer) -> bool {
        let mut enclosing = Vec::new();
        let mut at = search;
        while !at.is_root(self) {
            if let Some(identifier) = FirCursor::new(at, self).as_stmt_identifier() {
                enclosing.push(identifier.searchable_name());
            }
            at = self.parent(at);
        }
        self.carried_result_own_operands(search).into_iter().any(|node| {
            let FirSpec::Search {
                pattern,
                anchored: false,
                ..
            } = self.get(node)
            else {
                return false;
            };
            let name = pattern.strip_prefix('^').unwrap_or(pattern);
            let name = name.strip_suffix('$').unwrap_or(name);
            enclosing.contains(&name)
        })
    }

    /// FOOP-37 §19: whether the result a search to value carries reaches, by reference, a label that
    /// has no value — a by-reference search that holds an unconcluded statement, or one that missed.
    fn carried_result_holds_a_valueless_reference(&self, search: FirPointer) -> bool {
        let Some(result) = FirCursor::new(search, self).ubc_children().first().copied() else {
            return false;
        };
        let mut stack = vec![result];
        let mut seen = std::collections::HashSet::new();
        while let Some(node) = stack.pop() {
            if !seen.insert(node) {
                continue;
            }
            if let Some((held, _)) = self.reference_of(node) {
                if !self.get_nyes(held).is_conclusive() {
                    return true;
                }
                continue;
            }
            let missed_reference = matches!(
                self.get(node),
                FirSpec::Search { by_ref: true, .. } | FirSpec::Index { by_ref: true, .. }
            ) && self.get_nyes(node) == Nyes::Econstanic;
            if missed_reference {
                return true;
            }
            stack.extend(self.foolish_children(node).iter().copied());
            stack.extend(FirCursor::new(node, self).ubc_children().first().copied());
        }
        false
    }

    /// Whether `node` is `ancestor` or lies beneath it by the parent chain.
    ///
    /// The parent of a slot never changes, so the ancestor of `node` at the depth of `ancestor` is a fixed
    /// node and the answer is whether that node is `ancestor`. Each slot's jump pointer reaches it in
    /// O(log depth) hops instead of one hop per level: take the jump while it does not overshoot that
    /// depth, the parent link when it would.
    pub(crate) fn is_at_or_beneath(&self, node: FirPointer, ancestor: FirPointer) -> bool {
        let target_depth = self.slots[self.validate(ancestor)].depth;
        let mut at = node;
        loop {
            let slot = &self.slots[self.validate(at)];
            if slot.depth <= target_depth {
                return slot.depth == target_depth && at == ancestor;
            }
            at = if self.slots[slot.jump.index as usize].depth >= target_depth {
                slot.jump
            } else {
                slot.parent
            };
        }
    }

    /// Copies the mark `mark` (a `StayFoolish` or `StayFullyFoolish`) whole, for a verbatim copy: the
    /// wrapper in the state it has, its content with state kept, and its result pointing at the SAME
    /// place in the copy that it pointed at in the original. A mark's result is not a separate tree — it
    /// is the mark's own content, or what that content resolved to — and a later copy tells "has found
    /// something" from "holds only what was written" by exactly that identity ([`Self::sf_found`]).
    fn revive_mark_verbatim(
        &mut self,
        mark: FirPointer,
        new_parent: FirPointer,
        place: MarkPlace,
    ) -> FirPointer {
        let spec = self.get(mark).clone();
        let nyes = self.get_nyes(mark);
        let child_place = place.beneath(&spec);
        let new_mark = new_parent.create_child(self, spec);
        self.with_mut(new_mark, |fir| fir.set_nyes(nyes));
        let Some(content) = self.foolish_children(mark).first().copied() else {
            return new_mark;
        };
        let new_content = self.revive_at(content, new_mark, 0, true, false, child_place);
        let Some(result) = FirCursor::new(mark, self).ubc_children().first().copied() else {
            return new_mark;
        };
        let new_result = if result == content {
            Some(new_content)
        } else if FirCursor::new(content, self).ubc_children().first() == Some(&result) {
            FirCursor::new(new_content, self).ubc_children().first().copied()
        } else {
            None
        };
        if let Some(new_result) = new_result {
            let result_nyes = self.get_nyes(new_result);
            self.with_mut(new_mark, |fir| fir.push_ubc_child(new_result, result_nyes));
        }
        new_mark
    }

    /// Copies a statement out from beneath the quote around a concatenation's constituent, at the join:
    /// as written, with quotes written directly in it removed. The join is where that constituent's
    /// deferral ends, and what was computed beneath the quote meanwhile — an unanchored search
    /// intercepted, an operator left waiting on it — belongs to the place it was written, not to the
    /// joined brane.
    pub(crate) fn revive_unquoted(
        &mut self,
        root: FirPointer,
        new_parent: FirPointer,
        index: usize,
    ) -> FirPointer {
        self.revive_as_written(root, new_parent, index, true, MarkPlace::default())
    }

    /// Copies `root` **as written**: the written (`foolish_children`) structure only, every rebuilt node
    /// in the state it is born in, and nothing computed carried over. This is how the content of a mark
    /// travels (FOOP-37 §6) — an SFF is a literal quote, so what it holds is the text, not a partly
    /// evaluated tree; an SF that has found nothing has, likewise, only what was written.
    ///
    /// `unquote` says whether an SFF met on the way is being removed. An SFF is removed only when the
    /// copy is un-quoting AND the SFF is written directly in the statement being used: not around a
    /// brane that is a concatenation's constituent (the join is where that quote does its work) and not
    /// inside a nested brane (it waits for THAT brane to be used — the row of a table nobody has
    /// selected stays quoted). An SF is always reproduced; it has not stepped.
    fn revive_as_written(
        &mut self,
        root: FirPointer,
        new_parent: FirPointer,
        index: usize,
        unquote: bool,
        place: MarkPlace,
    ) -> FirPointer {
        stepper::bump(&stepper::HOT.copied_nodes, 1);
        let spec = self.get(root).clone();
        let content = self.foolish_children(root).first().copied();
        // A BRANE standing as a concatenation's constituent always waits for the join, so the quote
        // around it is part of how the concatenation is written. A quoted SEARCH there (`<<f3>>`) is an
        // ordinary quote and is removed like any other.
        let brane_constituent = place.concat_constituent
            && content.is_some_and(|c| matches!(self.get(c), FirSpec::Brane { .. }));
        // A UFM's copy removes an SFF inside a nested brane too, and removes an SF and a UFM that hold
        // only what was written; the ordinary copy removes none of those three.
        let removed = match spec {
            FirSpec::StayFullyFoolish => {
                unquote && !brane_constituent && (place.unstaying || !place.in_nested_brane)
            }
            FirSpec::StayFoolish => unquote && place.unstaying && !place.concat_constituent,
            FirSpec::UnstayFoolish => unquote && place.unstaying,
            _ => false,
        };
        if removed && let Some(content) = content {
            return self.revive_as_written(content, new_parent, index, true, place);
        }
        if self.is_shared_by_a_copy(root) {
            self.attach_shared_foolish_child(new_parent, root);
            return root;
        }
        // A mark that stays keeps everything beneath it quoted as well.
        let unquote_beneath = unquote && !matches!(spec, FirSpec::StayFullyFoolish);
        let child_place = place.beneath(&spec);
        let new_spec = match spec {
            FirSpec::Statement { identifier, .. } => FirSpec::Statement {
                identifier,
                line_number: index,
            },
            other => other,
        };
        let new_ptr = new_parent.create_child(self, new_spec);
        if self.has_references && matches!(self.get(new_ptr), FirSpec::Statement { .. }) {
            self.copied_statements.insert(root, new_ptr);
        }
        let children: Vec<FirPointer> = self.foolish_children(root).to_vec();
        for (i, child) in children.into_iter().enumerate() {
            self.revive_as_written(child, new_ptr, i, unquote_beneath, child_place);
        }
        new_ptr
    }

    /// What `sf` (a `StayFoolish`) FOUND, if it has found anything: the result it adopted, when that is
    /// something other than its own written content. An SF whose search was never run, missed, or is
    /// still waiting on its anchor holds only what was written and has found nothing.
    fn sf_found(&self, sf: FirPointer) -> Option<FirPointer> {
        let result = FirCursor::new(sf, self).ubc_children().first().copied()?;
        let written = self.foolish_children(sf).first().copied();
        (written != Some(result) || self.get_nyes(sf).is_conclusive()).then_some(result)
    }

    /// Whether a copy hands back `node` itself rather than rebuilding it: `FoolRef` and `Creation`
    /// always, and any node that will not change wherever it stands (conclusive, or NK) that is not a
    /// brane. An NK is terminal, so a copy of it is NK and nothing more: rebuilding it would carry the
    /// pending parts of what it was found through, and re-run them (`docs/todo/nk-loop`).
    fn is_shared_by_a_copy(&self, node: FirPointer) -> bool {
        let spec = self.get(node);
        matches!(spec, FirSpec::FoolRef { .. } | FirSpec::Creation)
            || (self.get_nyes(node).is_constantew() && !matches!(spec, FirSpec::Brane { .. }))
    }
}

/// Where a node sits, within one constanic copy, relative to the two things that decide whether a mark
/// met there is removed (FOOP-37 §6).
#[derive(Debug, Clone, Copy, Default)]
struct MarkPlace {
    /// The node is a constituent of a concatenation. An SF there is reproduced as written, and so is an
    /// SFF around a brane: both do their work at the join.
    concat_constituent: bool,
    /// The node lies inside a brane nested in what is being copied. An SFF written there waits for that
    /// brane to be used, so this copy reproduces it.
    in_nested_brane: bool,
    /// The copy is a UFM's (`<<<…>>>`): marks are removed at every depth, nested branes included.
    unstaying: bool,
}

impl MarkPlace {
    /// The place of a WRITTEN child of a node of kind `parent`.
    fn beneath(self, parent: &FirSpec) -> Self {
        Self {
            concat_constituent: matches!(parent, FirSpec::Concatenation { .. }),
            in_nested_brane: self.in_nested_brane
                || matches!(parent, FirSpec::Brane { .. } | FirSpec::ConcatHelper),
            unstaying: self.unstaying,
        }
    }

    /// The place of a computed result (`ubc_children`) rather than a written child: never a
    /// concatenation's constituent.
    fn as_result(self) -> Self {
        Self {
            concat_constituent: false,
            ..self
        }
    }
}

/// Branch order: NK-on-either-side → Unknowable; both-integers → compare;
/// else resolve `.value()` and compare kind (`Creation`-vs-`Creation` →
/// pointer identity; `Brane`-vs-`Brane` → Unknowable; anything else →
/// NotEqual).
///
/// Kind discrimination is done directly on [`FirSpec`], which already
/// carries the same information a separate `kind()`-style accessor would.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Equality {
    Equal,
    NotEqual,
    Unknowable,
}

pub(crate) fn default_equal(storage: &FVMStorage, a: FirPointer, b: FirPointer) -> Equality {
    if storage.get_nyes(a) == Nyes::Nk || storage.get_nyes(b) == Nyes::Nk {
        return Equality::Unknowable;
    }
    if let (Some(av), Some(bv)) = (
        FirCursor::new(a, storage).as_i64(),
        FirCursor::new(b, storage).as_i64(),
    ) {
        return if av == bv {
            Equality::Equal
        } else {
            Equality::NotEqual
        };
    }
    // Resolve through to the constanic value (e.g. a search reference to a
    // creation resolves to the CreationFir it found) before comparing kinds.
    // `.value()` is a no-op for FIRs that are already their own value.
    let a_resolved = a.value(storage);
    let b_resolved = b.value(storage);
    let a_spec = storage.get(a_resolved);
    let b_spec = storage.get(b_resolved);
    if matches!(a_spec, FirSpec::Creation) && matches!(b_spec, FirSpec::Creation) {
        return if a_resolved == b_resolved {
            Equality::Equal
        } else {
            Equality::NotEqual
        };
    }
    // Two branes: brane-vs-brane equivalence is unspecified (FOOP-23) → genuinely unknowable.
    if matches!(a_spec, FirSpec::Brane { .. }) && matches!(b_spec, FirSpec::Brane { .. }) {
        return Equality::Unknowable;
    }
    // Different non-NK constanic kinds (brane-vs-integer, integer-vs-creation, etc.)
    // are provably not equal — a brane is never an integer (different FIR kinds, decidable).
    // The matcher should Reject (skip) and continue scanning, not NkStop (abort).
    Equality::NotEqual
}

pub(crate) mod search_engine;

mod climb;

mod search_dispatch;

pub mod stepping;

pub mod stepper;

mod compiler;

/// Minimal re-export surface for `UbcaEvaluator::evaluate` — `compiler` stays a private
/// module, while `stepping` is `pub` as the project's debugging API; only the exact functions
/// `evaluate`'s body needs are re-exported here, not the modules' full surface.
pub(crate) use compiler::{compose_program_with_system, program_result};
#[cfg(test)]
pub(crate) use stepping::step_to_constanic;
pub(crate) use stepping::{NESTING_ALARM, STEP_BUDGET_ALARM};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod stepper_tests;

#[cfg(test)]
mod chain_tests;

#[cfg(test)]
mod climb_tests;

#[cfg(test)]
mod memo_tests;
