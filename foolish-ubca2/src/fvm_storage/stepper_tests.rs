//! Tests for the resumable stepper (`stepper.rs`) — async-FVM study stage S1.
//!
//! The strongest check on the path is not in this file: in a debug build every step of every other test
//! in the crate is also compared against the reference root descent (the SHADOW CHECK, `stepper.rs`), so a
//! divergence anywhere in the suite panics. These tests pin the properties the shadow check cannot see:
//! step-count parity, the depth the reference cannot pass, stale-path rebuilding, the budget, the counters.

use super::*;

/// The count-down program of the async-FVM study (`docs/todo/async-fvm/probes/down.tpl`): one call per
/// level, five levels of path depth per call.
fn count_down(n: u32) -> String {
    format!(
        "{{ rows = {{key = 'True; value = 0; key = 'False; value = ({{n = n - 1}} down)$}}; \
         down = {{r = @rows~key=({{n, 0, 'eq}}$)&#1}}; got = ({{n = {n}}} down)$; }}"
    )
}

fn compose(source: &str) -> (FVMStorage, FirPointer) {
    let mut storage = FVMStorage::new();
    let roots = compose_program_with_system(&mut storage, source).expect("source compiles");
    (storage, roots[0])
}

/// Steps `root` with the chosen stepper until it is constanic; the step count, or `None` when `limit`
/// steps did not suffice.
fn steps_to_constanic(
    storage: &mut FVMStorage,
    root: FirPointer,
    limit: usize,
    step: fn(FirPointer, &mut FVMStorage) -> FirPointer,
) -> Option<usize> {
    for taken in 1..=limit {
        step(root, storage);
        if storage.get_nyes(root).is_constanic() {
            return Some(taken);
        }
    }
    None
}

fn step_path(root: FirPointer, storage: &mut FVMStorage) -> FirPointer {
    root.step(storage)
}

fn step_old(root: FirPointer, storage: &mut FVMStorage) -> FirPointer {
    root.step_reference(storage)
}

/// Programs that finish within the reference stepper's depth cap, exercising pops, searches, operators,
/// concatenation, a call, and a halt.
const SMALL_PROGRAMS: &[&str] = &[
    "{a = 1 + 2;}",
    "{a = 1; b = a + 1; c = b * a;}",
    "{a = {x = 1; y = x + 1;}; b = a.y;}",
    "{a = 10 / 0; b = 2;}",
    "{f = {r = n + 1}; got = ({n = 4} f)$;}",
    "{'k = 1; 'k = 2; z = 3;}",
    "{a = {p = 1;}{q = 2;}; b = a.q;}",
    "{a = 0; b = a&#1; c = 7;}",
];

/// Step-count parity (design-iteration-1 §D3 A: "one old step <=> one new step"): the path settles every
/// program in exactly as many steps as the reference descent, and the arena grows identically.
#[test]
fn path_and_reference_take_the_same_number_of_steps() {
    for source in SMALL_PROGRAMS {
        let (mut by_path, root_path) = compose(source);
        let (mut by_descent, root_descent) = compose(source);
        let new = steps_to_constanic(&mut by_path, root_path, 3_000, step_path);
        let old = steps_to_constanic(&mut by_descent, root_descent, 3_000, step_old);
        assert_eq!(new, old, "step counts differ for {source}");
        assert!(old.is_some(), "{source} should settle within the budget");
        assert_eq!(
            by_path.slot_count(),
            by_descent.slot_count(),
            "arena sizes differ for {source}"
        );
    }
}

/// Every step must leave the root in the same NYES under both steppers, not merely the last.
#[test]
fn path_and_reference_agree_after_every_step() {
    for source in SMALL_PROGRAMS {
        let (mut by_path, root_path) = compose(source);
        let (mut by_descent, root_descent) = compose(source);
        for step in 0..400 {
            root_path.step(&mut by_path);
            root_descent.step_reference(&mut by_descent);
            assert_eq!(
                by_path.get_nyes(root_path),
                by_descent.get_nyes(root_descent),
                "root NYES differs after step {step} of {source}"
            );
            assert_eq!(
                by_path.slot_count(),
                by_descent.slot_count(),
                "slots differ at step {step}"
            );
        }
    }
}

/// The point of the stage: a recursion whose path is deeper than the reference's cap of 100 finishes under
/// the path and stalls under the reference.
#[test]
fn path_passes_the_depth_the_reference_cannot() {
    let source = count_down(24);
    let (mut by_path, root_path) = compose(&source);
    let (mut by_descent, root_descent) = compose(&source);
    assert!(
        steps_to_constanic(&mut by_path, root_path, 9_000, step_path).is_some(),
        "the resumable path must finish a 24-deep recursion"
    );
    assert!(
        steps_to_constanic(&mut by_descent, root_descent, 9_000, step_old).is_none(),
        "the reference descent stops acting beyond MAX_DEPTH"
    );
    assert!(
        by_path.step_stats().max_path_depth > 100,
        "the run must actually have gone deeper than the old cap: {:?}",
        by_path.step_stats()
    );
}

/// A unit test may mutate the arena between steps and step a node other than the root. The stored path must
/// then be rebuilt, not trusted: the result matches an arena that never had a path at all.
#[test]
fn a_mutation_between_steps_makes_the_stored_path_rebuild() {
    let source = "{a = 1 + 2; b = a + 1; c = b * 3;}";
    let (mut by_path, root_path) = compose(source);
    let (mut by_descent, root_descent) = compose(source);
    for _ in 0..6 {
        root_path.step(&mut by_path);
        root_descent.step_reference(&mut by_descent);
    }
    let rebuilds_before = by_path.step_stats().rebuilds;
    // The same outside mutation on both: drop the root's queued task (its front statement is settled or
    // in flight; either way the queue changes shape under the stored path).
    by_path.with_mut(root_path, |fir| fir.pop_front_task());
    by_descent.with_mut(root_descent, |fir| fir.pop_front_task());
    for step in 0..60 {
        root_path.step(&mut by_path);
        root_descent.step_reference(&mut by_descent);
        assert_eq!(
            by_path.get_nyes(root_path),
            by_descent.get_nyes(root_descent),
            "diverged at step {step} after the mutation"
        );
    }
    assert!(
        by_path.step_stats().rebuilds > rebuilds_before,
        "an outside mutation must force a rebuild of the stored path"
    );
}

/// Stepping a non-root node and then the root alternates the stored root; each switch rebuilds, and the
/// outcome still matches the reference.
#[test]
fn stepping_a_non_root_node_then_the_root_matches_the_reference() {
    let source = "{a = 1 + 2; b = a + 1;}";
    let (mut by_path, root_path) = compose(source);
    let (mut by_descent, root_descent) = compose(source);
    let stmt_path = FirCursor::new(root_path, &by_path).foolish_children()[0];
    let stmt_descent = FirCursor::new(root_descent, &by_descent).foolish_children()[0];
    for _ in 0..4 {
        stmt_path.step(&mut by_path);
        stmt_descent.step_reference(&mut by_descent);
        root_path.step(&mut by_path);
        root_descent.step_reference(&mut by_descent);
        assert_eq!(by_path.get_nyes(root_path), by_descent.get_nyes(root_descent));
        assert_eq!(by_path.get_nyes(stmt_path), by_descent.get_nyes(stmt_descent));
    }
}

/// The step budget is configurable; the default stays 10_000, because the printed banner (`within the limit
/// of 9999 steps`) is part of checked output.
#[test]
fn step_budget_is_configurable_and_the_default_is_unchanged() {
    assert_eq!(stepping::DEFAULT_MAX_STEPS, 10_000);
    let (mut storage, root) = compose("{a = 1 + 2; b = a + 1;}");
    let err =
        stepping::step_to_constanic_with_budget(&mut storage, root, 5).expect_err("5 steps cannot do it");
    assert_eq!(
        err, "Iteration exceeded 4",
        "the banner counts from the budget: budget - 1"
    );
    let (mut storage, root) = compose("{a = 1 + 2; b = a + 1;}");
    stepping::step_to_constanic_with_budget(&mut storage, root, 3_000).expect("3000 steps suffice");
}

/// The counters: one step per `step`, and a sane relation between them.
#[test]
fn counters_count_steps_visits_and_rebuilds() {
    let (mut storage, root) = compose("{a = 1 + 2;}");
    let taken = steps_to_constanic(&mut storage, root, 500, step_path).expect("settles");
    let stats = storage.step_stats();
    assert_eq!(stats.steps, taken as u64);
    assert_eq!(
        stats.rebuilds, 1,
        "one rebuild: the first step's, nothing disturbed the path after"
    );
    assert!(
        stats.max_path_depth >= 2,
        "a brane, a statement and an operator: {stats:?}"
    );
    assert!(storage.slot_count() > 0);
    if cfg!(debug_assertions) && std::env::var_os("FOOLISH_SHADOW").is_none() {
        assert_eq!(
            stats.shadow_compared, stats.steps,
            "a debug build compares every step (this program is far shallower than the reference cap): {stats:?}"
        );
    }
}

/// The reference stepper counts its own root-descent visits; the path never walks from the root again.
#[test]
fn reference_counts_root_descent_visits() {
    let (mut storage, root) = compose("{a = 1 + 2;}");
    let taken = steps_to_constanic(&mut storage, root, 500, step_old).expect("settles");
    let stats = storage.step_stats();
    assert!(
        stats.descent_visits >= taken as u64,
        "at least the root per step: {stats:?}"
    );
}
