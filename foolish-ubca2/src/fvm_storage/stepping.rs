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

use super::stepper::HOT;
use super::{FVMStorage, FirCursor, FirPointer};

/// The default step budget: what `FOOLISH_MAX_STEPS` and `--max-steps` override. The step budget is not part
/// of the language and its number is not printed (see [`STEP_BUDGET_ALARM`]), so a raised budget changes no
/// banner.
pub const DEFAULT_MAX_STEPS: usize = 10_000;

/// The alarm reason of a program that did not settle within the step budget. It carries no count: the
/// limit is a stepper setting, not part of the language, and its value is not printed (FOOP-37 §11, the
/// owner's ruling, 2026-12-29).
pub(crate) const STEP_BUDGET_ALARM: &str = "step budget exhausted";

/// The alarm reason of a program whose stored stepping path reached its depth cap
/// (`stepper::MAX_PATH_DEPTH`): the run ends at once, instead of every later step silently doing nothing
/// until the budget is spent. It carries no number, like [`STEP_BUDGET_ALARM`].
pub(crate) const NESTING_ALARM: &str = "evaluation nested too deeply";

/// Budget for `step_until*` (the debugger): not configurable, deliberately.
const MAX_STEPS: usize = DEFAULT_MAX_STEPS;

/// The step budget `step_to_constanic` uses: `FOOLISH_MAX_STEPS` when set to a number, else
/// [`DEFAULT_MAX_STEPS`]. An unparsable value is reported on stderr and ignored, never silently honoured.
#[must_use]
pub fn default_step_budget() -> usize {
    match std::env::var("FOOLISH_MAX_STEPS") {
        Ok(text) => text.trim().parse().unwrap_or_else(|_| {
            eprintln!("FOOLISH_MAX_STEPS={text:?} is not a number; using {DEFAULT_MAX_STEPS}");
            DEFAULT_MAX_STEPS
        }),
        Err(_) => DEFAULT_MAX_STEPS,
    }
}

/// Steps `ptr` up to [`default_step_budget`] times; see [`step_to_constanic_with_budget`].
pub fn step_to_constanic(storage: &mut FVMStorage, ptr: FirPointer) -> Result<(), String> {
    step_to_constanic_with_budget(storage, ptr, default_step_budget())
}

/// Steps `ptr` up to `budget` times, returning `Ok(())` once constanic, [`NESTING_ALARM`] as soon as the
/// stored path hits its depth cap, or [`STEP_BUDGET_ALARM`] if the budget is exhausted first. Caps total top-level iterations. With
/// `FOOLISH_STATS` set, the stepping counters are reported on stderr when the loop ends.
pub fn step_to_constanic_with_budget(
    storage: &mut FVMStorage,
    ptr: FirPointer,
    budget: usize,
) -> Result<(), String> {
    let mut outcome = None;
    for _ in 0..budget {
        ptr.step(storage);
        if storage.get_nyes(ptr).is_constanic() {
            outcome = Some(Ok(()));
            break;
        }
        if storage.path_cap_hit() {
            outcome = Some(Err(NESTING_ALARM.to_string()));
            break;
        }
    }
    report_stats_if_asked(storage);
    if let Some(done) = outcome {
        return done;
    }
    if !storage.get_nyes(ptr).is_constanic() {
        return Err(STEP_BUDGET_ALARM.to_string());
    }
    Ok(())
}

/// `FOOLISH_STATS=1`: one `STATS` line on stderr per stepping loop (async-FVM study S0).
fn report_stats_if_asked(storage: &FVMStorage) {
    if std::env::var_os("FOOLISH_STATS").is_none() {
        return;
    }
    let s = storage.step_stats();
    let load = |counter: &std::sync::atomic::AtomicU64| counter.load(std::sync::atomic::Ordering::Relaxed);
    eprintln!(
        "STATS steps={} slots={} max_path_depth={} descent_visits={} path_pushes={} rebuilds={} \
         shadow_compared={} shadow_skipped={} pattern_matches={} regex_compiles={} regex_ms={} \
         climb_branes={} copied_nodes={} chain_bumps={}",
        s.steps,
        storage.slot_count(),
        s.max_path_depth,
        s.descent_visits,
        s.path_pushes,
        s.rebuilds,
        s.shadow_compared,
        s.shadow_skipped,
        load(&HOT.pattern_matches),
        load(&HOT.regex_compiles),
        load(&HOT.regex_nanos) / 1_000_000,
        load(&HOT.climb_branes),
        load(&HOT.copied_nodes),
        s.chain_bumps
    );
    let class = |i: usize| (load(&HOT.climb_by_class[i][0]), load(&HOT.climb_by_class[i][1]));
    let (null, found, missed) = (class(0), class(1), class(2));
    eprintln!(
        "CLIMB null_searches={} null_iters={} found_searches={} found_iters={} miss_searches={} miss_iters={} direct={} memo_entries={}",
        null.0,
        null.1,
        found.0,
        found.1,
        missed.0,
        missed.1,
        load(&HOT.climb_direct),
        storage.climb_memo_entries()
    );
    if std::env::var("FOOLISH_STATS").is_ok_and(|v| v == "memo") {
        let m = |i: usize| load(&HOT.climb_memo[i]);
        eprintln!(
            "MEMO levels={} would_skip={} of_which_brane_constanic={} of_which_list_unchanged={}",
            m(0),
            m(1),
            m(2),
            m(3)
        );
    }
    for (kind, (acts, nanos)) in storage.act_profile() {
        eprintln!("ACTS {kind} acts={acts} ms={}", nanos / 1_000_000);
    }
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
