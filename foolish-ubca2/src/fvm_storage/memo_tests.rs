//! Tests of the chain memo of the ancestral climb (`docs/todo/climb/memo-proof.md`).
//!
//! The memo is the climb's own function, evaluated once per (frame, name) and reused. What these tests pin
//! is the one thing that decides its soundness: **what the climb returns never depends on whether an
//! earlier climb ran.** Every answer of `ab_search_by_pattern` (memo on) is compared with `ab_climb` (the
//! walk, which never reads a memo), from every brane-like node, for every name, at every checkpoint of a
//! run, and after statements are appended to a frame that has already answered.

use super::*;
use crate::identifier::Identifier;

fn compose_unstepped(source: &str) -> (FVMStorage, FirPointer) {
    let mut storage = FVMStorage::new();
    let roots = compose_program_with_system(&mut storage, source).expect("source compiles");
    (storage, roots[0])
}

fn compose_stepped(source: &str) -> (FVMStorage, FirPointer) {
    let (mut storage, root) = compose_unstepped(source);
    let _ = stepping::step_to_constanic(&mut storage, root);
    (storage, root)
}

fn every_brane_like(storage: &FVMStorage) -> Vec<FirPointer> {
    (0..storage.slots.len())
        .map(|index| FirPointer {
            arena: storage.arena_id,
            index: index as u32,
            generation: 0,
        })
        .filter(|&n| FirCursor::new(n, storage).is_brane_like())
        .collect()
}

/// Every distinct statement name in the arena, plus names nothing defines.
fn names_in(storage: &FVMStorage) -> Vec<String> {
    let mut names: Vec<String> = (0..storage.slots.len())
        .filter_map(|index| {
            let ptr = FirPointer {
                arena: storage.arena_id,
                index: index as u32,
                generation: 0,
            };
            FirCursor::new(ptr, storage)
                .as_stmt_identifier()
                .map(|id| id.searchable_name().to_string())
        })
        .collect();
    names.extend(["nothing".to_string(), "'nothing".to_string(), "zz".to_string()]);
    names.sort();
    names.dedup();
    names
}

fn walk(storage: &FVMStorage, pattern: &str, start: FirPointer) -> Option<(FirPointer, Nyes)> {
    search_dispatch::ab_climb(storage, pattern, Some(start), &mut 0)
}

fn climb(storage: &FVMStorage, pattern: &str, start: FirPointer) -> Option<(FirPointer, Nyes)> {
    search_dispatch::ab_search_by_pattern(storage, pattern, Some(start))
}

/// Asks every (brane-like start, name) pair, in `order` (so that the memo fills from the deep end, from
/// the shallow end, and from the middle), and asserts each answer is the walk's. Returns the pairs asked.
fn assert_climb_is_the_walk(storage: &FVMStorage, context: &str) -> usize {
    let starts = every_brane_like(storage);
    let names = names_in(storage);
    let mut asked = 0;
    let orders: [Box<dyn Fn(usize) -> usize>; 3] = [
        Box::new(|i| i),
        Box::new({
            let n = starts.len();
            move |i| n - 1 - i
        }),
        Box::new({
            let n = starts.len();
            move |i| (i * 7 + 3) % n
        }),
    ];
    for order in &orders {
        for i in 0..starts.len() {
            let start = starts[order(i)];
            for name in &names {
                for pattern in [name.clone(), format!("^{name}$")] {
                    assert_eq!(
                        climb(storage, &pattern, start),
                        walk(storage, &pattern, start),
                        "{context}: {pattern} from {start:?}"
                    );
                    asked += 1;
                }
            }
        }
    }
    asked
}

/// Programs: shadowing at several depths, a name written later than the frame that asks, calls (joined
/// branes), concatenations, copies, SF/SFF/UFM marks, restated null names, a user null name.
const PROGRAMS: &[&str] = &[
    "{a = 1; f = {a = 2; g = {b = a; h = {c = a}}}; k = {d = a}}",
    "{f = {g = {r = x}}; x = 9}",
    "{x = 1; f = {g = {r = x; x = 2; s = x}}; y = x}",
    "{f = {r = n + 1}; got = ({n = 4} f)$;}",
    "{rows = {key = 'True; value = 0; key = 'False; value = ({n = n - 1} down)$}; \
      down = {r = @rows~key=({n, 0, 'eq}$)&#1}; got = ({n = 3} down)$;}",
    "{p = {a = 1; q = {b = a}}; c1 = p; c2 = p;}",
    "{x = 3; p = {y = <<x>>; z = <<<{w = x}>>>}}",
    "{p = {a = 1}{b = {c = a}}; q = p.b; r = ({x = 1}{y = {z = x}})$;}",
    "{'K = 3; f = {r = 'K; g = {s = 'K}}; got = ({n = 1} f)$; h = {w = {'K = 3; z = {y = 1}}}}",
    "{inner = {'True = 'True; deeper = {p = 1}}; outer = {q = 2}}",
    "{n = 2; f = {m = n; g = {n = 5; h = {o = n}}}; got = ({n = 4} f)$;}",
];

/// Found at level k, found at the system brane, a miss everywhere, shadowed by a nearer statement: the
/// answers a deep frame gets, pinned by statement.
#[test]
fn a_deep_frame_finds_the_nearest_definition_or_nothing() {
    let (storage, root) = compose_stepped("{a = 1; f = {a = 2; g = {b = a; h = {c = a}}}; k = {d = a}}");
    let stmts = |name: &str| -> Vec<FirPointer> {
        (0..storage.slots.len() as u32)
            .map(|index| FirPointer {
                arena: storage.arena_id,
                index,
                generation: 0,
            })
            .filter(|&p| {
                FirCursor::new(p, &storage)
                    .as_stmt_identifier()
                    .is_some_and(|id| id.searchable_name() == name)
            })
            .collect()
    };
    let (outer_a, inner_a) = (stmts("a")[0], stmts("a")[1]);
    let c = stmts("c")[0];
    let d = stmts("d")[0];
    let start_c = c.home_brane(&storage).unwrap();
    let start_d = d.home_brane(&storage).unwrap();
    // Asked twice: the second answer is the memo's, and must be the first one.
    for _ in 0..2 {
        // The nearest `a` above `c` is the one written in `f` (shadowing the root's).
        assert_eq!(climb(&storage, "a", start_c).map(|(s, _)| s), Some(inner_a));
        assert_eq!(climb(&storage, "^a$", start_c).map(|(s, _)| s), Some(inner_a));
        // `d` is in `k`, beside `f`: it sees the root's.
        assert_eq!(climb(&storage, "a", start_d).map(|(s, _)| s), Some(outer_a));
        // A system name is found at the system brane, from the deepest frame.
        let system_true = climb(&storage, "'True", start_c)
            .map(|(s, _)| s)
            .expect("system 'True");
        assert_eq!(system_true.home_brane(&storage), Some(root));
        // Nothing defines it: a miss from every frame.
        assert_eq!(climb(&storage, "zz", start_c), None);
        assert_eq!(climb(&storage, "zz", start_d), None);
    }
    assert!(assert_climb_is_the_walk(&storage, "pinned program") > 300);
}

#[test]
fn the_climb_is_the_walk_from_everywhere_in_every_program() {
    let mut asked = 0;
    for src in PROGRAMS {
        let (storage, _) = compose_stepped(src);
        asked += assert_climb_is_the_walk(&storage, src);
    }
    assert!(asked > 5_000, "asked {asked}");
}

/// The memo lives across the whole run: at every checkpoint of a run (lists growing, joins happening,
/// calls opening frames) every answer is still the walk's.
#[test]
fn the_climb_is_the_walk_at_every_checkpoint_of_a_run() {
    let mut checkpoints = 0;
    for src in PROGRAMS {
        let (mut storage, root) = compose_unstepped(src);
        for taken in 0..400 {
            if taken % 5 == 0 {
                assert_climb_is_the_walk(&storage, &format!("{src} after {taken} steps"));
                checkpoints += 1;
            }
            root.step(&mut storage);
            if storage.get_nyes(root).is_constanic() {
                break;
            }
        }
        assert_climb_is_the_walk(&storage, &format!("{src} at the end"));
    }
    assert!(checkpoints > 100, "checkpoints {checkpoints}");
}

fn statement_named(storage: &FVMStorage, name: &str, nth: usize) -> FirPointer {
    (0..storage.slots.len() as u32)
        .map(|index| FirPointer {
            arena: storage.arena_id,
            index,
            generation: 0,
        })
        .filter(|&p| {
            FirCursor::new(p, storage)
                .as_stmt_identifier()
                .is_some_and(|id| id.searchable_name() == name)
        })
        .nth(nth)
        .unwrap_or_else(|| panic!("statement {name} #{nth}"))
}

fn append_statement(storage: &mut FVMStorage, brane: FirPointer, name: &str, value: i64) -> FirPointer {
    let line_number = storage.foolish_children(brane).len();
    let stmt = brane.create_child(
        storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], name),
            line_number,
        },
    );
    stmt.create_child(storage, FirSpec::IndepInt { value });
    stmt
}

fn append_brane_statement(
    storage: &mut FVMStorage,
    brane: FirPointer,
    name: &str,
) -> (FirPointer, FirPointer) {
    let line_number = storage.foolish_children(brane).len();
    let stmt = brane.create_child(
        storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], name),
            line_number,
        },
    );
    let inner = stmt.create_child(
        storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    (stmt, inner)
}

/// THE CASE THAT DECIDES SOUNDNESS. A frame has answered a query with an OUTER definition; a nearer
/// statement of the same name is then appended to the frame. The statement lies after the position the
/// asking brane is written at, and a brane cannot see forward, so the answer must not change, and must be
/// the walk's. A brane written AFTER the new statement is a different frame and sees it.
#[test]
fn a_statement_appended_to_a_frame_that_already_answered_is_not_seen_from_before_it() {
    let (mut storage, _) = compose_stepped("{a = 1; f = {b = a; g = {c = a}}}");
    let outer_a = statement_named(&storage, "a", 0);
    let c = statement_named(&storage, "c", 0);
    let g = statement_named(&storage, "g", 0);
    let f_brane = g.home_brane(&storage).unwrap();
    let start = c.home_brane(&storage).unwrap();
    for _ in 0..2 {
        assert_eq!(climb(&storage, "a", start).map(|(s, _)| s), Some(outer_a));
    }
    // The nearer statement, after `g` in `f`.
    let nearer = append_statement(&mut storage, f_brane, "a", 7);
    assert_eq!(walk(&storage, "a", start).map(|(s, _)| s), Some(outer_a));
    assert_eq!(
        climb(&storage, "a", start).map(|(s, _)| s),
        Some(outer_a),
        "stale or forward-looking"
    );
    // A new frame written after it, in `f`, sees it, and beyond it still reaches the outer one.
    let (_, inner) = append_brane_statement(&mut storage, f_brane, "h");
    assert_eq!(climb(&storage, "a", inner).map(|(s, _)| s), Some(nearer));
    assert_eq!(climb(&storage, "a", inner), walk(&storage, "a", inner));
    // And the frames that answered before still answer the outer statement.
    assert_eq!(climb(&storage, "a", start).map(|(s, _)| s), Some(outer_a));
    assert_climb_is_the_walk(&storage, "after the append");
}

/// A name that missed everywhere, and is then defined in an outer frame (after the asking frame). The
/// asking frame still misses; a frame written after the definition finds it.
#[test]
fn a_name_that_missed_and_is_defined_later_in_an_outer_frame() {
    let (mut storage, root) = compose_stepped("{f = {g = {c = 1}}}");
    let c = statement_named(&storage, "c", 0);
    let start = c.home_brane(&storage).unwrap();
    for _ in 0..2 {
        assert_eq!(climb(&storage, "zz", start), None);
    }
    let zz = append_statement(&mut storage, root, "zz", 1);
    assert_eq!(
        climb(&storage, "zz", start),
        None,
        "the frame was written before `zz`"
    );
    assert_eq!(walk(&storage, "zz", start), None);
    let (_, inner) = append_brane_statement(&mut storage, root, "late");
    assert_eq!(climb(&storage, "zz", inner).map(|(s, _)| s), Some(zz));
    // A frame that missed from beneath `f` (so through the root) still misses, and `late`'s deeper
    // frame, asked after `inner` filled the memo, finds it.
    let (_, deeper) = append_brane_statement(&mut storage, inner, "deep");
    assert_eq!(climb(&storage, "zz", deeper).map(|(s, _)| s), Some(zz));
    assert_climb_is_the_walk(&storage, "after the later definitions");
}

/// A nearer definition appended in the MIDDLE frame of a chain whose end frames already answered: only
/// frames written after it change.
#[test]
fn a_definition_appended_in_a_middle_frame_changes_only_the_frames_after_it() {
    let (mut storage, _) = compose_stepped("{a = 1; f = {b = a; g = {c = a; h = {d = a}}}}");
    let outer_a = statement_named(&storage, "a", 0);
    let d = statement_named(&storage, "d", 0);
    let h = statement_named(&storage, "h", 0);
    let deep = d.home_brane(&storage).unwrap();
    let g_brane = h.home_brane(&storage).unwrap();
    assert_eq!(climb(&storage, "a", deep).map(|(s, _)| s), Some(outer_a));
    let mid = append_statement(&mut storage, g_brane, "a", 5);
    assert_eq!(climb(&storage, "a", deep).map(|(s, _)| s), Some(outer_a));
    let (_, after) = append_brane_statement(&mut storage, g_brane, "k");
    assert_eq!(climb(&storage, "a", after).map(|(s, _)| s), Some(mid));
    assert_climb_is_the_walk(&storage, "middle append");
}

/// The point of the memo: the first climb from a deep frame fills every frame it passes, so the next climb
/// from the same frame, or from a frame one level deeper, visits one or two levels, not the whole chain.
#[test]
fn a_second_climb_visits_one_level_and_a_deeper_frame_two() {
    let (mut storage, _) = compose_stepped("{a = 1; f = {b = 2; g = {c = 3; h = {d = 4; i = {e = a}}}}}");
    let e = statement_named(&storage, "e", 0);
    let i_brane = e.home_brane(&storage).unwrap();
    let mut first = 0;
    let found = storage.ab_climb_memoized("a", Some(i_brane), &mut first);
    assert!(first >= 4, "the first climb walks the chain: {first}");
    let mut second = 0;
    assert_eq!(storage.ab_climb_memoized("a", Some(i_brane), &mut second), found);
    assert_eq!(second, 0, "a memo hit at the start visits nothing");
    // A frame written below `e`'s brane finds its parent's entry after one level.
    let (_, deeper) = append_brane_statement(&mut storage, i_brane, "j");
    let mut third = 0;
    assert_eq!(storage.ab_climb_memoized("a", Some(deeper), &mut third), found);
    assert_eq!(third, 1, "one level, then the parent's entry");
    assert_eq!(walk(&storage, "a", deeper), found);
}
