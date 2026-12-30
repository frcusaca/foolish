//! The ancestral climb's structure, and the direct path for null-characterized names (climb-cost study,
//! `docs/todo/climb/README.md`).
//!
//! The climb of `search_dispatch::ab_climb` walks, from a brane `c`: the statement `st(c)` (the first
//! `Statement` at or above `c`), then the brane `hb(st)` (the first brane-like node strictly above it),
//! scanning that brane's statements before `st`. That step depends only on parent links and node kinds,
//! and both are fixed when a slot is made (a spec never changes variant; a parent never changes). So the
//! step is recorded once per slot, as a `climb` parent, and the chains of those parents form a forest with
//! skew-binary jump pointers, exactly like the parent chain's own (`FVMStorage::is_at_or_beneath`).
//!
//! A null-characterized statement name that exactly one `Statement` node in the arena carries can only be
//! found at a level whose brane lists that node. The direct path asks, for each brane that lists it,
//! whether that brane is on the climb chain of the start and what the climb's scan there would do: the
//! answer of the whole climb, in O(holders x log depth) instead of one step per ancestral brane.

use super::search_engine::SearchPredicate;
use super::*;
use std::collections::HashMap;

/// "No node": the end of a chain.
const NONE: u32 = u32::MAX;

/// What a slot records for the climb. Indices into `FVMStorage::slots`; `NONE` when there is none.
#[derive(Debug, Clone, Copy)]
pub(super) struct ClimbLinks {
    /// `get_my_statement`: the node itself if a `Statement`, else its parent's (the root answers itself).
    stmt_up: u32,
    /// The nearest brane-like node at or above this one.
    brane_up: u32,
    /// The brane the climb moves to from this node, `NONE` where the climb ends (see `ab_climb`).
    parent: u32,
    /// Climb links from this node to the end of its chain.
    depth: u32,
    /// Skew-binary jump pointer along `parent`.
    jump: u32,
}

/// One null-characterized statement name.
#[derive(Debug)]
struct NullDef {
    /// The first `Statement` node allocated with the name.
    first: FirPointer,
    /// How many `Statement` nodes have been allocated with it (every copy counts).
    count: u32,
    /// Every brane-like node that has had `first` put in its statement list (a superset of those that
    /// list it now: lists only lose entries by truncation of copies).
    holders: Vec<FirPointer>,
}

/// The names the direct path may answer for.
#[derive(Debug, Default)]
pub(super) struct NullDefs {
    by_name: HashMap<String, NullDef>,
    /// Some statement's name holds `^` or `$`: `matches_pattern`'s equality test could then match a
    /// pattern by its own text, so the direct path stands down. (No identifier can; this is the guard.)
    odd_names: bool,
}

impl NullDefs {
    /// Called for every allocated slot.
    pub(super) fn note_allocated(&mut self, spec: &FirSpec, ptr: FirPointer) {
        let FirSpec::Statement { identifier, .. } = spec else {
            return;
        };
        let name = identifier.searchable_name();
        if name.contains(['^', '$']) {
            self.odd_names = true;
        }
        if !name.starts_with('\'') {
            return;
        }
        match self.by_name.get_mut(name) {
            Some(def) => def.count += 1,
            None => {
                self.by_name.insert(
                    name.to_owned(),
                    NullDef {
                        first: ptr,
                        count: 1,
                        holders: Vec::new(),
                    },
                );
            }
        }
    }
}

/// The chain memo (`docs/todo/climb/memo-proof.md`): per plain-name pattern, the answer of the climb from
/// each frame. Interior mutability because searches read the arena through `&FVMStorage`; the memo is only
/// speed, and an entry is exactly what the walk would answer from that frame.
#[derive(Debug, Default)]
pub(super) struct ClimbMemo {
    by_pattern: std::cell::RefCell<HashMap<String, HashMap<u32, Option<FirPointer>>>>,
}

impl ClimbMemo {
    pub(super) fn entries(&self) -> usize {
        self.by_pattern.borrow().values().map(HashMap::len).sum()
    }
}

fn is_brane_like_spec(spec: &FirSpec) -> bool {
    matches!(
        spec,
        FirSpec::Brane { .. } | FirSpec::ConcatHelper | FirSpec::Concatenation { .. }
    )
}

impl FVMStorage {
    fn pointer_at(&self, index: u32) -> FirPointer {
        FirPointer {
            arena: self.arena_id,
            index,
            generation: 0,
        }
    }

    /// The climb data for the slot about to be made at `ptr` with `parent` (the root is its own parent).
    pub(super) fn climb_links_for(
        &self,
        spec: &FirSpec,
        ptr: FirPointer,
        parent: FirPointer,
    ) -> ClimbLinks {
        let me = ptr.index;
        let brane_like = is_brane_like_spec(spec);
        let (stmt_up, brane_up) = if parent == ptr {
            (me, if brane_like { me } else { NONE })
        } else {
            let up = &self.slots[parent.index as usize].climb;
            (
                if matches!(spec, FirSpec::Statement { .. }) {
                    me
                } else {
                    up.stmt_up
                },
                if brane_like { me } else { up.brane_up },
            )
        };
        // `ab_climb`'s step: no statement above (or this node is the statement) ends it; otherwise it
        // goes to the first brane-like node above that statement, if the statement is not the root.
        let climb_parent = if stmt_up == me {
            NONE
        } else {
            let above = self.slots[stmt_up as usize].parent;
            if above.index == stmt_up {
                NONE
            } else {
                self.slots[above.index as usize].climb.brane_up
            }
        };
        let (depth, jump) = if climb_parent == NONE {
            (0, me)
        } else {
            let up = &self.slots[climb_parent as usize].climb;
            let first = &self.slots[up.jump as usize].climb;
            let second = first.jump;
            let second_depth = self.slots[second as usize].climb.depth;
            let equal_stretches = up.depth - first.depth == first.depth - second_depth;
            (up.depth + 1, if equal_stretches { second } else { climb_parent })
        };
        ClimbLinks {
            stmt_up,
            brane_up,
            parent: climb_parent,
            depth,
            jump,
        }
    }

    /// Records that `child` was put in `parent`'s statement list, for the names the direct path serves.
    pub(super) fn note_listed(&mut self, parent: FirPointer, child: FirPointer) {
        if self.null_defs.by_name.is_empty() {
            return;
        }
        let FirSpec::Statement { identifier, .. } = &self.slots[child.index as usize].payload.spec else {
            return;
        };
        if let Some(def) = self.null_defs.by_name.get_mut(identifier.searchable_name())
            && def.count == 1
            && def.first == child
        {
            def.holders.push(parent);
        }
    }

    /// The ancestor of `node` that is `depth` climb links from the end of its chain. `node` must be at
    /// least that deep.
    fn climb_ancestor_at(&self, mut node: u32, depth: u32) -> u32 {
        loop {
            let links = &self.slots[node as usize].climb;
            if links.depth <= depth {
                return node;
            }
            node = if self.slots[links.jump as usize].climb.depth >= depth {
                links.jump
            } else {
                links.parent
            };
        }
    }

    /// The brane the climb moves to from `node`, as the climb itself computes it.
    #[cfg(test)]
    pub(super) fn climb_parent(&self, node: FirPointer) -> Option<FirPointer> {
        let parent = self.slots[self.validate(node)].climb.parent;
        (parent != NONE).then(|| self.pointer_at(parent))
    }

    /// The answer of `ab_climb(name, start)` for a null-characterized `name`, worked out without
    /// walking the climb; `None` when this path cannot answer (the name has more than one statement, a
    /// holder is not a plain brane, ...) and the climb must run.
    ///
    /// Sound because: the climb returns only a statement whose name matches, there is exactly one such
    /// node `s`, so it returns `s` or nothing; it returns `s` exactly when some level's scan reaches `s`;
    /// a level scans a brane's statement list, which holds `s` only if the brane is in `holders`; and
    /// whether a holder is a level, and which statement it is entered at, is read from the climb chain.
    pub(super) fn climb_direct(&self, name: &str, start: FirPointer) -> Option<Option<(FirPointer, Nyes)>> {
        if self.null_defs.odd_names {
            return None;
        }
        if !name.starts_with('\'') {
            return None;
        }
        // No statement of the name was ever allocated (every one starts a registry entry): a sure miss.
        let Some(def) = self.null_defs.by_name.get(name) else {
            return Some(None);
        };
        if def.count != 1 {
            return None;
        }
        if !def
            .holders
            .iter()
            .all(|&b| matches!(self.get(b), FirSpec::Brane { .. } | FirSpec::ConcatHelper))
        {
            return None;
        }
        let start = self.validate(start) as u32;
        let start_depth = self.slots[start as usize].climb.depth;
        for &holder in &def.holders {
            let level = self.validate(holder) as u32;
            let level_depth = self.slots[level as usize].climb.depth;
            if start_depth <= level_depth {
                continue;
            }
            let entered_from = self.climb_ancestor_at(start, level_depth + 1);
            if self.slots[entered_from as usize].climb.parent != level {
                continue;
            }
            let entry = self.pointer_at(self.slots[entered_from as usize].climb.stmt_up);
            let Some(idx) = holder.find_stmt_index(self, entry) else {
                continue;
            };
            if idx > 0
                && self
                    .foolish_children(holder)
                    .iter()
                    .position(|&s| s == def.first)
                    .is_some_and(|at| at < idx)
            {
                return Some(Some((def.first, self.get_nyes(def.first))));
            }
        }
        Some(None)
    }
}

impl FVMStorage {
    /// The climb of `ab_climb`, reusing and filling the chain memo. Returns the same answer as the walk
    /// (proof: `docs/todo/climb/memo-proof.md`); `iterations` counts the levels actually visited.
    ///
    /// An entry `(c, pattern)` is `query(c, pattern)`; it is stored for a frame only if every level from
    /// that frame upward scanned a `Brane` or `ConcatHelper` list with the statement present in it.
    pub(super) fn ab_climb_memoized(
        &self,
        pattern: &str,
        start: Option<FirPointer>,
        iterations: &mut u64,
    ) -> Option<(FirPointer, Nyes)> {
        use super::search_dispatch::Level;
        use super::search_dispatch::climb_level;
        let mut current = start?;
        let mut memo = self.climb_memo.by_pattern.borrow_mut();
        if !memo.contains_key(pattern) {
            memo.insert(pattern.to_owned(), HashMap::new());
        }
        let table = memo.get_mut(pattern).expect("inserted above");
        let predicate = SearchPredicate::Name {
            pattern: pattern.to_string(),
        };
        // Frames visited since the last level that may not be memoized.
        let mut trail: Vec<u32> = Vec::new();
        let answer = loop {
            if let Some(&known) = table.get(&(self.validate(current) as u32)) {
                break known;
            }
            *iterations += 1;
            super::stepper::bump(&super::stepper::HOT.climb_branes, 1);
            match climb_level(self, current, &predicate) {
                Level::End { stable } => {
                    if stable {
                        trail.push(self.validate(current) as u32);
                    } else {
                        trail.clear();
                    }
                    break None;
                }
                Level::Hit { found, stable } => {
                    if stable {
                        trail.push(self.validate(current) as u32);
                    } else {
                        trail.clear();
                    }
                    break Some(found);
                }
                Level::Up { parent, stable } => {
                    if stable {
                        trail.push(self.validate(current) as u32);
                    } else {
                        trail.clear();
                    }
                    current = parent;
                }
            }
        };
        for frame in trail {
            table.insert(frame, answer);
        }
        answer.map(|found| (found, self.get_nyes(found)))
    }

    /// Number of (frame, pattern) entries in the chain memo (for measuring).
    pub(super) fn climb_memo_entries(&self) -> usize {
        self.climb_memo.entries()
    }
}
