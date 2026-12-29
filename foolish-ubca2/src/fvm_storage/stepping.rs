//! The stepping loop (`step_to_constanic`) and the `step_until*` breakpoints.
//!
//! # This module is the project's Foolish debugger
//!
//! `step_until`, `step_until_line_number` and `step_until_statement_name` are the FVM
//! debugger — the entry points the `foolish-debugging` skill is built on, and the primary way
//! FVM behaviour gets diagnosed in this project. They are a **deliberate public debugging
//! API** whose caller is a human or an agent, not `UbcaEvaluator::evaluate`: they have no
//! PRODUCTION caller *by design*, which is not the same as being unused. **Keep them in
//! working order.** A future reader who mistakes these for dead code is the specific failure
//! this paragraph exists to prevent. (`f8134ac5` retired the `expect(dead_code)` attributes
//! that used to say this out of band — making the functions genuine `pub` API is what makes
//! such an annotation unnecessary, and adding one back would be a regression.)
//!
//! `step_to_constanic` is the exception: it IS the production stepping loop, reached through
//! the `fvm_storage::step_to_constanic` re-export that `UbcaEvaluator::evaluate` drives.
//!
//! Why this is its own file despite its size: FOOP-96 §2 (the human's ruling, 2026-09-25).

use super::{FVMStorage, FirCursor, FirPointer};

/// Steps `ptr` up to `MAX_STEPS` times, returning `Ok(())` once constanic, or [`STEP_BUDGET_ALARM`] if the
/// step budget is exhausted first. Caps total top-level iterations — distinct
/// from `step_inner`'s `MAX_DEPTH`, which caps recursion depth within a single iteration.
const MAX_STEPS: usize = 10_000;

/// The alarm reason of a program that did not settle within the step budget. It carries no count: the
/// limit is a stepper setting, not part of the language, and its value is not printed (FOOP-37 §11, the
/// owner's ruling, 2026-12-29).
pub(crate) const STEP_BUDGET_ALARM: &str = "step budget exhausted";

pub fn step_to_constanic(storage: &mut FVMStorage, ptr: FirPointer) -> Result<(), String> {
    for _ in 0..MAX_STEPS {
        ptr.step(storage);
        if storage.get_nyes(ptr).is_constanic() {
            return Ok(());
        }
    }
    if !storage.get_nyes(ptr).is_constanic() {
        return Err(STEP_BUDGET_ALARM.to_string());
    }
    Ok(())
}

/// The UBCA debugger-breakpoint equivalent — steps until `matcher`
/// accepts the front task (or `None` when there is no front task),
/// returning the step count, or an error if the FVM settles first or
/// the step budget is exhausted.
///
/// The matcher takes `&FVMStorage` explicitly alongside
/// `Option<FirPointer>` (rather than a bare `Option<FirPointer>`)
/// because a `FirPointer` carries no data of its own — it must be
/// read through the arena to be inspected.
///
/// **Public API for users of the FVM** (the human, 2026-09-26: *"the debugging code should be
/// accessible by users of the fvm"*). This is developer-facing debugger tooling rather than
/// part of `evaluate`'s own path, so it has no caller INSIDE this crate — but it is `pub`
/// because downstream code driving the FVM needs it, and a `pub` item in a `pub mod` is API,
/// never dead code. It therefore needs no `expect(dead_code)`; an earlier
/// `pub(crate)` + `expect(dead_code)` pair was papering over the too-narrow visibility.
pub fn step_until(
    storage: &mut FVMStorage,
    ptr: FirPointer,
    mut matcher: impl FnMut(&FVMStorage, Option<FirPointer>) -> bool,
) -> Result<usize, String> {
    for step in 0..MAX_STEPS {
        let front = FirCursor::new(ptr, storage).front_task();
        if matcher(storage, front) {
            return Ok(step);
        }
        if storage.get_nyes(ptr).is_constanic() {
            return Err(format!(
                "FVM went constanic (nyes={:?}) before condition was met at step {step}",
                storage.get_nyes(ptr)
            ));
        }
        ptr.step(storage);
    }
    Err(format!(
        "Step limit ({MAX_STEPS}) reached before condition was met"
    ))
}

/// Public debugger API — see `step_until`'s doc comment.
pub fn step_until_line_number(
    storage: &mut FVMStorage,
    ptr: FirPointer,
    line: usize,
) -> Result<usize, String> {
    step_until(storage, ptr, |storage, front| {
        front
            .and_then(|f| FirCursor::new(f, storage).as_stmt_line_number())
            .is_some_and(|l| l == line)
    })
}

/// Public debugger API — see `step_until`'s doc comment.
pub fn step_until_statement_name(
    storage: &mut FVMStorage,
    ptr: FirPointer,
    name: &str,
) -> Result<usize, String> {
    step_until(storage, ptr, |storage, front| {
        front
            .and_then(|f| FirCursor::new(f, storage).as_stmt_identifier())
            .is_some_and(|id| id.searchable_name() == name)
    })
}
