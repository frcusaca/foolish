//! The resumable stepper — async-FVM study stage S1 (`docs/todo/async-fvm/design-iteration-1.md` §D3 A, §D5).
//!
//! # What it replaces
//!
//! `FirPointer::step_reference` (the original `step_inner`) walks the front-task chain from the ROOT down to
//! the deepest pre-constanic node on EVERY step, performs one action there, and returns. The walk costs
//! O(depth) per step and is native recursion, which is why it carries a depth cap (`MAX_DEPTH = 100`).
//!
//! This module keeps the walk's result between steps instead: a [`StepPath`], the nodes from the root to the
//! node whose turn it is, each with the [`ArenaScope`] it is stepped under. A step resumes at the top.
//!
//! # What one step is (unchanged)
//!
//! Exactly one of {halt, pop a constanic front task, act at the first node with no front task}; or nothing
//! when the path is deeper than [`MAX_PATH_DEPTH`]. Popping a finished child is a WHOLE step — it is NOT
//! folded into the child's own step (design-iteration-1 F3) — so step counts equal the reference's exactly.
//!
//! # Why the stored path stays correct
//!
//! Between two steps the reference walk revisits `path[0..k]` and finds each node's front task unchanged,
//! except in three ways, all handled here:
//!
//! 1. **The acted-on node finished** (it is constanic now): its parent's next step pops it, so the path is
//!    unwound by one (or more) levels first.
//! 2. **A halt cause appeared** (`FVMStorage::set_unsteppable_cause` — the single writer — logs the brane).
//!    The reference checks causes top-down at every level, so the outermost node holding one wins; when the
//!    log is non-empty the stored path is re-walked top-down for it. A cause on a node that is not on the
//!    path yet (a copy, a freshly built `ConcatHelper`) is caught when the node is pushed.
//! 3. **Someone else touched the arena** (a unit test mutating a node, stepping a non-root node):
//!    `FVMStorage::epoch` moved, or the root differs, so the path is rebuilt by an iterative descent.
//!
//! # The shadow check
//!
//! Before each step the reference descent is recomputed (read-only) and the path's selection is asserted
//! identical: same node, same action, same scope, same depth. It is on in debug builds (hence in the whole
//! test suite) and can be forced either way with `FOOLISH_SHADOW=1` / `FOOLISH_SHADOW=0`. A step the
//! reference would not take at all (deeper than its cap) is skipped — that is the behaviour this stage
//! exists to change. Counts of compared and skipped steps go to the file named by `FOOLISH_SHADOW_LOG`.

use std::sync::OnceLock;

use super::{ArenaScope, FVMStorage, FirCursor, FirPointer, FirSpec, fir_op_step, halt_if_unsteppable};

/// Safety bound for the NEW path only. The reference's cap of 100 existed because its walk was native
/// recursion; the path is a `Vec`, so the bound is just a runaway guard (about 100 MB of path at the limit).
pub(crate) const MAX_PATH_DEPTH: usize = 1_000_000;

#[cfg(test)]
thread_local! {
    /// A lower cap for the storages this thread makes (tests only: the real cap needs about 34 M steps).
    static TEST_PATH_CAP: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// The cap a new storage starts with: [`MAX_PATH_DEPTH`], or the test override.
pub(super) fn initial_path_depth_cap() -> usize {
    #[cfg(test)]
    if let Some(cap) = TEST_PATH_CAP.with(std::cell::Cell::get) {
        return cap;
    }
    MAX_PATH_DEPTH
}

/// Runs `body` with every storage it makes capped at `cap` path levels.
#[cfg(test)]
pub(crate) fn with_test_path_cap<R>(cap: usize, body: impl FnOnce() -> R) -> R {
    TEST_PATH_CAP.with(|c| c.set(Some(cap)));
    let out = body();
    TEST_PATH_CAP.with(|c| c.set(None));
    out
}

/// What a step does at the selected node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    /// `halt_if_unsteppable` (FOOP-86 §6.3).
    Halt,
    /// Pop a front task that is already constanic.
    Pop,
    /// `fir_op_step`: the node has no front task left.
    Act,
}

/// The node a step acts at, and what it does there. Both steppers produce one, so they can be compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Selection {
    node: FirPointer,
    action: Action,
    scope: ArenaScope,
    depth: usize,
}

/// Counters for the async-FVM study (stage S0). Plain integers bumped unconditionally — cheaper than a
/// flag test — and reported on stderr by `step_to_constanic_with_budget` when `FOOLISH_STATS` is set.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StepStats {
    /// Calls to `FirPointer::step` / `step_reference`.
    pub steps: u64,
    /// Deepest path (or reference descent) seen: the root is depth 0.
    pub max_path_depth: usize,
    /// Nodes visited by root descents: the reference stepper's walk, plus the shadow check's.
    pub descent_visits: u64,
    /// Nodes pushed onto the stored path (including by rebuilds): the resumable stepper's whole walking cost.
    pub path_pushes: u64,
    /// Times the stored path was thrown away and re-descended from the root.
    pub rebuilds: u64,
    /// Steps whose path selection was compared with the reference descent, and found identical.
    pub shadow_compared: u64,
    /// Steps the shadow check skipped because the reference would have done nothing (depth cap).
    pub shadow_skipped: u64,
    /// Writes to a frozen slot, each of which retired the value chain's shortcuts (`value-chain-proof.md`).
    pub chain_bumps: u64,
}

/// Counters for the hot spots the resumable stepper leaves behind (study stage S0, `design-iteration-1.md`
/// §D5/X1). Process-wide atomics because the code they sit in (`matches_pattern`, the ancestral climb, the
/// copy) has no `&mut FVMStorage` to hang them on; `Relaxed` increments cost a nanosecond.
#[derive(Debug, Default)]
pub struct HotCounters {
    /// Calls to `matches_pattern` (one per candidate statement a name scan examines).
    pub pattern_matches: std::sync::atomic::AtomicU64,
    /// `Regex::new` calls inside `matches_pattern` (the candidate's name was not identical to the pattern).
    pub regex_compiles: std::sync::atomic::AtomicU64,
    /// Nanoseconds spent compiling and running those regexes.
    pub regex_nanos: std::sync::atomic::AtomicU64,
    /// Iterations of the ancestral climb (`ab_search_by_pattern`): branes visited, one per ancestor level.
    pub climb_branes: std::sync::atomic::AtomicU64,
    /// Nodes copied (`revive_at` + `revive_as_written` invocations).
    pub copied_nodes: std::sync::atomic::AtomicU64,
    /// `FOOLISH_STATS=memo` only: what a memo of ancestral misses keyed by (brane, pattern) would have
    /// done. `[levels scanned, levels the memo would skip, ... of those, brane constanic, ... of those,
    /// statement list unchanged since the miss]`.
    pub climb_memo: [std::sync::atomic::AtomicU64; 4],
    /// Climbs answered by the direct path (`climb.rs`) without walking.
    pub climb_direct: std::sync::atomic::AtomicU64,
    /// Climb searches and climb iterations by class (see [`ClimbClass`]): `[searches, iterations]` each.
    pub climb_by_class: [[std::sync::atomic::AtomicU64; 2]; 3],
}

/// What an ancestral climb was looking for, and how it ended (climb-cost study).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClimbClass {
    /// The name is null-characterized (begins with an apostrophe: `'True`, `'eq`, ...).
    NullCharacterized,
    /// Any other name, found in some ancestor.
    FoundInAncestor,
    /// Any other name, found nowhere (the search settles ECONSTANIC).
    Missed,
}

impl ClimbClass {
    /// The class of a climb for `pattern` that ended in `found` (or a miss).
    pub(crate) fn of(pattern: &str, found: bool) -> Self {
        let name = super::search_engine::plain_name(pattern).unwrap_or(pattern);
        if name.starts_with('\'') {
            Self::NullCharacterized
        } else if found {
            Self::FoundInAncestor
        } else {
            Self::Missed
        }
    }
}

/// The process-wide [`HotCounters`].
pub static HOT: HotCounters = HotCounters {
    pattern_matches: std::sync::atomic::AtomicU64::new(0),
    regex_compiles: std::sync::atomic::AtomicU64::new(0),
    regex_nanos: std::sync::atomic::AtomicU64::new(0),
    climb_branes: std::sync::atomic::AtomicU64::new(0),
    copied_nodes: std::sync::atomic::AtomicU64::new(0),
    climb_memo: [const { std::sync::atomic::AtomicU64::new(0) }; 4],
    climb_direct: std::sync::atomic::AtomicU64::new(0),
    climb_by_class: [const { [const { std::sync::atomic::AtomicU64::new(0) }; 2] }; 3],
};

/// Records one finished climb of `iterations` branes in its class.
pub(crate) fn record_climb(class: ClimbClass, iterations: u64) {
    let [searches, iters] = &HOT.climb_by_class[class as usize];
    bump(searches, 1);
    bump(iters, iterations);
}

/// Adds `by` to a hot counter.
pub(crate) fn bump(counter: &std::sync::atomic::AtomicU64, by: u64) {
    counter.fetch_add(by, std::sync::atomic::Ordering::Relaxed);
}

/// One level of the path: a node and the scope it is stepped under.
#[derive(Debug, Clone, Copy)]
struct Entry {
    ptr: FirPointer,
    scope: ArenaScope,
}

/// The stored path, owned by `FVMStorage` (see the module doc).
#[derive(Debug, Default)]
pub(crate) struct StepPath {
    root: Option<FirPointer>,
    /// `FVMStorage::epoch` as this path last left it. A different value means someone else mutated.
    epoch: u64,
    entries: Vec<Entry>,
}

/// Which stepper `FirPointer::step` runs. `FOOLISH_STEPPER=reference` selects the original root descent, for
/// measuring before-and-after; anything else, or nothing, selects the resumable path.
fn use_reference_stepper() -> bool {
    static MODE: OnceLock<bool> = OnceLock::new();
    *MODE.get_or_init(|| std::env::var("FOOLISH_STEPPER").is_ok_and(|v| v == "reference"))
}

/// Whether to run the shadow check: `FOOLISH_SHADOW=1|0` forces it, otherwise it follows `debug_assertions`.
pub(super) fn shadow_enabled() -> bool {
    static MODE: OnceLock<bool> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("FOOLISH_SHADOW").as_deref() {
        Ok("1") => true,
        Ok("0") => false,
        _ => cfg!(debug_assertions),
    })
}

/// The reference descent's depth cap. `MAX_DEPTH` (100) unless `FOOLISH_MAX_DEPTH` overrides it — a
/// measurement aid only (raising it needs `ulimit -s unlimited`: the reference is native recursion).
pub(super) fn reference_depth_cap() -> usize {
    static CAP: OnceLock<usize> = OnceLock::new();
    *CAP.get_or_init(|| {
        std::env::var("FOOLISH_MAX_DEPTH")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(super::MAX_DEPTH)
    })
}

/// The scope a child is stepped under, given its parent's scope. The ONE definition, used by the reference
/// recursion, the shadow descent and the path alike, so the three cannot drift apart.
pub(super) fn child_scope(
    storage: &FVMStorage,
    parent: FirPointer,
    front: FirPointer,
    scope: ArenaScope,
) -> ArenaScope {
    let mut child = scope;
    // A UFM steps its written content under the scope it was itself given; only the copy it made is stepped
    // under `under_ufm`, where an enclosing SF no longer keeps state.
    if matches!(storage.get(parent), FirSpec::UnstayFoolish)
        && storage.foolish_children(parent).first() != Some(&front)
    {
        child.under_ufm = true;
        child.has_ancestral_sfm = false;
    }
    if matches!(storage.get(parent), FirSpec::StayFoolish) && !child.under_ufm {
        child.has_ancestral_sfm = true;
    }
    if matches!(storage.get(parent), FirSpec::StayFullyFoolish) {
        child.under_sff = true;
    }
    if matches!(storage.get(parent), FirSpec::Statement { .. }) {
        child.current_statement = Some(parent);
    }
    if FirCursor::new(parent, storage).is_brane_like() {
        child.current_brane = Some(parent);
    }
    child
}

/// What the ORIGINAL root descent would select, computed without acting — iteratively and read-only. Mirrors
/// `step_reference`'s recursion line for line. `None` when the descent runs past `cap` (it would do nothing).
/// The second value is the number of nodes visited.
fn select_by_descent(storage: &FVMStorage, root: FirPointer, cap: usize) -> (Option<Selection>, u64) {
    let mut ptr = root;
    let mut scope = ArenaScope::default();
    let mut depth = 0;
    let mut visits = 0;
    loop {
        visits += 1;
        if depth > cap {
            return (None, visits);
        }
        let selected = |action| Selection {
            node: ptr,
            action,
            scope,
            depth,
        };
        if storage.unsteppable_cause(ptr).is_some() {
            return (Some(selected(Action::Halt)), visits);
        }
        match FirCursor::new(ptr, storage).front_task() {
            None => return (Some(selected(Action::Act)), visits),
            Some(front) if storage.get_nyes(front).is_constanic() => {
                return (Some(selected(Action::Pop)), visits);
            }
            Some(front) => {
                scope = child_scope(storage, ptr, front, scope);
                ptr = front;
                depth += 1;
            }
        }
    }
}

/// Re-walks the stored path top-down exactly as the reference descent would, looking only for a halt:
/// the first node holding a cause, stopping where the descent would stop (a constanic next level is popped
/// by its parent, never reached). Returns the path index to halt at.
fn halt_on_stored_path(storage: &FVMStorage, entries: &[Entry]) -> Option<usize> {
    for (i, entry) in entries.iter().enumerate() {
        if storage.unsteppable_cause(entry.ptr).is_some() {
            return Some(i);
        }
        if entries
            .get(i + 1)
            .is_some_and(|next| storage.get_nyes(next.ptr).is_constanic())
        {
            return None;
        }
    }
    None
}

/// Finds the node this step acts at, repairing the stored path first. `None`: the path is deeper than
/// `MAX_PATH_DEPTH`, so nothing happens.
fn resolve(path: &mut StepPath, storage: &mut FVMStorage, rebuilt: bool) -> Option<Selection> {
    let selection = |path: &StepPath, action: Action| {
        let top = path.entries.last()?;
        Some(Selection {
            node: top.ptr,
            action,
            scope: top.scope,
            depth: path.entries.len() - 1,
        })
    };
    // (2) A cause recorded since the last step may sit anywhere on the path, and the outermost wins.
    // A rebuilt path is just the root, which has not been checked yet.
    if rebuilt && storage.unsteppable_cause(path.root?).is_some() {
        storage.cause_log.clear();
        return selection(path, Action::Halt);
    }
    if !storage.cause_log.is_empty() {
        storage.cause_log.clear();
        if let Some(index) = halt_on_stored_path(storage, &path.entries) {
            path.entries.truncate(index + 1);
            return selection(path, Action::Halt);
        }
    }
    // (1) A finished top is popped as a task by its parent, which is the next level up.
    while path.entries.len() > 1
        && path
            .entries
            .last()
            .is_some_and(|top| storage.get_nyes(top.ptr).is_constanic())
    {
        path.entries.pop();
    }
    loop {
        let top = *path.entries.last()?;
        match FirCursor::new(top.ptr, storage).front_task() {
            None => return selection(path, Action::Act),
            Some(front) if storage.get_nyes(front).is_constanic() => return selection(path, Action::Pop),
            Some(front) => {
                if path.entries.len() > storage.path_depth_cap {
                    storage.path_cap_hit = true;
                    return None;
                }
                let scope = child_scope(storage, top.ptr, front, top.scope);
                path.entries.push(Entry { ptr: front, scope });
                storage.stats.path_pushes += 1;
                storage.stats.max_path_depth = storage.stats.max_path_depth.max(path.entries.len() - 1);
                if storage.unsteppable_cause(front).is_some() {
                    return selection(path, Action::Halt);
                }
            }
        }
    }
}

/// Per-thread tally of shadow comparisons, appended to `FOOLISH_SHADOW_LOG` when the thread ends. This is
/// how "how many steps did the suite compare" is answered across the many threads of a test run.
struct ShadowTally {
    compared: u64,
    skipped: u64,
}

impl Drop for ShadowTally {
    fn drop(&mut self) {
        use std::io::Write;
        if self.compared + self.skipped == 0 {
            return;
        }
        if let Some(log) = std::env::var_os("FOOLISH_SHADOW_LOG")
            && let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log)
        {
            // Best-effort diagnostics: a failed append loses a count, never an evaluation. One `write_all`
            // of a whole line, so concurrent test threads cannot interleave within a line.
            let _ = file.write_all(format!("{} {}\n", self.compared, self.skipped).as_bytes());
        }
    }
}

thread_local! {
    static TALLY: std::cell::RefCell<ShadowTally> =
        const { std::cell::RefCell::new(ShadowTally { compared: 0, skipped: 0 }) };
}

/// Asserts the path's selection equals the reference descent's, or records that the reference would not act.
fn shadow_check(storage: &mut FVMStorage, root: FirPointer, chosen: Option<Selection>) {
    let (reference, visits) = select_by_descent(storage, root, reference_depth_cap());
    storage.stats.descent_visits += visits;
    match (reference, chosen) {
        (None, _) => {
            storage.stats.shadow_skipped += 1;
            TALLY.with(|t| t.borrow_mut().skipped += 1);
        }
        (Some(old), Some(new)) if old == new => {
            storage.stats.shadow_compared += 1;
            TALLY.with(|t| t.borrow_mut().compared += 1);
        }
        (old, new) => panic!(
            "resumable stepper diverged from the reference descent (async-FVM S1 shadow check):\n  \
             reference selects {old:?}\n  path selects      {new:?}"
        ),
    }
}

/// `FOOLISH_STATS=acts`: also time every act, grouped by the acting node's kind (study stage S0).
fn profile_acts_enabled() -> bool {
    static MODE: OnceLock<bool> = OnceLock::new();
    *MODE.get_or_init(|| std::env::var("FOOLISH_STATS").is_ok_and(|v| v == "acts"))
}

/// The kind of the node about to act: the variant name, from its `Debug` text (profiling only).
fn act_kind(storage: &FVMStorage, node: FirPointer) -> String {
    let text = format!("{:?}", storage.get(node));
    text.split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or("")
        .to_owned()
}

/// One step by the resumable path. See the module doc.
pub(super) fn step(root: FirPointer, storage: &mut FVMStorage) {
    if use_reference_stepper() {
        step_reference(root, storage);
        return;
    }
    storage.stats.steps += 1;
    let mut path = std::mem::take(&mut storage.step_path);
    // (3) The path is trusted only for the same root and an untouched arena.
    let rebuilt = path.root != Some(root) || path.epoch != storage.epoch || path.entries.is_empty();
    if rebuilt {
        storage.stats.rebuilds += 1;
        path.entries.clear();
        path.entries.push(Entry {
            ptr: root,
            scope: ArenaScope::default(),
        });
        path.root = Some(root);
        storage.stats.path_pushes += 1;
    }
    let chosen = resolve(&mut path, storage, rebuilt);
    if shadow_enabled() {
        shadow_check(storage, root, chosen);
    }
    if let Some(selected) = chosen {
        match selected.action {
            Action::Halt => {
                halt_if_unsteppable(selected.node, storage);
            }
            Action::Pop => storage.with_mut(selected.node, |fir| fir.pop_front_task()),
            Action::Act => {
                if profile_acts_enabled() {
                    let kind = act_kind(storage, selected.node);
                    let started = std::time::Instant::now();
                    fir_op_step(selected.node, storage, selected.scope);
                    let nanos = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
                    let entry = storage.stats_by_kind.entry(kind).or_insert((0, 0));
                    entry.0 += 1;
                    entry.1 += nanos;
                } else {
                    fir_op_step(selected.node, storage, selected.scope);
                }
            }
        }
    }
    path.epoch = storage.epoch;
    storage.step_path = path;
}

/// One step by the original root descent, counting what it visits. The depth cap is `reference_depth_cap()`.
pub(super) fn step_reference(root: FirPointer, storage: &mut FVMStorage) {
    storage.stats.steps += 1;
    super::step_inner(root, storage, ArenaScope::default(), 0);
}
