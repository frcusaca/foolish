//! `SearchFir`'s own predicate-building and dispatch logic. Free functions taking `FirPointer` + `&mut
//! FVMStorage` explicitly, matching this module's `fir_op_step`/`combine` convention, rather than methods
//! on `FirPointer` itself — these are `SearchFir`-specific, not generic arena operations every kind needs.

use super::search_engine::{
    BraneNavigator, ScanOutcome, SearchPredicate, contextful_search_scan,
    contextful_search_scan_no_body_check,
};
use super::{FVMStorage, FirCursor, FirPointer, FirSpec};

use foolish_core::fir::Nyes;

fn nyes_from_found(found: Nyes) -> Nyes {
    super::nyes_from_found(found)
}

/// The statement a search found presents its written body, cloned via
/// `revive_constanic`.
///
/// **FOOP-86 §6.4 removed an NF-substitution branch here.** It used to
/// check the statement's `nf_reason` and present a fresh `Nk` node
/// instead of the written body — which is precisely the leak §6 exists
/// to close: a statement refused under FOOP-33 §4 poisoned every later
/// reader that resolved to it, destroying the very meaning the rule
/// exists to preserve. Under §6.3 the offending statement is NOT
/// refused at all (it reverts to Foolish and keeps its honest value);
/// the BRANE halts instead, so there is no poisoned value for a reader
/// to find.
pub(super) fn clone_stmt_result(
    storage: &mut FVMStorage,
    stmt: FirPointer,
    new_parent: FirPointer,
    sfm: bool,
) -> FirPointer {
    let body = storage
        .foolish_children(stmt)
        .first()
        .copied()
        .expect("statement must have a body");
    let index = FirCursor::new(stmt, storage).as_stmt_line_number().unwrap_or(0);
    storage.revive_constanic(body, new_parent, index, sfm, false)
}

/// FOOP-37 §18: whether search `ptr`, having found `stmt`, reads it by reference. Either the search was
/// written beneath an `@`, or the statement was written `@name = e`. The statement's flag applies to
/// every search that finds it, anchored ones included.
fn reads_by_reference(storage: &FVMStorage, ptr: FirPointer, stmt: FirPointer) -> bool {
    matches!(
        storage.get(ptr),
        FirSpec::Search { by_ref: true, .. } | FirSpec::Index { by_ref: true, .. }
    ) || matches!(storage.get(stmt), FirSpec::Statement { identifier, .. } if identifier.is_read_by_reference())
        || (ptr.home_brane(storage) == stmt.home_brane(storage)
            && sift_holds_unresolved_relative_index(storage, stmt))
}

/// FOOP-37 §18a: whether `stmt`'s body holds an unanchored `#-N` that has found nothing yet — one that
/// missed, or that an SFF intercepted — written in the statement itself and not inside a nested brane.
///
/// Such a statement is a positional parameter still waiting for its argument. Its index counts from the
/// line it is written on, so a copy of it taken by a reader IN THE SAME BRANE would count from the
/// reader's line of that brane and land on the wrong statement (or on the parameter itself, without
/// end). A sibling therefore reads it by reference, as if it were written `@name = …`.
///
/// A reader in ANOTHER brane still takes a copy, which counts that brane's lines: that is how a
/// relocatable snippet works (`snip = <<#-2 + #-1>>; {3, 4, snip}$`), and a system comparison is one.
///
/// A sift, not a search: a plain walk over the foolish store with no Foolish search semantics.
fn sift_holds_unresolved_relative_index(storage: &FVMStorage, stmt: FirPointer) -> bool {
    let Some(&body) = storage.foolish_children(stmt).first() else {
        return false;
    };
    // A node a search to reference holds is shared, so one node can be reached along many paths; what the
    // walk asks of a node does not depend on the path, and each is asked once. "Visited" is a stamp in a
    // reused table indexed by slot (a hash set cost 150 ns a node on Euler 19, whose statements reach
    // tens of thousands of nodes through the copies their searches hold); the walk allocates nothing.
    SIFT_MARKS.with(|marks| {
        let mut marks = marks.borrow_mut();
        let (table, stamp) = &mut *marks;
        *stamp = stamp.wrapping_add(1);
        if *stamp == 0 {
            table.iter_mut().for_each(|m| *m = 0);
            *stamp = 1;
        }
        let stamp = *stamp;
        let mut stack = vec![body];
        while let Some(node) = stack.pop() {
            let slot = node.index as usize;
            if table.len() <= slot {
                table.resize((slot + 1).next_power_of_two(), 0);
            }
            if table[slot] == stamp {
                continue;
            }
            table[slot] = stamp;
            match storage.get(node) {
                FirSpec::Index { anchored: false, .. } => {
                    if FirCursor::new(node, storage).ubc_children().is_empty()
                        && storage.get_nyes(node) != Nyes::Nk
                    {
                        return true;
                    }
                }
                // A nested brane counts its own lines; a concatenation is a brane in the making.
                FirSpec::Brane { .. } | FirSpec::Concatenation { .. } => {}
                _ => stack.extend(storage.foolish_children(node).iter().copied()),
            }
        }
        false
    })
}

thread_local! {
    /// The sift's visited marks: one stamp per arena slot, and the stamp of the walk in progress. A slot
    /// is visited in this walk when its mark equals the stamp; a new walk takes the next stamp, so the
    /// table is never cleared (but for the wrap of the counter). Only the sift touches it, and the sift
    /// does not nest. A pointer's slot index alone keys the mark, which is sound because one walk reads
    /// one arena (the pointers it follows all belong to `storage`).
    static SIFT_MARKS: std::cell::RefCell<(Vec<u32>, u32)> = const { std::cell::RefCell::new((Vec::new(), 0)) };
}

/// A statement cannot read itself. Called by every path that has just found `stmt` for search `ptr`,
/// before anything is copied or shared; if the find is a read of itself, settles `ptr` NK and returns
/// `true`.
///
/// Two shapes reach here, both through a contexted or indexed read that looks FORWARD (an unanchored
/// scan never offers a search its own statement, and settles as a miss — `{a = a + 1}`):
///
/// - `ptr` is written in, or was copied into, the very statement it found (`b = a&#1`; and `u = x&#2;
///   t = u`, where the copy of `u`'s index that `t` takes lands on `t`). Copying that statement's body
///   would copy the result under construction, without end.
/// - `ptr` would hold by reference a body that, through what it holds by reference in turn, leads back
///   to `ptr` (`@u = x&#2; @t = u`). Every reader of the value would follow that ring without end.
///
/// NK, as an anchored search that finds nothing is NK: the same statement stands in the same place in
/// every copy, so no recoordination can give it a value.
fn settle_a_read_of_itself(storage: &mut FVMStorage, ptr: FirPointer, stmt: FirPointer) -> bool {
    settle_a_read_of_itself_memo(storage, ptr, stmt, &mut None)
}

/// [`settle_a_read_of_itself`], leaving in `by_ref` the answer of [`reads_by_reference`] if it had to ask,
/// so that a caller about to ask the same question of the same, unchanged state need not walk again
/// (the question may cost a sift of the whole body).
fn settle_a_read_of_itself_memo(
    storage: &mut FVMStorage,
    ptr: FirPointer,
    stmt: FirPointer,
    by_ref: &mut Option<bool>,
) -> bool {
    let reads_itself = storage.is_at_or_beneath(ptr, stmt)
        || (*by_ref.get_or_insert_with(|| reads_by_reference(storage, ptr, stmt)) && {
            let mut at = storage.foolish_children(stmt).first().copied();
            let mut seen = std::collections::HashSet::new();
            let mut ring = false;
            while let Some(node) = at {
                if !seen.insert(node) {
                    break;
                }
                if storage.is_at_or_beneath(ptr, node) {
                    ring = true;
                    break;
                }
                at = FirCursor::new(node, storage).ubc_children().first().copied();
            }
            ring
        });
    if !reads_itself {
        return false;
    }
    let reason = "a statement cannot read itself".to_string();
    let nk = storage.make_orphan_child(ptr, FirSpec::Nk { reason });
    storage.with_mut(nk, |fir| fir.set_nyes(Nyes::Nk));
    let mut cursor = super::FirCursorMut::new(ptr, storage);
    cursor.push_search_result_pair(nk, stmt);
    cursor.set_nyes(Nyes::Nk);
    true
}

/// FOOP-37 §19b — whether search `ptr`, which has just found `stmt`, is part of a COPY made for a read of
/// `stmt`: some search above `ptr`, in the same brane and with nothing but expressions between, found
/// `stmt` and took the copy that `ptr` is a part of.
///
/// Such a `ptr` scans from the reader's position, which is where the read began, so it finds `stmt` again
/// and copies it again without end (`{ i = i; k = i; }`: `k`'s copy of `i = i` holds a search for `i`).
/// The statement `stmt` itself looked BEFORE itself, and found nothing there; so does its copy. The
/// climb stops at a statement or a brane: a search in a nested brane of the copy starts from that brane,
/// which is how a recursive function reads its own name (the argument differs each time round).
fn is_a_copy_made_for_a_read_of(storage: &FVMStorage, ptr: FirPointer, stmt: FirPointer) -> bool {
    let mut node = ptr;
    loop {
        let parent = storage.parent(node);
        if parent == node
            || matches!(storage.get(parent), FirSpec::Statement { .. })
            || FirCursor::new(parent, storage).is_brane_like()
        {
            return false;
        }
        if matches!(
            storage.get(parent),
            FirSpec::Search { .. } | FirSpec::Index { .. }
        ) {
            let held = FirCursor::new(parent, storage).ubc_children().get(1).copied();
            if held.and_then(|r| FirCursor::new(r, storage).as_fool_ref_referent()) == Some(stmt) {
                return true;
            }
        }
        node = parent;
    }
}

/// FOOP-37 §18 — search to reference. If search `ptr` reads the found `stmt` by reference, settles it
/// and returns `true`; otherwise does nothing and returns `false`, and the caller takes its copy.
///
/// A search to reference takes NO copy. It holds the found statement's own body, shared, beside the
/// usual `FoolRef` — the two-child shape holds, but `[0]` is not a clone. The body is never queued as
/// this search's task: it belongs to the statement that wrote it, and a constanic statement is never
/// stepped again in place. So the search settles at once: `Constant` or `Nk` with a target that
/// concluded or is NK, `Woconstanic` otherwise.
///
/// Two cases are left to the copying path, which already handles them: a HALTED brane (FOOP-86 §6.4b,
/// the access must settle NK), and a statement the search is itself written in. The scan does not
/// normally offer a search its own enclosing statement; if it ever does, a shared child pointing up the
/// tree would make every walk over the result loop.
pub(super) fn found_by_reference(storage: &mut FVMStorage, ptr: FirPointer, stmt: FirPointer) -> bool {
    // Settling a read of itself changes nothing unless it settles `ptr`, so what it learnt of the
    // reading (by reference or not) still holds when it returns `false`.
    let mut by_ref = None;
    if settle_a_read_of_itself_memo(storage, ptr, stmt, &mut by_ref) {
        return true;
    }
    if !by_ref.unwrap_or_else(|| reads_by_reference(storage, ptr, stmt)) {
        return false;
    }
    let Some(body) = storage.foolish_children(stmt).first().copied() else {
        return false;
    };
    if storage.unsteppable_cause(body.value(storage)).is_some() {
        return false;
    }
    let settled = match storage.get_nyes(body) {
        Nyes::Constant | Nyes::Independent => Nyes::Constant,
        Nyes::Nk => Nyes::Nk,
        _ => Nyes::Woconstanic,
    };
    // A program without any written `@` can still hold a reference (§18a), and the copy must know.
    storage.has_references = true;
    let mut cursor = super::FirCursorMut::new(ptr, storage);
    let fool_ref = cursor.create_child(FirSpec::FoolRef { referent: stmt });
    storage.with_mut(fool_ref, |fir| fir.set_nyes(Nyes::Constant));
    let me = storage.get_mut(ptr);
    // Pushed as already constanic whatever the body's state, so that it is not queued as a task.
    me.push_search_result(body, Nyes::Constant);
    me.push_ubc_child(fool_ref, Nyes::Constant);
    me.set_nyes(settled);
    true
}

/// Clones the found statement's value under `self`, pairs it with a `FoolRef` wrapping the ORIGINAL
/// statement (the two-child invariant), and moves to `Braning`. A search to reference (FOOP-37 §18)
/// takes no clone and is settled by [`found_by_reference`] instead.
fn handle_found(storage: &mut FVMStorage, ptr: FirPointer, stmt: FirPointer, sfm: bool) {
    if found_by_reference(storage, ptr, stmt) {
        return;
    }
    let clone = clone_stmt_result(storage, stmt, ptr, sfm);
    // FOOP-86 §6.4b: if what was found is a HALTED brane, this access settles NK. `revive_constanic`
    // carries the cause onto the clone, so a plain reference (`r = bad`) is caught here the same way an
    // anchored search or an index is caught at its own anchor check — no access path yields a
    // meaningful value from a meaningless brane.
    if let Some(cause) = storage.unsteppable_cause(clone) {
        // The search RESOLVED -- it found `stmt` -- but what it found is
        // a halted brane, so the access settles NK (§6.4b). This is not a
        // miss: it found something, and that something is NK, which is
        // constantew, so no recoordination can ever change it.
        //
        // The NK is pushed as the search's RESULT, not merely set on this
        // node, so it settles through the ordinary path:
        // `settle_from_ubc_result` reads `ubc_children[0]`'s NYES and
        // maps it with `nyes_from_found` (Nk -> Nk).
        let reason = storage
            .alarm_reason(clone)
            .map_or_else(|| "unsteppable brane".to_string(), str::to_owned);
        let _ = cause;
        let nk = storage.make_orphan_child(ptr, FirSpec::Nk { reason });
        storage.with_mut(nk, |fir| fir.set_nyes(Nyes::Nk));
        let mut cursor = super::FirCursorMut::new(ptr, storage);
        cursor.push_search_result_pair(nk, stmt);
        cursor.set_nyes(Nyes::Nk);
        return;
    }
    let mut cursor = super::FirCursorMut::new(ptr, storage);
    cursor.push_search_result_pair(clone, stmt);
    cursor.set_nyes(Nyes::Braning);
}

/// The value a statement PRESENTS: its `settled_constanic_result()` (the NF-refusal NK, if already
/// refused) if set, else the raw written body. Used by the two NF-refusal checks below, which must
/// compare against what a PRIOR statement already presents, not its raw RHS — poisoning must be
/// transitive (FOOP-33 §4).
pub(super) fn statement_value_for_comparison(storage: &FVMStorage, stmt: FirPointer) -> Option<FirPointer> {
    stmt.settled_constanic_result(storage)
        .or_else(|| storage.foolish_children(stmt).first().copied())
}

/// Route 1 (FOOP-86 §6.2): a null-characterized statement checks ITSELF, once its body is constanic,
/// against any EARLIER same-name null-characterized statement (IB, then AB). If the two values are not
/// `Equal`, the statement is **unsteppable** — its name is already defined in this context — and its
/// brane halts (`halt_brane_at`). Terminal: does nothing once the brane is already halted.
pub(super) fn check_null_const_conflict(
    storage: &mut FVMStorage,
    stmt: FirPointer,
    body: FirPointer,
    current_statement: Option<FirPointer>,
    current_brane: Option<FirPointer>,
) {
    if stmt
        .home_brane(storage)
        .is_some_and(|b| storage.unsteppable_cause(b).is_some())
    {
        return;
    }
    let pattern = match storage.get(stmt) {
        FirSpec::Statement { identifier, .. } => identifier.searchable_name().to_string(),
        _ => return,
    };
    let prior = ib_search_by_pattern(storage, &pattern, current_statement)
        .or_else(|| ab_search_by_pattern(storage, &pattern, current_brane));
    let Some((prior_stmt, _)) = prior else {
        return; // no earlier definition -- this statement establishes the constant.
    };
    let Some(prior_body) = statement_value_for_comparison(storage, prior_stmt) else {
        return;
    };
    if !storage.get_nyes(prior_body).is_constanic() {
        return; // prior definition not yet constanic -- nothing to compare yet.
    }
    if super::default_equal(storage, body, prior_body) != super::Equality::Equal {
        let name = match storage.get(stmt) {
            FirSpec::Statement { identifier, .. } => identifier.identifier_name().to_string(),
            _ => return,
        };
        halt_brane_at(storage, stmt, format!("'{name} already defined in context"));
    }
}

/// Shared write path for every route to unsteppability (FOOP-86 §6.2's
/// four routes): records `stmt` as its home brane's **unsteppable
/// cause** and raises the run-time-error alarm on that brane (§6.2a).
///
/// **The statement itself is left alone** — no `Nk`, no marking, no
/// `ubc_children` push. That is the whole design (§6.3/§6.4): `3` in
/// `'K = 3` is an honest `IndepInt`/`Independent` and reverts to
/// Foolish; what failed is the BRANE, which cannot finish stepping in a
/// context where a null-characterized name was given a meaning it
/// cannot have. The superseded `refuse_statement` marked the statement,
/// which put the fault exactly where readers resolve to it and leaked
/// NK into every later reader of the name.
///
/// The actual halt (stop draining, set the brane `Nk`, leave the
/// remainder unstepped) happens in the brane's own `fir_op_step` arm,
/// which consults `unsteppable_cause`; this function only records.
fn halt_brane_at(storage: &mut FVMStorage, stmt: FirPointer, reason: String) {
    let Some(brane) = stmt.home_brane(storage) else {
        return;
    };
    if storage.unsteppable_cause(brane).is_some() {
        return; // already halted -- first cause wins (§6.4).
    }
    storage.set_unsteppable_cause(brane, stmt);
    storage.with_mut(brane, |fir| fir.set_alarm_reason(reason));
}

/// Route 3 (FOOP-86 §6.2): **recoordination**. A statement whose settled
/// value is a BRANE brings that brane's members into this context. If any
/// of those members is a null-characterized name that is ALREADY defined
/// here — with a different value — the brane cannot be coordinated in.
///
/// **The unsteppable statement is the one HOLDING the value**, not any member inside it: in
/// `{A={'C=10}, B={'C=11; A}}` it is `B#1`, the anonymous `A`, that goes NK. That is what makes
/// route 3 tractable — the members are nested inside an anonymous statement's brane rather than
/// being siblings, so nothing would find them by an ordinary prior-statement search, but the
/// statement that would introduce them is right here, and it is the thing that cannot step.
///
/// Compares against the enclosing brane's EARLIER statements only
/// (`already` is truncated at `stmt`'s own index): a brane coordinated in
/// before any conflicting definition exists is fine, exactly as routes
/// 1–2 permit a first definition and refuse only a later conflicting one.
pub(super) fn check_recoordinated_null_const_conflict(
    storage: &mut FVMStorage,
    stmt: FirPointer,
    body: FirPointer,
) {
    let Some(brane) = stmt.home_brane(storage) else {
        return;
    };
    if storage.unsteppable_cause(brane).is_some() {
        return;
    }
    let value = body.value(storage);
    if !FirCursor::new(value, storage).is_brane_like() || value == body {
        return; // not a brane, or not a REFERENCE to one -- nothing coordinated in.
    }
    let siblings: Vec<FirPointer> = storage.foolish_children(brane).to_vec();
    let Some(own_index) = siblings.iter().position(|&s| s == stmt) else {
        return;
    };
    let incoming: Vec<FirPointer> = storage.foolish_children(value).to_vec();
    for member in incoming {
        let Some(pattern) = (match storage.get(member) {
            FirSpec::Statement { identifier, .. } => identifier
                .is_nully_characterizing_coordinate_name()
                .then(|| identifier.searchable_name().to_string()),
            _ => None,
        }) else {
            continue;
        };
        let Some(&prior) = siblings[..own_index].iter().find(|&&s| {
            matches!(storage.get(s), FirSpec::Statement { identifier, .. }
                if identifier.searchable_name() == pattern)
        }) else {
            continue; // that name is not defined here yet -- coordinating it in is fine.
        };
        let (Some(prior_body), Some(member_body)) = (
            statement_value_for_comparison(storage, prior),
            statement_value_for_comparison(storage, member),
        ) else {
            continue;
        };
        if !storage.get_nyes(prior_body).is_constanic() || !storage.get_nyes(member_body).is_constanic() {
            continue;
        }
        if super::default_equal(storage, member_body, prior_body) != super::Equality::Equal {
            let name = match storage.get(member) {
                FirSpec::Statement { identifier, .. } => identifier.identifier_name().to_string(),
                _ => continue,
            };
            // The conflict belongs to THIS statement -- it is the one that cannot be stepped, because
            // coordinating the brane in would give `'{name}` a second meaning here. The statement
            // settles NK; the RECEIVING brane is untouched and keeps stepping its other statements:
            // `{A={'C=1}, B={'C=2, D=A}}` must yield `{A={'C=1}, B={'C=2, D=NK}}`. The brane segregates
            // the runtime error — outside this statement only an ordinary NK value propagates, by the
            // ordinary rules.
            let reason = format!("'{name} already defined in context");
            // The statement and its body settle NK, and the reason is
            // recorded as an alarm on each. `ubc_children` is deliberately
            // LEFT ALONE: the search genuinely FOUND its target, and `[0]`
            // is the true record of what it found. What failed is
            // COORDINATING that brane into this context, which is a fact
            // about this statement, not about the search's result.
            //
            // This also preserves the FoolRefFir two-child invariant
            // (`[0]` value, `[1]` FoolRef) that `&`-searches and result
            // chains depend on. The render-side consequence is handled
            // where it belongs, in `render_process_or_result`: a node that
            // itself settled NK while its result stayed conclusive reverts to its written
            // form. The search FIR carries the NK; it does not need to change `ubc_children`.
            for target in [body, stmt] {
                storage.with_mut(target, |fir| {
                    fir.set_nyes(Nyes::Nk);
                    fir.set_alarm_reason(reason.clone());
                });
            }
            return;
        }
    }
}

/// Route 4 (FOOP-86 §6.2): a null-characterized statement whose constanic value resolves to a
/// creation that ALREADY has a DIFFERENT original name is **unsteppable** — named creations
/// cannot be renamed (FOOP-33) — and its brane halts. It shares the routes 1–3 mechanism
/// (FOOP-86 §6.6 Q-C) because it is the same kind of fault: a null-characterized name given a
/// meaning it cannot have. Terminal, same guard as `check_null_const_conflict`.
pub(super) fn check_rename_of_named_creation(storage: &mut FVMStorage, stmt: FirPointer, body: FirPointer) {
    if stmt
        .home_brane(storage)
        .is_some_and(|b| storage.unsteppable_cause(b).is_some())
    {
        return;
    }
    let is_nully = match storage.get(stmt) {
        FirSpec::Statement { identifier, .. } => identifier.is_nully_characterizing_coordinate_name(),
        _ => return,
    };
    if !is_nully {
        return;
    }
    let resolved = body.value(storage);
    if !matches!(storage.get(resolved), FirSpec::Creation) {
        return; // not a creation reference at all -- nothing to forbid.
    }
    let Some(original_name) = resolved.get_display_name(storage, stmt) else {
        return; // the creation has no original name at all -- nothing to protect.
    };
    let pattern = match storage.get(stmt) {
        FirSpec::Statement { identifier, .. } => identifier.searchable_name().to_string(),
        _ => return,
    };
    if original_name != pattern {
        let name = match storage.get(stmt) {
            FirSpec::Statement { identifier, .. } => identifier.identifier_name().to_string(),
            _ => return,
        };
        halt_brane_at(storage, stmt, format!("'{name} is already a named creation"));
    }
}

/// The null-characterized name-constant rule (FOOP-33 §4), applied at concatenation merge time:
/// `check_null_const_conflict`'s own `fir_op_step` gate never fires for a merge-cloned statement
/// (`revive_constanic` builds it already-constanic, skipping `Prembrionic`/`Embryonic`/`Braning`
/// entirely), so this enforces the same rule directly, against statements already merged BEFORE
/// `new_stmt`. `already_merged` is searched in REVERSE (nearest-first) so a same-name chain compares
/// each new one against the NEAREST prior, transitively carrying any earlier refusal forward via
/// `statement_value_for_comparison`'s constanic-result-first read.
pub(super) fn apply_null_const_rule_to_merged_stmt(
    storage: &mut FVMStorage,
    new_stmt: FirPointer,
    already_merged: &[FirPointer],
    merged_brane: FirPointer,
) {
    let (is_nully, pattern) = match storage.get(new_stmt) {
        FirSpec::Statement { identifier, .. } => (
            identifier.is_nully_characterizing_coordinate_name(),
            identifier.searchable_name().to_string(),
        ),
        _ => return,
    };
    if !is_nully {
        return;
    }
    let Some(&prior_stmt) = already_merged.iter().rev().find(|&&s| {
        matches!(storage.get(s), FirSpec::Statement { identifier, .. }
            if identifier.searchable_name() == pattern)
    }) else {
        return; // first occurrence of this null-const name in the merge -- permitted.
    };
    let Some(new_body) = statement_value_for_comparison(storage, new_stmt) else {
        return;
    };
    let Some(prior_body) = statement_value_for_comparison(storage, prior_stmt) else {
        return;
    };
    if !storage.get_nyes(new_body).is_constanic() || !storage.get_nyes(prior_body).is_constanic() {
        return; // one side not yet constanic -- nothing to compare yet.
    }
    if super::default_equal(storage, new_body, prior_body) != super::Equality::Equal {
        let name = match storage.get(new_stmt) {
            FirSpec::Statement { identifier, .. } => identifier.identifier_name().to_string(),
            _ => return,
        };
        // Route 2 (FOOP-86 §6.2): the conflict arose during a concatenation merge rather than being
        // written directly, but it is the same fault and takes the same halt. `merged_brane` (the
        // `ConcatHelper` these clones are being added to) is passed explicitly rather than derived via
        // `home_brane`, because the clone's parent chain is still being built at this point.
        if storage.unsteppable_cause(merged_brane).is_none() {
            storage.set_unsteppable_cause(merged_brane, new_stmt);
            storage.with_mut(merged_brane, |fir| {
                fir.set_alarm_reason(format!("'{name} already defined in context"))
            });
        }
    }
}

/// Builds a single `ConcatHelper` holding ALL merged lines (no `MAX_BRANE_SIZE` limit).
/// Constanic-clones every element's statements (in order, via each element's OWN resolved `.value()`)
/// into one flat `ConcatHelper`, applying the null-const merge rule to each clone as it is added, then
/// pushes the helper as `ptr`'s sole `ubc_children` entry. Structural only — the CALLER decides `ptr`'s
/// own NYES. A no-op when there are no lines at all.
pub(super) fn populate_concat_helpers(storage: &mut FVMStorage, ptr: FirPointer) {
    let elements: Vec<FirPointer> = storage.foolish_children(ptr).to_vec();

    let total_lines: usize = elements
        .iter()
        .map(|&e| {
            let resolved = e.value(storage);
            FirCursor::new(resolved, storage).stmt_count().unwrap_or(0)
        })
        .sum();
    if total_lines == 0 {
        return;
    }

    // Build the (empty) helper first so its pointer becomes the parent of every cloned line —
    // cross-element search resolution walks to it. `make_orphan_child`, not `create_child`: the helper
    // belongs ONLY in `ubc_children`, never `foolish_children`.
    let helper = storage.make_orphan_child(ptr, FirSpec::ConcatHelper);

    let mut cloned_stmts: Vec<FirPointer> = Vec::with_capacity(total_lines);
    for &elem in &elements {
        let resolved = elem.value(storage);
        // A quoted constituent (`<<{…}>>`, or a bare brane, which the compiler quotes) ends its deferral
        // here: its statements leave the quote as written (FOOP-37 §7).
        let quoted = matches!(storage.get(elem), FirSpec::StayFullyFoolish);
        let count = FirCursor::new(resolved, storage).stmt_count().unwrap_or(0);
        // FOOP-37 §19: the constituent's statements arrive in the joined brane together, so they are
        // copied as ONE copy: a reference from one of them to another finds the other already copied
        // ("inside the copy") and looks its label up again in the joined brane.
        storage.copy_in_progress = true;
        for i in 0..count {
            let Some(stmt) = FirCursor::new(resolved, storage).stmt_at(i) else {
                continue;
            };
            let global_idx = cloned_stmts.len();
            let clone = if quoted {
                storage.revive_unquoted(stmt, helper, global_idx)
            } else {
                storage.revive_constanic(stmt, helper, global_idx, false, false)
            };
            apply_null_const_rule_to_merged_stmt(storage, clone, &cloned_stmts, helper);
            cloned_stmts.push(clone);
        }
        storage.copy_in_progress = false;
        storage.copied_statements.clear();
    }

    if cloned_stmts.is_empty() {
        return;
    }
    let mut cursor = super::FirCursorMut::new(ptr, storage);
    cursor.push_ubc_child(helper);
}

pub(super) fn settle_from_ubc_result(storage: &mut FVMStorage, ptr: FirPointer) {
    let result_nyes = FirCursor::new(ptr, storage)
        .ubc_children()
        .first()
        .map(|&r| storage.get_nyes(r))
        .unwrap_or(Nyes::Nk);
    if result_nyes.is_constanic() {
        storage.with_mut(ptr, |fir| fir.set_nyes(nyes_from_found(result_nyes)));
    }
}

/// `self`'s value operand: index `1` if anchored (the anchor occupies `[0]`), else index `0`.
fn value_child(storage: &FVMStorage, ptr: FirPointer) -> FirPointer {
    let anchored = matches!(storage.get(ptr), FirSpec::Search { anchored: true, .. });
    let idx = if anchored { 1 } else { 0 };
    storage.foolish_children(ptr)[idx]
}

/// An immediate-brane name search, scanning backward from (but excluding) the current statement's own
/// position. `checked_sub`, not `saturating_sub`: a statement at position 0 has no preceding range at
/// all, and the `?` on `None` is exactly the self-hit guard.
fn ib_search_with_engine(
    storage: &FVMStorage,
    ptr: FirPointer,
    current_statement: Option<FirPointer>,
) -> Option<(FirPointer, Nyes)> {
    let pattern = match storage.get(ptr) {
        FirSpec::Search { pattern, .. } => pattern.clone(),
        _ => return None,
    };
    ib_search_by_pattern(storage, &pattern, current_statement)
}

/// Generalization of [`ib_search_with_engine`] taking the search pattern directly rather than reading
/// it off a `FirSpec::Search` node — needed by `check_null_const_conflict` (FOOP-33 §4), which searches
/// by the STATEMENT's own `searchable_name()`, not by a `Search` node's pattern (the statement itself
/// is not a `Search`).
pub(super) fn ib_search_by_pattern(
    storage: &FVMStorage,
    pattern: &str,
    current_statement: Option<FirPointer>,
) -> Option<(FirPointer, Nyes)> {
    let stmt = current_statement?;
    let brane = stmt.home_brane(storage)?;
    let idx = brane.find_stmt_index(storage, stmt)?;
    let search_end = idx.checked_sub(1)?;
    let mut nav = BraneNavigator::new(storage, brane, false);
    nav.set_range(0, search_end);
    let predicate = SearchPredicate::Name {
        pattern: pattern.to_string(),
    };
    match contextful_search_scan_no_body_check(storage, &mut nav, &predicate) {
        ScanOutcome::Found(found) => Some((found, storage.get_nyes(found))),
        _ => None,
    }
}

/// An ancestral-brane name search, climbing outward one brane at a time, scanning each ancestor's
/// statements strictly BEFORE the position the climb entered it from.
fn ab_search_with_engine(
    storage: &FVMStorage,
    ptr: FirPointer,
    current_brane: Option<FirPointer>,
) -> Option<(FirPointer, Nyes)> {
    let pattern = match storage.get(ptr) {
        FirSpec::Search { pattern, .. } => pattern.clone(),
        _ => return None,
    };
    ab_search_by_pattern(storage, &pattern, current_brane)
}

/// Generalization of [`ab_search_with_engine`] taking the search pattern directly — see
/// [`ib_search_by_pattern`]'s doc comment for why `StatementFir`'s NF-refusal checks need this shape.
pub(super) fn ab_search_by_pattern(
    storage: &FVMStorage,
    pattern: &str,
    current_brane: Option<FirPointer>,
) -> Option<(FirPointer, Nyes)> {
    let class = super::stepper::ClimbClass::of(pattern, false);
    if class == super::stepper::ClimbClass::NullCharacterized
        && direct_climb_enabled()
        && let Some(start) = current_brane
        && let Some(name) = super::search_engine::plain_name(pattern)
        && let Some(direct) = storage.climb_direct(name, start)
    {
        // The shadow check, in debug builds only: the walk must agree with the direct answer, always.
        #[cfg(debug_assertions)]
        {
            let walked = ab_climb(storage, pattern, current_brane, &mut 0);
            assert_eq!(
                walked, direct,
                "direct climb disagrees with the walk for {pattern} from {start:?}"
            );
        }
        super::stepper::bump(&super::stepper::HOT.climb_direct, 1);
        super::stepper::record_climb(class, 0);
        return direct;
    }
    let mut iterations = 0;
    let memoizable = memo_climb_enabled() && super::search_engine::plain_name(pattern).is_some();
    let result = if memoizable {
        let answer = storage.ab_climb_memoized(pattern, current_brane, &mut iterations);
        // The shadow check, in debug builds only: the walk (which never reads the memo) must agree.
        #[cfg(debug_assertions)]
        {
            let walked = ab_climb(storage, pattern, current_brane, &mut 0);
            assert_eq!(
                walked, answer,
                "memoized climb disagrees with the walk for {pattern} from {current_brane:?}"
            );
        }
        answer
    } else {
        ab_climb(storage, pattern, current_brane, &mut iterations)
    };
    super::stepper::record_climb(
        super::stepper::ClimbClass::of(pattern, result.is_some()),
        iterations,
    );
    result
}

/// A measurement-only simulation (`FOOLISH_STATS=memo`) of a memo of ancestral misses: it changes no
/// result. It records, per (brane, pattern), the longest prefix a scan missed on and the statement count
/// then, and counts the later scans such a memo would have skipped.
mod memo_probe {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::sync::atomic::Ordering::Relaxed;

    thread_local! {
        static MISSES: RefCell<HashMap<(FirPointer, String), (usize, usize)>> = RefCell::new(HashMap::new());
    }

    fn on() -> bool {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var("FOOLISH_STATS").is_ok_and(|v| v == "memo"))
    }

    /// Counts the level, and the skip a memo would have made. Returns whether the memo covered it.
    pub(super) fn before_scan(storage: &FVMStorage, brane: FirPointer, pattern: &str, idx: usize) -> bool {
        if !on() {
            return false;
        }
        let memo = &super::super::stepper::HOT.climb_memo;
        memo[0].fetch_add(1, Relaxed);
        let len = FirCursor::new(brane, storage).stmt_count().unwrap_or(0);
        let hit = MISSES.with_borrow(|m| m.get(&(brane, pattern.to_owned())).copied());
        let Some((missed_through, len_then)) = hit else {
            return false;
        };
        if idx > missed_through {
            return false;
        }
        memo[1].fetch_add(1, Relaxed);
        if storage.get_nyes(brane).is_constanic() {
            memo[2].fetch_add(1, Relaxed);
        }
        if len == len_then {
            memo[3].fetch_add(1, Relaxed);
        }
        true
    }

    /// Records a missed scan of the first `idx` statements.
    pub(super) fn after_miss(
        storage: &FVMStorage,
        brane: FirPointer,
        pattern: &str,
        idx: usize,
        covered: bool,
    ) {
        if !on() || covered {
            return;
        }
        let len = FirCursor::new(brane, storage).stmt_count().unwrap_or(0);
        MISSES.with_borrow_mut(|m| {
            m.insert((brane, pattern.to_owned()), (idx, len));
        });
    }
}

/// The chain memo is on unless `FOOLISH_CLIMB` is `reference` (everything off) or `nomemo` (the direct path
/// stays; for measuring the memo alone).
fn memo_climb_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("FOOLISH_CLIMB").is_ok_and(|v| v == "reference" || v == "nomemo"))
}

/// `FOOLISH_CLIMB=reference` turns the direct path off, for measuring before and after.
fn direct_climb_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("FOOLISH_CLIMB").is_ok_and(|v| v == "reference"))
}

/// What one level of the climb did (see [`climb_level`]). `stable` is false when the level cannot be
/// memoized: the statement was not in a `Brane`/`ConcatHelper` list (`docs/todo/climb/memo-proof.md`, item 5).
pub(super) enum Level {
    /// The climb ends here with no answer.
    End { stable: bool },
    /// The level's scan found `found`.
    Hit { found: FirPointer, stable: bool },
    /// No hit; the climb continues from `parent`.
    Up { parent: FirPointer, stable: bool },
}

/// One level of [`ab_climb`], the same steps in the same order.
pub(super) fn climb_level(
    storage: &FVMStorage,
    current_brane: FirPointer,
    predicate: &SearchPredicate,
) -> Level {
    let stmt = current_brane.get_my_statement(storage);
    if stmt == current_brane {
        return Level::End { stable: true };
    }
    let Some(parent_brane) = stmt.home_brane(storage) else {
        return Level::End { stable: true };
    };
    let plain_list = matches!(
        storage.get(parent_brane),
        FirSpec::Brane { .. } | FirSpec::ConcatHelper
    );
    let idx = parent_brane.find_stmt_index(storage, stmt);
    let stable = plain_list && idx.is_some();
    if let Some(idx) = idx
        && idx > 0
    {
        let mut nav = BraneNavigator::new(storage, parent_brane, false);
        nav.set_range(0, idx - 1);
        if let ScanOutcome::Found(found) =
            contextful_search_scan_no_body_check(storage, &mut nav, predicate)
        {
            return Level::Hit { found, stable };
        }
    }
    if parent_brane == current_brane {
        return Level::End { stable };
    }
    Level::Up {
        parent: parent_brane,
        stable,
    }
}

/// The climb itself; `iterations` counts the branes visited (for [`ab_search_by_pattern`]'s statistics).
pub(super) fn ab_climb(
    storage: &FVMStorage,
    pattern: &str,
    current_brane: Option<FirPointer>,
    iterations: &mut u64,
) -> Option<(FirPointer, Nyes)> {
    let mut current_brane = current_brane?;
    // One predicate for the whole climb: the pattern does not change from one ancestor to the next.
    let predicate = SearchPredicate::Name {
        pattern: pattern.to_string(),
    };
    loop {
        *iterations += 1;
        super::stepper::bump(&super::stepper::HOT.climb_branes, 1);
        let stmt = current_brane.get_my_statement(storage);
        if stmt == current_brane {
            return None;
        }
        let parent_brane = stmt.home_brane(storage)?;
        if let Some(idx) = parent_brane.find_stmt_index(storage, stmt)
            && idx > 0
        {
            let mut nav = BraneNavigator::new(storage, parent_brane, false);
            nav.set_range(0, idx - 1);
            let probe = memo_probe::before_scan(storage, parent_brane, pattern, idx);
            if let ScanOutcome::Found(found) =
                contextful_search_scan_no_body_check(storage, &mut nav, &predicate)
            {
                return Some((found, storage.get_nyes(found)));
            }
            memo_probe::after_miss(storage, parent_brane, pattern, idx, probe);
        }
        if parent_brane == current_brane {
            return None;
        }
        current_brane = parent_brane;
    }
}

/// A search has met statement `stmt`, which fits what it looks for but whose body is not constanic yet
/// (FOOP-07 §4.2, FOOP-37 §8: a search over a waiting thing waits; NK is for a provable miss). The search
/// settles WOCONSTANIC: it neither found a value nor proved a miss.
///
/// Unless `stmt` is the statement the search is written in (or the search is part of it), which can
/// never become ready for the search that needs it: that is a read of itself, NK as `b = a&#1` is.
fn settle_waiting_on_candidate(storage: &mut FVMStorage, ptr: FirPointer, stmt: FirPointer) {
    if settle_a_read_of_itself(storage, ptr, stmt) {
        return;
    }
    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
}

/// What a contexted search from an anchor's position came to.
enum ContextedScan {
    /// The statement found, and its body's NYES.
    Found(FirPointer, Nyes),
    /// The scan reached a matching statement whose body is not constanic yet: the search waits on it.
    Pending(FirPointer),
    /// Nothing found, or nothing to scan (no position, no range, no pattern).
    Miss,
}

/// Reads the anchor's `FoolRef` bookkeeping entry (`ubc_children[1]`, per the two-child invariant),
/// resolves ITS referent's home brane and position, then scans a range strictly AFTER (forward) or
/// BEFORE (backward) that position within the SAME home brane — a contexted search never leaves the
/// home brane (AGENTS.md §Searches).
fn contexted_search_from_anchor(storage: &FVMStorage, ptr: FirPointer, forward: bool) -> ContextedScan {
    contexted_scan_over_range(storage, ptr, forward).unwrap_or(ContextedScan::Miss)
}

/// The body of [`contexted_search_from_anchor`]; `None` where there is no position or range to scan.
fn contexted_scan_over_range(
    storage: &FVMStorage,
    ptr: FirPointer,
    forward: bool,
) -> Option<ContextedScan> {
    let anchor = storage.foolish_children(ptr)[0];
    let fool_ref_fir = FirCursor::new(anchor, storage).ubc_children().get(1).copied()?;
    let referent = FirCursor::new(fool_ref_fir, storage).as_fool_ref_referent()?;
    let h_brane = referent.home_brane(storage)?;
    let p = h_brane.find_stmt_index(storage, referent)?;
    let brane_len = FirCursor::new(h_brane, storage).stmt_count().unwrap_or(0);
    if brane_len == 0 {
        return None;
    }
    let (scan_start, scan_end) = if forward {
        if p + 1 >= brane_len {
            return None;
        }
        (p + 1, brane_len - 1)
    } else {
        if p == 0 {
            return None;
        }
        (0, p - 1)
    };
    let mut nav = BraneNavigator::new(storage, h_brane, forward);
    nav.set_range(scan_start, scan_end);
    let (is_value_search, pattern) = match storage.get(ptr) {
        FirSpec::Search {
            is_value_search,
            pattern,
            ..
        } => (*is_value_search, pattern.clone()),
        _ => return None,
    };
    let predicate = if is_value_search {
        let value_fir = value_child(storage, ptr);
        SearchPredicate::Value { pattern: value_fir }
    } else if pattern.is_empty() {
        return None;
    } else {
        SearchPredicate::Name { pattern }
    };
    match contextful_search_scan(storage, &mut nav, &predicate) {
        ScanOutcome::Found(stmt) => {
            let nyes = storage
                .foolish_children(stmt)
                .first()
                .map(|&b| storage.get_nyes(b))
                .unwrap_or(Nyes::Nk);
            Some(ContextedScan::Found(stmt, nyes))
        }
        ScanOutcome::Pending(candidate) => Some(ContextedScan::Pending(candidate)),
        ScanOutcome::NkStop | ScanOutcome::Miss => None,
    }
}

/// The NAME-SEARCH path — the `is_value_search` branch is [`value_search_step`] below.
pub(crate) fn name_search_step(
    storage: &mut FVMStorage,
    ptr: FirPointer,
    current_statement: Option<FirPointer>,
    current_brane: Option<FirPointer>,
    has_ancestral_sfm: bool,
    under_sff: bool,
) {
    let (anchored, forward, contexted) = match storage.get(ptr) {
        FirSpec::Search {
            anchored,
            forward,
            contexted,
            ..
        } => (*anchored, *forward, *contexted),
        other => unreachable!("name_search_step called on non-Search spec: {other:?}"),
    };
    // FOOP-37 §5: only what an UNANCHORED search brings back is carried in suspension. An anchored search
    // beneath an SF copies normally.
    let has_ancestral_sfm = has_ancestral_sfm && !anchored;
    match storage.get_nyes(ptr) {
        Nyes::Prembrionic => {
            if anchored {
                let anchor = storage.foolish_children(ptr)[0];
                storage.with_mut(ptr, |fir| fir.push_task(anchor));
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
            } else {
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Embryonic));
            }
        }
        Nyes::Embryonic => {
            if anchored {
                let anchor = storage.foolish_children(ptr)[0];
                storage.with_mut(ptr, |fir| fir.push_task(anchor));
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
            } else if !FirCursor::new(ptr, storage).ubc_children().is_empty() {
                settle_from_ubc_result(storage, ptr);
            } else if under_sff {
                // FOOP-37 §4: beneath an SFF an unanchored search does not scan.
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic));
            } else {
                match ib_search_with_engine(storage, ptr, current_statement) {
                    // A copy of `stmt`'s own body that finds `stmt` again has looked where `stmt` itself
                    // looked: before `stmt` there is nothing, so this is an ordinary miss of this brane.
                    Some((stmt, _nyes)) if is_a_copy_made_for_a_read_of(storage, ptr, stmt) => {
                        storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                    }
                    Some((stmt, _nyes)) => {
                        handle_found(storage, ptr, stmt, has_ancestral_sfm);
                        // Do NOT clobber a terminal state `handle_found` already reached. It settles NK
                        // when what it found is a halted brane (FOOP-86 §6.4b); unconditionally writing
                        // `Braning` here would regress that constanic node to pre-constanic and send it
                        // on to the AB stage, where an unanchored miss settles ECONSTANIC — leaving `r
                        // = bad` ECONSTANIC instead of NK.
                        if !storage.get_nyes(ptr).is_constanic() {
                            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
                        }
                    }
                    None => storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning)),
                }
            }
        }
        Nyes::Braning => {
            if !FirCursor::new(ptr, storage).ubc_children().is_empty() {
                settle_from_ubc_result(storage, ptr);
            } else if contexted && anchored {
                match contexted_search_from_anchor(storage, ptr, forward) {
                    ContextedScan::Found(stmt, _nyes) => {
                        handle_found(storage, ptr, stmt, has_ancestral_sfm)
                    }
                    ContextedScan::Pending(stmt) => settle_waiting_on_candidate(storage, ptr, stmt),
                    // `anchored` is always true in this branch, so a miss settles Nk (an unanchored
                    // miss would settle Econstanic instead) — unless the anchor is still waiting.
                    ContextedScan::Miss => {
                        let anchor = storage.foolish_children(ptr)[0];
                        let settled = if anchor.is_waiting_anchor(storage) {
                            Nyes::Woconstanic
                        } else {
                            Nyes::Nk
                        };
                        storage.with_mut(ptr, |fir| fir.set_nyes(settled));
                    }
                }
            } else if anchored {
                let anchor = storage.foolish_children(ptr)[0];
                let resolved = anchor.value(storage);
                if anchor.is_waiting_anchor(storage) {
                    // A waiting anchor (§8): the scan never ran.
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
                } else if storage.get_nyes(resolved) == Nyes::Nk
                    || storage.unsteppable_cause(resolved).is_some()
                    || !FirCursor::new(resolved, storage).is_brane_like()
                {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
                } else {
                    let mut nav = BraneNavigator::new(storage, resolved, forward);
                    let pattern = match storage.get(ptr) {
                        FirSpec::Search { pattern, .. } => pattern.clone(),
                        _ => unreachable!(),
                    };
                    let predicate = SearchPredicate::Name { pattern };
                    match contextful_search_scan_no_body_check(storage, &mut nav, &predicate) {
                        ScanOutcome::Found(stmt) => {
                            handle_found(storage, ptr, stmt, has_ancestral_sfm);
                        }
                        _ => storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk)),
                    }
                }
            } else {
                match ab_search_with_engine(storage, ptr, current_brane) {
                    // As in the IB stage above: a copy made for a read of `stmt` that finds `stmt` again.
                    Some((stmt, _nyes)) if is_a_copy_made_for_a_read_of(storage, ptr, stmt) => {
                        storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic));
                    }
                    Some((stmt, _nyes)) => handle_found(storage, ptr, stmt, has_ancestral_sfm),
                    None => storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic)),
                }
            }
        }
        _ => {}
    }
}

/// Builds a `Value` predicate if the pattern is empty (`?=`/`~=`), else a `NameValue` predicate
/// (`?name=v`/`~name=v`). `None` if the value operand is not yet constanic — the caller
/// ([`check_value_pattern_ready`]) is responsible for confirming readiness first.
fn build_value_predicate(storage: &FVMStorage, ptr: FirPointer) -> Option<SearchPredicate> {
    let value_fir = value_child(storage, ptr);
    if !storage.get_nyes(value_fir).is_constanic() {
        return None;
    }
    let pattern = match storage.get(ptr) {
        FirSpec::Search { pattern, .. } => pattern.clone(),
        _ => return None,
    };
    if pattern.is_empty() {
        Some(SearchPredicate::Value { pattern: value_fir })
    } else {
        Some(SearchPredicate::NameValue {
            name: pattern,
            value: value_fir,
        })
    }
}

/// Gates the value-search dispatch on the value operand's own NYES (FOOP-23): pre-constanic → push as
/// task, not ready; NK → Nk; WOCONSTANIC → inherit Woconstanic (waiting on constanics, not a miss);
/// ECONSTANIC → inherit Econstanic; else confirm the resolved value is either an integer or a creation
/// (the two comparable value kinds), else Nk.
fn check_value_pattern_ready(storage: &mut FVMStorage, ptr: FirPointer) -> bool {
    let value_fir = value_child(storage, ptr);
    let nyes = storage.get_nyes(value_fir);
    if !nyes.is_constanic() {
        storage.with_mut(ptr, |fir| fir.push_task(value_fir));
        return false;
    }
    match nyes {
        Nyes::Nk => {
            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
            return false;
        }
        Nyes::Woconstanic => {
            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
            return false;
        }
        Nyes::Econstanic => {
            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic));
            return false;
        }
        _ => {}
    }
    let resolved = value_fir.value(storage);
    let resolved_is_creation = matches!(storage.get(resolved), FirSpec::Creation);
    if FirCursor::new(value_fir, storage).as_i64().is_none() && !resolved_is_creation {
        storage.with_mut(ptr, |fir| {
            fir.set_alarm_reason(
                "VALUE-SEARCH-UNSUPPORTED-PATTERN: pattern is neither integer nor creation".to_string(),
            )
        });
        storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
        return false;
    }
    true
}

/// The value-search dispatch (`?=`/`~=`/`?name=v`/`~name=v`), a distinct three-phase shape from
/// [`name_search_step`]'s two phases: `Prembrionic` pushes BOTH the anchor (if anchored) and the value
/// operand as tasks together (unlike name-search, which pushes only the anchor); `Embryonic`
/// (unanchored only — anchored searches skip straight to `Braning`) does the IB-equivalent backward
/// scan bounded to the enclosing statement's own position; `Braning` does the
/// contexted/anchored/unanchored (AB-style) dispatch, mirroring `name_search_step`'s `Braning` arm
/// shape closely but scanning with the value predicate instead of a name predicate.
/// Queues a value search's operands — its anchor when it has one, then its value pattern — and moves
/// it to the state in which it waits for them: `Braning` when anchored, `Embryonic` when not.
fn queue_value_search_operands(storage: &mut FVMStorage, ptr: FirPointer, anchored: bool) {
    if anchored {
        let anchor = storage.foolish_children(ptr)[0];
        storage.with_mut(ptr, |fir| fir.push_task(anchor));
    }
    let value_fir = value_child(storage, ptr);
    storage.with_mut(ptr, |fir| fir.push_task(value_fir));
    let waiting = if anchored { Nyes::Braning } else { Nyes::Embryonic };
    storage.with_mut(ptr, |fir| fir.set_nyes(waiting));
}

pub(crate) fn value_search_step(
    storage: &mut FVMStorage,
    ptr: FirPointer,
    has_ancestral_sfm: bool,
    under_sff: bool,
) {
    let (anchored, forward, contexted) = match storage.get(ptr) {
        FirSpec::Search {
            anchored,
            forward,
            contexted,
            ..
        } => (*anchored, *forward, *contexted),
        other => unreachable!("value_search_step called on non-Search spec: {other:?}"),
    };
    // FOOP-37 §5: only what an UNANCHORED search brings back is carried in suspension. An anchored search
    // beneath an SF copies normally.
    let has_ancestral_sfm = has_ancestral_sfm && !anchored;
    match storage.get_nyes(ptr) {
        Nyes::Prembrionic => queue_value_search_operands(storage, ptr, anchored),
        Nyes::Embryonic => {
            if !FirCursor::new(ptr, storage).ubc_children().is_empty() {
                settle_from_ubc_result(storage, ptr);
                return;
            }
            // FOOP-37 §12, defect S: `Embryonic` is the unanchored search's scanning state, which an
            // anchored search never occupies on its own — it goes `Prembrionic` → `Braning`. An anchored
            // search found here was RESET by a constanic copy, so its anchor and pattern have not been
            // queued since. It starts over, as `name_search_step`'s `Embryonic` arm does.
            if anchored {
                queue_value_search_operands(storage, ptr, anchored);
                return;
            }
            if !check_value_pattern_ready(storage, ptr) {
                return;
            }
            // FOOP-37 §4: beneath an SFF an unanchored search steps its pattern, then does not scan.
            if under_sff {
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic));
                return;
            }
            let predicate = build_value_predicate(storage, ptr).expect("checked ready");
            if let Some((stmt_ref, brane_ref)) = ptr.find_enclosing_stmt_and_brane(storage)
                && let Some(idx) = brane_ref.find_stmt_index(storage, stmt_ref)
                && idx > 0
            {
                let range_end = idx - 1;
                let mut nav = BraneNavigator::new(storage, brane_ref, false);
                nav.set_range(0, range_end);
                match contextful_search_scan(storage, &mut nav, &predicate) {
                    ScanOutcome::Found(stmt) => {
                        handle_found(storage, ptr, stmt, has_ancestral_sfm);
                    }
                    ScanOutcome::NkStop => {
                        storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
                        return;
                    }
                    ScanOutcome::Pending(stmt) => {
                        settle_waiting_on_candidate(storage, ptr, stmt);
                        return;
                    }
                    ScanOutcome::Miss => {
                        if !anchored {
                            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic));
                            return;
                        }
                    }
                }
            } else if !anchored {
                storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Econstanic));
                return;
            }
            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Braning));
        }
        Nyes::Braning => {
            if !FirCursor::new(ptr, storage).ubc_children().is_empty() {
                settle_from_ubc_result(storage, ptr);
                return;
            }
            if !check_value_pattern_ready(storage, ptr) {
                return;
            }
            let predicate = build_value_predicate(storage, ptr).expect("checked ready");
            let scan_outcome = if contexted && anchored {
                let anchor = storage.foolish_children(ptr)[0];
                let anchor_constanic = storage.get_nyes(anchor).is_constanic();
                match contexted_search_from_anchor(storage, ptr, forward) {
                    ContextedScan::Found(stmt, _nyes) => {
                        handle_found(storage, ptr, stmt, has_ancestral_sfm);
                        return;
                    }
                    ContextedScan::Pending(stmt) => {
                        settle_waiting_on_candidate(storage, ptr, stmt);
                        return;
                    }
                    ContextedScan::Miss => {
                        if !anchor_constanic {
                            return;
                        }
                        if anchor.is_waiting_anchor(storage) {
                            storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
                            return;
                        }
                        ScanOutcome::Miss
                    }
                }
            } else if anchored {
                let anchor = storage.foolish_children(ptr)[0];
                let resolved = anchor.value(storage);
                if storage.get_nyes(resolved) == Nyes::Nk || storage.unsteppable_cause(resolved).is_some() {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
                    return;
                }
                if anchor.is_waiting_anchor(storage) {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Woconstanic));
                    return;
                }
                if !FirCursor::new(resolved, storage).is_brane_like() {
                    ScanOutcome::Miss
                } else {
                    let mut nav = BraneNavigator::new(storage, resolved, forward);
                    contextful_search_scan(storage, &mut nav, &predicate)
                }
            } else {
                match ptr.find_enclosing_stmt_and_brane(storage) {
                    Some((stmt_ref, brane_ref)) => {
                        if let Some(idx) = brane_ref.find_stmt_index(storage, stmt_ref) {
                            let len = storage.foolish_children(brane_ref).len();
                            if idx + 1 < len {
                                let mut nav = BraneNavigator::new(storage, brane_ref, true);
                                nav.set_range(idx + 1, len - 1);
                                contextful_search_scan(storage, &mut nav, &predicate)
                            } else {
                                ScanOutcome::Miss
                            }
                        } else {
                            ScanOutcome::Miss
                        }
                    }
                    None => ScanOutcome::Miss,
                }
            };
            match scan_outcome {
                ScanOutcome::Found(stmt) => {
                    handle_found(storage, ptr, stmt, has_ancestral_sfm);
                }
                ScanOutcome::NkStop => {
                    storage.with_mut(ptr, |fir| fir.set_nyes(Nyes::Nk));
                }
                ScanOutcome::Pending(stmt) => settle_waiting_on_candidate(storage, ptr, stmt),
                ScanOutcome::Miss => {
                    let settle = if anchored { Nyes::Nk } else { Nyes::Econstanic };
                    storage.with_mut(ptr, |fir| fir.set_nyes(settle));
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod sift_tests {
    //! `sift_holds_unresolved_relative_index` over a body whose nodes are SHARED (a node reachable along
    //! many paths, as the nodes a search to reference holds are).
    use super::*;
    use crate::identifier::Identifier;

    /// A statement whose body is a ladder of `rungs` pairs of operators, every operator holding BOTH
    /// operators of the next pair as children, so that the body has `2 * rungs + 1` nodes but
    /// `2^rungs` paths from the top. The ladder ends in `end`.
    fn ladder_statement(rungs: usize, end: FirSpec) -> (FVMStorage, FirPointer) {
        let op = || FirSpec::Operator { op: "+".to_owned() };
        let mut storage = FVMStorage::new();
        let stmt = storage.make_root(FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"),
            line_number: 0,
        });
        let top = stmt.create_child(&mut storage, op());
        let mut level = vec![top];
        for _ in 0..rungs {
            let next = vec![
                storage.make_orphan_child(level[0], op()),
                storage.make_orphan_child(level[0], op()),
            ];
            // `make_orphan_child` records the parent only; the children lists are filled here, each
            // operator of this level holding both operators of the next.
            for &node in &level {
                for &child in &next {
                    storage.attach_shared_foolish_child(node, child);
                }
            }
            level = next;
        }
        let leaf = storage.make_orphan_child(level[0], end);
        for &node in &level {
            storage.attach_shared_foolish_child(node, leaf);
        }
        (storage, stmt)
    }

    fn unresolved_relative_index() -> FirSpec {
        FirSpec::Index {
            offset: -1,
            anchored: false,
            contexted: false,
            by_ref: false,
            edge: false,
        }
    }

    #[test]
    fn a_body_without_an_unresolved_relative_index_holds_none() {
        let (storage, stmt) = ladder_statement(12, FirSpec::IndepInt { value: 1 });
        assert!(!sift_holds_unresolved_relative_index(&storage, stmt));
    }

    #[test]
    fn an_unresolved_relative_index_at_the_foot_of_shared_nodes_is_found() {
        let (storage, stmt) = ladder_statement(12, unresolved_relative_index());
        assert!(sift_holds_unresolved_relative_index(&storage, stmt));
    }

    #[test]
    fn an_anchored_index_is_not_a_relative_one() {
        let anchored = FirSpec::Index {
            offset: -1,
            anchored: true,
            contexted: false,
            by_ref: false,
            edge: false,
        };
        let (storage, stmt) = ladder_statement(12, anchored);
        assert!(!sift_holds_unresolved_relative_index(&storage, stmt));
    }

    #[test]
    fn a_nested_brane_is_not_entered() {
        let brane = || FirSpec::Brane {
            characterizations: Default::default(),
        };
        let (mut storage, stmt) = ladder_statement(2, FirSpec::IndepInt { value: 1 });
        let top = storage.foolish_children(stmt)[0];
        // The control: the index held directly by the body is found.
        top.create_child(&mut storage, unresolved_relative_index());
        assert!(sift_holds_unresolved_relative_index(&storage, stmt));

        // The same index under a nested brane (which counts its own lines) is not.
        let (mut storage, stmt) = ladder_statement(2, FirSpec::IndepInt { value: 1 });
        let top = storage.foolish_children(stmt)[0];
        let nested = top.create_child(&mut storage, brane());
        nested.create_child(&mut storage, unresolved_relative_index());
        assert!(!sift_holds_unresolved_relative_index(&storage, stmt));
    }

    /// An index that has found something is not waiting for an argument; nor is one settled NK.
    #[test]
    fn a_resolved_or_nk_relative_index_is_not_unresolved() {
        let (mut storage, stmt) = ladder_statement(2, FirSpec::IndepInt { value: 1 });
        let top = storage.foolish_children(stmt)[0];
        let index = top.create_child(&mut storage, unresolved_relative_index());
        assert!(sift_holds_unresolved_relative_index(&storage, stmt));
        let result = storage.make_orphan_child(index, FirSpec::IndepInt { value: 7 });
        storage.get_mut(index).push_ubc_child(result, Nyes::Constant);
        assert!(!sift_holds_unresolved_relative_index(&storage, stmt));

        let (mut storage, stmt) = ladder_statement(2, FirSpec::IndepInt { value: 1 });
        let top = storage.foolish_children(stmt)[0];
        let index = top.create_child(&mut storage, unresolved_relative_index());
        storage.with_mut(index, |fir| fir.set_nyes(Nyes::Nk));
        assert!(!sift_holds_unresolved_relative_index(&storage, stmt));
    }

    /// The visited marks are reused between walks: a second walk over a different arena, and a repeat
    /// walk over the same one, answer as the first did.
    #[test]
    fn repeated_walks_over_different_arenas_agree() {
        for _ in 0..3 {
            let (a, sa) = ladder_statement(5, unresolved_relative_index());
            let (b, sb) = ladder_statement(30, FirSpec::IndepInt { value: 1 });
            assert!(sift_holds_unresolved_relative_index(&a, sa));
            assert!(!sift_holds_unresolved_relative_index(&b, sb));
            assert!(sift_holds_unresolved_relative_index(&a, sa));
        }
    }

    /// Two hundred rungs are 2^200 paths: a walk that follows every path never returns, a walk that
    /// visits each node once does so at once.
    #[test]
    fn a_deeply_shared_body_is_walked_in_time_proportional_to_its_nodes() {
        let (storage, stmt) = ladder_statement(200, FirSpec::IndepInt { value: 1 });
        assert!(!sift_holds_unresolved_relative_index(&storage, stmt));
        let (storage, stmt) = ladder_statement(200, unresolved_relative_index());
        assert!(sift_holds_unresolved_relative_index(&storage, stmt));
    }
}
