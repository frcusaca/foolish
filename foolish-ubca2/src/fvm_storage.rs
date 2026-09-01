//! FVMStorage — the arena-backed FIR storage (FOOP-16, Phase 1 foundational task).
//!
//! This module introduces the foundational arena types that will replace the
//! `Rc<RefCell<dyn Fir>>`/`Weak` topology with index-based handles:
//!
//! - [`FirPointer`] — a validated, `Copy` handle into one [`FVMStorage`] arena
//!   (three private fields; no public constructor, no arithmetic).
//! - [`FVMStorage`] — the arena: a dense `Vec<Slot>` that owns every node's
//!   payload AND its topology (`parent` / `foolish_children` / `ubc_children`).
//! - [`Slot`] — one slot: the `Box<dyn Fir>` payload plus its generation
//!   counter and topology.
//! - [`ArenaId`] — a randomized stamp minted once per [`FVMStorage`], so a
//!   pointer from one arena can never validate against a different one.
//! - [`FirSpec`] — one variant per FIR kind, carrying that kind's
//!   non-tree-structural fields; [`FVMStorage::make_my_child`] dispatches on it.
//!
//! This is the *foundational* task of Phase 1: it adds these types alongside
//! the existing `Rc`/`Weak`/`RefCell` code and does **not** yet change any
//! existing FIR kind's fields or call site. The `Fir` payload is stored as
//! `Box<dyn Fir>` (preserving today's dynamic-dispatch shape). Each node's
//! `ProtoBrane` carries a DORMANT (dangling) parent and empty child stores —
//! the real topology lives here in the `Slot`; the `ProtoBrane`'s own
//! parent/child fields are dormant until the per-kind migration (Phases 1–4)
//! rewires them.
//!
//! `clone_subtree` and `get_mut` are deliberately NOT part of this task — they
//! are the dedicated follow-up task (Phase 1, the `FirCursor`/`FirCursorMut`
//! checkbox), where `clone_subtree`'s full grounded spec (mirroring
//! `constanic_clone_at`) lives.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use foolish_core::fir::Nyes;

use crate::fir_kinds::{
    BraneFir, ConcatHelper, ConcatProvenance, ConcatenationFir, CreationFir, FoolRefFir,
    IndepIntFir, IndexFir, NkFir, OperatorFir, SearchFir, StatementFir, StayFoolishFir,
    StayFullyFoolishFir,
};
use crate::fir_trait::{Fir, FirRef};
use crate::identifier::{Characterizations, Identifier};
use crate::proto_brane::ProtoBrane;

// ── FirPointer ───────────────────────────────────────────────────────────────

/// A validated handle into one specific [`FVMStorage`] arena.
///
/// Cannot be constructed, incremented, or otherwise fabricated outside this
/// module — only ever handed out by an [`FVMStorage`] method that just
/// finished allocating or validating it. Bounds- and validity-checking happen
/// once, centrally, inside [`FVMStorage::slot_index`]; callers never re-derive
/// or assume validity.
///
/// All three fields are private. There is no public constructor and no
/// arithmetic `impl` on `FirPointer` — the only way to obtain one is as the
/// return value of an [`FVMStorage`] method. `index` and `generation` are
/// sequential (dense slots, cheap indexing, cache-friendly node placement);
/// `arena` is a randomized stamp minted once per [`FVMStorage`] instance, so a
/// pointer minted from one arena can never silently validate against a
/// different arena instance.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FirPointer {
    /// Randomized stamp identifying which [`FVMStorage`] minted this pointer —
    /// NOT a live `&FVMStorage` borrow, so `FirPointer` stays `Copy`/storable
    /// and does not tie up the arena's mutable access.
    arena: ArenaId,
    /// Dense arena slot — sequential, O(1) indexing.
    index: u32,
    /// Per-slot reuse counter — sequential per slot. In FOOP-16's scope (no
    /// free-list reuse) every live generation is `0`; it becomes meaningful
    /// only once a future FOOP introduces slot reuse.
    generation: u32,
}

impl FirPointer {
    /// Primary construction call site: create a new child of `self` in
    /// `storage` and return its pointer. Delegates to
    /// [`FVMStorage::make_my_child`].
    pub fn create_child(self, storage: &mut FVMStorage, spec: FirSpec) -> FirPointer {
        storage.make_my_child(Some(self), spec)
    }

    /// The parent of this node. For a structural root this is the root itself
    /// (self-parenting, mirroring today's self-referential root `Weak`); see
    /// [`FVMStorage::make_my_child`].
    pub fn get_parent(self, storage: &FVMStorage) -> Option<FirPointer> {
        storage.parent_of(self)
    }

    /// The "home brane" of this node: the first **brane-like** proper ancestor
    /// up the parent chain, or `self` when there is none (the node is the
    /// structural root, or no brane-like ancestor exists). This is the
    /// arena-threaded translation of [`Fir::_get_my_brane`], which returns
    /// `None` in exactly those no-ancestor cases; the non-`Option` return
    /// collapses that `None` to `self`.
    pub fn home_brane(self, storage: &FVMStorage) -> FirPointer {
        let mut cur = self;
        loop {
            match storage.parent_of(cur) {
                None => return cur,
                Some(p) if p == cur => return cur,
                Some(p) if storage.get(p).is_brane_like() => return p,
                Some(p) => cur = p,
            }
        }
    }
}

// ── ArenaId ──────────────────────────────────────────────────────────────────

/// A randomized stamp identifying one [`FVMStorage`] arena.
///
/// Minted once per [`FVMStorage::new`]. It is deliberately NOT a plain
/// sequential counter: a per-process base (the ASLR address of the mint
/// counter, mixed with the wall clock) combined with the per-instance counter
/// means two arenas in the same process never collide, and arenas across
/// processes/runs are very unlikely to collide — so a [`FirPointer`] minted
/// from one arena can never silently validate against a different arena
/// instance.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct ArenaId(u64);

impl ArenaId {
    /// Mint a fresh arena stamp. See the type docs for the construction.
    fn mint() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        // Per-process base: the ASLR address of the counter (differs per
        // process and run) XOR the wall clock at mint time (differs per call).
        let base = (&COUNTER as *const AtomicU64 as u64)
            ^ SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0);
        // Fold in the per-instance counter, spread into the upper bits, so two
        // mints in the same process never share a stamp.
        ArenaId(base ^ (n << 32))
    }
}

// ── FVMStorage + Slot ────────────────────────────────────────────────────────

/// One arena slot: the `Box<dyn Fir>` payload plus its generation counter and
/// the topology the arena owns for it.
struct Slot {
    fir: Box<dyn Fir>,
    generation: u32,
    parent: Option<FirPointer>,
    foolish_children: Vec<FirPointer>,
    /// Compute-derived (search-result) child store. The search engine reads it
    /// in the per-kind migration (Phases 1–4); declared now so the `Slot` owns
    /// the full topology, but unread in this foundational task.
    #[allow(dead_code)]
    ubc_children: Vec<FirPointer>,
}

/// The arena: a dense, bump-allocated store of FIR nodes plus their topology.
///
/// Every node lives in a [`Slot`] in `slots`; the `Slot` owns the node's
/// `parent` / `foolish_children` / `ubc_children` so that [`FirPointer`]s can
/// be validated and followed without touching a `RefCell`. The node's own
/// `ProtoBrane` parent/child fields are DORMANT here (a dangling parent and
/// empty stores) until the per-kind migration rewires them — see the module
/// docs.
pub struct FVMStorage {
    arena_id: ArenaId,
    slots: Vec<Slot>,
}

impl Default for FVMStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl FVMStorage {
    /// Create an empty arena, minting a fresh [`ArenaId`].
    pub fn new() -> Self {
        Self {
            arena_id: ArenaId::mint(),
            slots: Vec::new(),
        }
    }

    /// Retrieve for reading. Validates `ptr` (same arena, live slot, matching
    /// generation) before indexing.
    pub fn get(&self, ptr: FirPointer) -> &dyn Fir {
        &*self.slots[self.slot_index(ptr)].fir
    }

    /// Retrieve, modify, and return in one call — the "retrieve a Fir, be able
    /// to modify it before returning" primitive. Closure-scoped so there is no
    /// separate get/set pair to keep in sync, and no `RefCell`-style runtime
    /// borrow tracking: the `&mut self` borrow on `FVMStorage` is the only
    /// exclusivity check required.
    pub fn with_mut<R>(&mut self, ptr: FirPointer, f: impl FnOnce(&mut dyn Fir) -> R) -> R {
        let idx = self.slot_index(ptr);
        f(&mut *self.slots[idx].fir)
    }

    /// The parent of `ptr` (validated). For a structural root this is `ptr`
    /// itself (self-parenting, mirroring today's self-referential root `Weak`).
    fn parent_of(&self, ptr: FirPointer) -> Option<FirPointer> {
        self.slots[self.slot_index(ptr)].parent
    }

    /// Arena-owning allocation: allocate a slot for `spec`, set its parent to
    /// `parent` (self-parenting when `parent` is `None`, i.e. the root), append
    /// the new pointer to the parent's `foolish_children`, and return the new
    /// [`FirPointer`]. This is the one place a `FirPointer` is ever constructed
    /// from raw parts.
    ///
    /// **Deviation from the spec sketch:** the spec writes
    /// `make_my_child(parent: FirPointer, …)` but also says it is "called
    /// directly … (the very first/root node of a tree)" — a non-`Option`
    /// `parent` cannot represent "no parent." We take `Option<FirPointer>`
    /// (`None` = root) so one method covers both; [`FirPointer::create_child`]
    /// passes `Some(self)`.
    pub fn make_my_child(&mut self, parent: Option<FirPointer>, spec: FirSpec) -> FirPointer {
        let arena = self.arena_id;
        let index = self.slots.len() as u32;
        let generation = 0;
        let ptr = FirPointer {
            arena,
            index,
            generation,
        };
        let fir = build_fir_from_spec(spec);

        // Validate the parent (if any) and keep its index so we can append the
        // new child without re-validating. A root (parent None) is
        // self-parenting.
        let p_idx = parent.map(|p| self.slot_index(p));
        let slot_parent = parent.or(Some(ptr));

        self.slots.push(Slot {
            fir,
            generation,
            parent: slot_parent,
            foolish_children: Vec::new(),
            ubc_children: Vec::new(),
        });
        if let Some(p_idx) = p_idx {
            self.slots[p_idx].foolish_children.push(ptr);
        }
        ptr
    }

    /// Validate `ptr` belongs to this arena and to a live slot with a matching
    /// generation, and return the slot index. **Panics** on cross-arena or
    /// stale-pointer use — a true invariant violation (the caller held a
    /// `FirPointer` that never pointed here, or into a slot that no longer
    /// exists). FOOP-16 has no free-list reuse, so a stale index is the only
    /// stale case.
    fn slot_index(&self, ptr: FirPointer) -> usize {
        assert_eq!(
            ptr.arena, self.arena_id,
            "FirPointer from a different arena"
        );
        let idx = ptr.index as usize;
        assert!(
            idx < self.slots.len(),
            "stale FirPointer: index {idx} is out of range for this arena"
        );
        assert_eq!(
            self.slots[idx].generation, ptr.generation,
            "stale FirPointer: generation mismatch at slot {idx}"
        );
        idx
    }
}

// ── FirSpec + build ──────────────────────────────────────────────────────────

/// One variant per FIR kind, carrying that kind's **non-tree-structural**
/// fields. Tree-structural fields (parent / children) live in the [`Slot`], not
/// here. [`FVMStorage::make_my_child`] dispatches on this to build the concrete
/// `Box<dyn Fir>`; scaffolding fields the arena does not populate at build time
/// (`StatementFir::self_weak`, `SearchFir::sf_inner_pattern`,
/// `ConcatenationFir::_helpers_populated`) are filled with their
/// construction-time defaults in [`build_fir_from_spec`].
#[derive(Debug)]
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
    Statement {
        identifier: Identifier,
        line_number: usize,
    },
    Brane {
        characterizations: Characterizations,
    },
    Search {
        pattern: String,
        anchored: bool,
        forward: bool,
        is_value_search: bool,
        contexted: bool,
    },
    Index {
        offset: i32,
        anchored: bool,
        contexted: bool,
    },
    /// A `FoolRefFir` strong-reference bookkeeping node. In this foundational
    /// task the referent is still a `FirRef` (Rc) — migrating it to a
    /// `FirPointer` (a slot in this arena) is deferred with the search-engine
    /// migration, since `FoolRefFir::referent` is a `FirRef` field this task
    /// does not change.
    FoolRef {
        referent: FirRef,
    },
    StayFoolish,
    StayFullyFoolish,
    ConcatHelper,
    Concatenation {
        provenance: ConcatProvenance,
    },
    Creation,
}

/// A dormant `Weak<RefCell<dyn Fir>>` parent. `Weak::new()` cannot target the
/// unsized `dyn Fir` (it requires `T: Sized`), so downgrade a throwaway
/// self-cyclic node and let it drop — the returned `Weak` then upgrades to
/// `None`. Idiom mirrors `root_parent` (compiler.rs) and the `dummy` test
/// helpers in `fir_kinds`.
fn dummy_parent() -> Weak<RefCell<dyn Fir>> {
    let throwaway: Rc<RefCell<dyn Fir>> = Rc::new_cyclic(|me: &Weak<RefCell<IndepIntFir>>| {
        let me_dyn: Weak<RefCell<dyn Fir>> = me.clone();
        RefCell::new(IndepIntFir {
            core: ProtoBrane::new(vec![], me_dyn, Nyes::Prembrionic),
            value: 0,
        })
    });
    Rc::downgrade(&throwaway)
}

/// A dormant `ProtoBrane` for an arena-built node: empty child stores and a
/// [`dummy_parent`] (a dangling parent), since the arena — not the `ProtoBrane`
/// — owns the real topology.
fn dummy_core(nyes: Nyes) -> ProtoBrane {
    ProtoBrane::new(vec![], dummy_parent(), nyes)
}

/// Build a `Box<dyn Fir>` from a [`FirSpec`]. Each arm constructs the concrete
/// kind with a [`dummy_core`] plus the kind's non-structural fields from the
/// spec, and fills scaffolding fields with their construction-time defaults.
/// The initial NYES matches each kind's existing constructor: `Prembrionic`
/// for most, `Independent` for `CreationFir`, `Constant` for `FoolRefFir`
/// (born constanic).
fn build_fir_from_spec(spec: FirSpec) -> Box<dyn Fir> {
    match spec {
        FirSpec::IndepInt { value } => Box::new(IndepIntFir {
            core: dummy_core(Nyes::Prembrionic),
            value,
        }),
        FirSpec::Nk { reason } => Box::new(NkFir {
            core: dummy_core(Nyes::Prembrionic),
            reason,
        }),
        FirSpec::Operator { op } => Box::new(OperatorFir {
            core: dummy_core(Nyes::Prembrionic),
            op,
        }),
        FirSpec::Statement {
            identifier,
            line_number,
        } => Box::new(StatementFir {
            core: dummy_core(Nyes::Prembrionic),
            identifier,
            line_number,
            // Scaffolding: the pre-arena `Rc::new_cyclic` self-reference is
            // gone; a dangling (dormant) parent weak stands in until the
            // per-kind migration rewires it.
            self_weak: dummy_parent(),
            nf_reason: RefCell::new(None),
        }),
        FirSpec::Brane { characterizations } => Box::new(BraneFir {
            core: dummy_core(Nyes::Prembrionic),
            characterizations,
        }),
        FirSpec::Search {
            pattern,
            anchored,
            forward,
            is_value_search,
            contexted,
        } => Box::new(SearchFir {
            core: dummy_core(Nyes::Prembrionic),
            pattern,
            anchored,
            forward,
            // Scaffolding: set later by SF re-evaluation; `None` at build time.
            sf_inner_pattern: RefCell::new(None),
            is_value_search,
            contexted,
        }),
        FirSpec::Index {
            offset,
            anchored,
            contexted,
        } => Box::new(IndexFir {
            core: dummy_core(Nyes::Prembrionic),
            offset,
            anchored,
            contexted,
        }),
        FirSpec::FoolRef { referent } => Box::new(FoolRefFir::arena_new(referent)),
        FirSpec::StayFoolish => Box::new(StayFoolishFir {
            core: dummy_core(Nyes::Prembrionic),
        }),
        FirSpec::StayFullyFoolish => Box::new(StayFullyFoolishFir {
            core: dummy_core(Nyes::Prembrionic),
        }),
        FirSpec::ConcatHelper => Box::new(ConcatHelper {
            core: dummy_core(Nyes::Prembrionic),
        }),
        FirSpec::Concatenation { provenance } => Box::new(ConcatenationFir {
            core: dummy_core(Nyes::Prembrionic),
            _helpers_populated: Cell::new(false),
            provenance,
        }),
        FirSpec::Creation => Box::new(CreationFir {
            core: dummy_core(Nyes::Independent),
        }),
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    use foolish_core::fir::Nyes;

    use crate::fir_kinds::IndepIntFir;
    use crate::fir_trait::FirKind;
    use crate::identifier::{Characterizations, Identifier};
    use crate::proto_brane::ProtoBrane;

    fn default_brane() -> FirSpec {
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        }
    }

    #[test]
    fn root_and_child_roundtrip() {
        let mut storage = FVMStorage::new();
        let root = storage.make_my_child(None, default_brane());
        let child = root.create_child(&mut storage, FirSpec::IndepInt { value: 42 });

        // The child is a proper child of the root.
        assert_eq!(child.get_parent(&storage), Some(root));
        // The root is self-parenting (structural root).
        assert_eq!(root.get_parent(&storage), Some(root));
        // The root's foolish_children hold exactly the child.
        let root_idx = storage.slot_index(root);
        assert_eq!(storage.slots[root_idx].foolish_children, vec![child]);
        // get round-trips the payload.
        let fir = storage.get(child);
        assert_eq!(fir.kind(), FirKind::IndepInt);
        assert_eq!(fir.as_i64(), Some(42));
    }

    #[test]
    fn with_mut_modifies_the_stored_fir() {
        let mut storage = FVMStorage::new();
        let node = storage.make_my_child(None, FirSpec::IndepInt { value: 1 });
        storage.with_mut(node, |fir| fir.core().set_nyes(Nyes::Braning));
        assert_eq!(storage.get(node).core().get_nyes(), Nyes::Braning);
    }

    #[test]
    fn home_brane_climbs_to_first_brane_like_ancestor() {
        let mut storage = FVMStorage::new();
        let root = storage.make_my_child(None, default_brane());
        let stmt = root.create_child(
            &mut storage,
            FirSpec::Statement {
                identifier: Identifier::from_parts(vec![], "x"),
                line_number: 0,
            },
        );
        let op = stmt.create_child(&mut storage, FirSpec::Operator { op: "+".into() });

        // op → stmt → root(brane): the operator's home brane is the root.
        assert_eq!(op.home_brane(&storage), root);
        // stmt → root(brane): the statement's home brane is its brane-like parent.
        assert_eq!(stmt.home_brane(&storage), root);
        // root has no proper ancestor → its home brane is itself.
        assert_eq!(root.home_brane(&storage), root);
    }

    #[test]
    fn foolref_built_with_referent() {
        let mut storage = FVMStorage::new();
        let referent: FirRef = Rc::new(RefCell::new(IndepIntFir {
            core: ProtoBrane::new(vec![], dummy_parent(), Nyes::Constant),
            value: 7,
        }));
        let foolref = storage.make_my_child(None, FirSpec::FoolRef { referent });
        assert_eq!(storage.get(foolref).kind(), FirKind::FoolRef);
        // The referent is preserved and readable through the Fir accessor.
        assert!(storage.get(foolref).as_fool_ref_referent().is_some());
    }

    #[test]
    #[should_panic(expected = "different arena")]
    fn cross_arena_pointer_fails_validation() {
        let mut a = FVMStorage::new();
        let b = FVMStorage::new();
        let ptr = a.make_my_child(None, FirSpec::IndepInt { value: 1 });
        // `ptr` is valid in `a`, not in `b`.
        let _ = b.get(ptr);
    }
}
