//! Tests of the ancestral name climb (`search_dispatch::ab_search_by_pattern`) — climb-cost study,
//! `docs/todo/climb/README.md`.
//!
//! The first group PINS what the climb returns for null-characterized names (`'True`, `'eq`, ...) on the
//! code as it stood before any shortcut was written: the found statement, its NYES, and the result pair a
//! search leaves behind. The second group states what a shortcut must preserve and asserts it over every
//! (start brane, name) pair of real programs.

use super::*;

/// The names `system.foo` declares, in its order.
const SYSTEM_NAMES: [&str; 7] = ["'True", "'False", "'lt", "'gt", "'le", "'ge", "'eq"];

fn compose(source: &str) -> (FVMStorage, FirPointer) {
    let mut storage = FVMStorage::new();
    let roots = compose_program_with_system(&mut storage, source).expect("source compiles");
    let root = roots[0];
    let _ = stepping::step_to_constanic(&mut storage, root);
    (storage, root)
}

fn every_node(storage: &FVMStorage) -> Vec<FirPointer> {
    (0..storage.slots.len())
        .map(|index| FirPointer {
            arena: storage.arena_id,
            index: index as u32,
            generation: 0,
        })
        .collect()
}

fn every_brane_like(storage: &FVMStorage) -> Vec<FirPointer> {
    every_node(storage)
        .into_iter()
        .filter(|&n| FirCursor::new(n, storage).is_brane_like())
        .collect()
}

fn name_of(storage: &FVMStorage, stmt: FirPointer) -> Option<String> {
    FirCursor::new(stmt, storage)
        .as_stmt_identifier()
        .map(|id| id.searchable_name().to_string())
}

/// Every Statement node named exactly `name`.
fn statements_named(storage: &FVMStorage, name: &str) -> Vec<FirPointer> {
    every_node(storage)
        .into_iter()
        .filter(|&n| name_of(storage, n).as_deref() == Some(name))
        .collect()
}

/// What the climb answers for `name` started at `start`.
fn climb(storage: &FVMStorage, name: &str, start: FirPointer) -> Option<(FirPointer, Nyes)> {
    search_dispatch::ab_search_by_pattern(storage, name, Some(start))
}

/// The statement of the composed root that `system.foo` declares `name` with.
fn system_statement(storage: &FVMStorage, root: FirPointer, name: &str) -> FirPointer {
    let cursor = FirCursor::new(root, storage);
    (0..cursor.stmt_count().unwrap())
        .filter_map(|i| cursor.stmt_at(i))
        .find(|&s| name_of(storage, s).as_deref() == Some(name))
        .unwrap_or_else(|| panic!("system.foo declares {name}"))
}

/// The brane the statement is a statement of.
fn home_of(storage: &FVMStorage, stmt: FirPointer) -> FirPointer {
    stmt.home_brane(storage).expect("a statement has a home brane")
}

/// The `program` statement of a composed root: the last one.
fn program_statement(storage: &FVMStorage, root: FirPointer) -> FirPointer {
    let cursor = FirCursor::new(root, storage);
    cursor.stmt_at(cursor.stmt_count().unwrap() - 1).unwrap()
}

/// Programs whose branes nest, call, quote, and use the names `True` and `eq` WITHOUT the apostrophe (a
/// different name) — and none of which defines an apostrophe name of its own.
const PLAIN_PROGRAMS: &[&str] = &[
    "{a = 1}",
    "{a = 1; b = {c = a; d = {e = c; f = {g = e}}}}",
    "{True = 5; eq = 6; b = {c = True; d = {e = eq}}}",
    "{f = {r = n + 1}; got = ({n = 4} f)$;}",
    "{rows = {key = 'True; value = 0; key = 'False; value = ({n = n - 1} down)$}; \
      down = {r = @rows~key=({n, 0, 'eq}$)&#1}; got = ({n = 3} down)$;}",
    "{p = {x = <<'True>>; y = <<<{z = <<'False>>}>>>}; q = p;}",
    "{p = {a = 1}{b = {c = 2}}; q = p.b; r = ({x = 1}{y = {z = 2}})$;}",
    "{t = {k = 'True; m = @'False}; u = t.k;}",
];

/// What the shortcut must keep true: for a program that defines no apostrophe name, a search for a
/// system name from ANY brane beneath `program` finds the very statement `system.foo` declares, and
/// reports that statement's current NYES.
#[test]
fn system_names_resolve_to_the_system_statement_from_every_brane_beneath_program() {
    let mut starts_checked = 0;
    for src in PLAIN_PROGRAMS {
        let (storage, root) = compose(src);
        let program = program_statement(&storage, root);
        for start in every_brane_like(&storage) {
            if start == root || !storage.is_at_or_beneath(start, program) {
                continue;
            }
            for name in SYSTEM_NAMES {
                let expected = system_statement(&storage, root, name);
                let found = climb(&storage, name, start);
                // The stored form of a written search, `^'True$`, climbs to the same statement.
                assert_eq!(found, climb(&storage, &format!("^{name}$"), start));
                assert_eq!(
                    found,
                    Some((expected, storage.get_nyes(expected))),
                    "{src}: {name} from {start:?}"
                );
                starts_checked += 1;
            }
        }
    }
    assert!(starts_checked > 400, "only {starts_checked} (brane, name) pairs");
}

/// A statement named `True` (no apostrophe) is a different name: it neither shadows nor is found.
#[test]
fn a_user_name_without_the_apostrophe_is_a_different_name() {
    let (storage, root) = compose("{True = 5; b = {c = 1; d = {e = 2}}}");
    let user_true = statements_named(&storage, "True");
    assert_eq!(user_true.len(), 1);
    let sys = system_statement(&storage, root, "'True");
    for start in every_brane_like(&storage) {
        let found = climb(&storage, "'True", start).map(|(s, _)| s);
        assert_ne!(found, Some(user_true[0]), "'True never finds `True`");
        if storage.is_at_or_beneath(start, program_statement(&storage, root)) {
            assert_eq!(found, Some(sys));
        }
        let plain = climb(&storage, "True", start).map(|(s, _)| s);
        assert_ne!(plain, Some(sys), "`True` never finds `'True`");
    }
}

/// The result pair a settled unanchored name search leaves: `[0]` the value, `[1]` a `FoolRef` to the
/// found statement. For `'True` and friends the referent is the system statement, whatever the depth.
#[test]
fn a_settled_search_for_a_system_name_references_the_system_statement() {
    let mut seen = 0;
    for src in PLAIN_PROGRAMS {
        let (storage, root) = compose(src);
        for node in every_node(&storage) {
            let FirSpec::Search {
                pattern,
                anchored: false,
                is_value_search: false,
                contexted: false,
                ..
            } = storage.get(node)
            else {
                continue;
            };
            // A written search stores its pattern anchored: `^'True$`.
            let Some(name) = search_engine::plain_name(pattern) else {
                continue;
            };
            if !SYSTEM_NAMES.contains(&name) {
                continue;
            }
            let kids = FirCursor::new(node, &storage).ubc_children();
            if kids.len() != 2 || !storage.is_at_or_beneath(node, program_statement(&storage, root)) {
                continue;
            }
            let referent = FirCursor::new(kids[1], &storage)
                .as_fool_ref_referent()
                .expect("[1] is a FoolRef");
            assert_eq!(
                referent,
                system_statement(&storage, root, name),
                "{src}: {name} found the system statement"
            );
            seen += 1;
        }
    }
    assert!(seen >= 8, "only {seen} settled searches seen");
}

/// RE-STATING a name is permitted when the value is equal (FOOP-33 §4): the climb then finds the
/// NEAREST statement of that name, which is the inner restatement and not the system's. So a search for
/// a null-characterized name does NOT always resolve to the system brane's statement — what is fixed is
/// the VALUE, not which statement holds it.
#[test]
fn a_restatement_of_a_system_name_is_found_before_the_system_statement() {
    let (storage, root) = compose("{inner = {'True = 'True; deeper = {p = 1}}; outer = {q = 2}}");
    let sys = system_statement(&storage, root, "'True");
    let restated: Vec<FirPointer> = statements_named(&storage, "'True")
        .into_iter()
        .filter(|&s| s != sys)
        .collect();
    assert_eq!(restated.len(), 1, "the one restatement written in `inner`");
    let inner_brane = home_of(&storage, restated[0]);
    let p = statements_named(&storage, "p")[0];
    let deeper = home_of(&storage, p);
    let q = statements_named(&storage, "q")[0];
    let outer = home_of(&storage, q);

    // From `deeper` (after the restatement, in the same enclosing brane): the restatement.
    assert_eq!(
        climb(&storage, "'True", deeper).map(|(s, _)| s),
        Some(restated[0])
    );
    assert_eq!(home_of(&storage, restated[0]), inner_brane);
    // From `outer`, which does not sit beneath the restatement: the system statement.
    assert_eq!(climb(&storage, "'True", outer).map(|(s, _)| s), Some(sys));
    // From `inner`'s own brane, whose ancestors do not include the restatement: the system statement.
    assert_eq!(climb(&storage, "'True", inner_brane).map(|(s, _)| s), Some(sys));
}

/// A conflicting redefinition halts its brane, but the statement stays where it was written, so a
/// climb from beneath it still finds THAT statement (the cause keeps its written value, FOOP-86 §6.3).
#[test]
fn a_conflicting_redefinition_is_still_the_nearest_statement_of_its_name() {
    let (storage, root) = compose("{inner = {'True = 5; deeper = {p = 1}}; outer = {q = 2}}");
    let sys = system_statement(&storage, root, "'True");
    let redefined: Vec<FirPointer> = statements_named(&storage, "'True")
        .into_iter()
        .filter(|&s| s != sys)
        .collect();
    assert_eq!(redefined.len(), 1);
    let deeper = home_of(&storage, statements_named(&storage, "p")[0]);
    let outer = home_of(&storage, statements_named(&storage, "q")[0]);
    assert_eq!(
        climb(&storage, "'True", deeper).map(|(s, _)| s),
        Some(redefined[0])
    );
    assert_eq!(climb(&storage, "'True", outer).map(|(s, _)| s), Some(sys));
}

/// A null-characterized name the user introduces (`'K`) is found where the user wrote it, from nested
/// branes and from inside a called function's joined brane (whose statements are copies, so the name
/// then has several statements).
#[test]
fn a_user_defined_null_name_is_found_nearest_wherever_it_was_written() {
    let src = "{'K = 3; f = {r = 'K; g = {s = 'K}}; got = ({n = 1} f)$; h = {w = {'K = 3; z = {y = 1}}}}";
    let (storage, _root) = compose(src);
    let ks = statements_named(&storage, "'K");
    assert!(ks.len() >= 2, "written once at top and once in h: {}", ks.len());
    let mut answered = 0;
    for start in every_brane_like(&storage) {
        let found = climb(&storage, "'K", start);
        if let Some((stmt, nyes)) = found {
            assert!(ks.contains(&stmt));
            assert_eq!(nyes, storage.get_nyes(stmt));
            // Nearest: nothing named `'K` sits strictly between `start` and the answer on the way up.
            assert!(storage.is_at_or_beneath(start, home_of(&storage, stmt)));
            answered += 1;
        }
    }
    assert!(answered > 5);
}

/// A name nothing defines is a miss from everywhere, and a name only a sibling brane defines is a miss
/// from a brane that is not beneath it.
#[test]
fn an_undefined_name_misses_from_every_brane() {
    let (storage, _) = compose("{a = {b = {c = 1}}; d = {e = 2}}");
    for start in every_brane_like(&storage) {
        assert_eq!(climb(&storage, "'nothing", start), None);
        assert_eq!(climb(&storage, "nothing", start), None);
    }
}

/// A search started from nowhere (no brane) answers nothing, and a node at the root answers nothing.
#[test]
fn a_climb_from_no_brane_or_from_the_root_finds_nothing() {
    let (storage, root) = compose("{a = 1}");
    assert_eq!(
        search_dispatch::ab_search_by_pattern(&storage, "'True", None),
        None
    );
    assert_eq!(climb(&storage, "'True", root), None);
}

// ── The direct path ──────────────────────────────────────────────────────────────────────────────────

/// Programs for the agreement tests: nesting, calls (joined branes), quotes, equal and conflicting
/// restatements, user null names, shared and copied statements, concatenations.
const DIRECT_PROGRAMS: &[&str] = &[
    "{a = {b = {c = 1}}; d = {e = 2}}",
    "{True = 5; eq = 6; b = {c = True; d = {e = eq}}}",
    "{f = {r = n + 1}; got = ({n = 4} f)$;}",
    "{rows = {key = 'True; value = 0; key = 'False; value = ({n = n - 1} down)$}; \
      down = {r = @rows~key=({n, 0, 'eq}$)&#1}; got = ({n = 3} down)$;}",
    "{p = {x = <<'True>>; y = <<<{z = <<'False>>}>>>}; q = p;}",
    "{p = {a = 1}{b = {c = 2}}; q = p.b; r = ({x = 1}{y = {z = 2}})$;}",
    "{t = {k = 'True; m = @'False}; u = t.k;}",
    "{inner = {'True = 'True; deeper = {p = 1}}; outer = {q = 2}}",
    "{inner = {'True = 5; deeper = {p = 1}}; outer = {q = 2}}",
    "{'K = 3; f = {r = 'K; g = {s = 'K}}; got = ({n = 1} f)$; h = {w = {'K = 3; z = {y = 1}}}}",
    "{'K = 3; f = {'J = 4; r = {s = 'K; t = 'J}}; got = ({n = 1} f)$; again = f;}",
    "{a = {'only = 1}; b = {c = {d = 'only}}; e = a; f = {g = e}}",
];

/// The names asked in the agreement tests, bare and in the stored `^name$` form.
const ASKED: [&str; 11] = [
    "'True", "'False", "'lt", "'gt", "'le", "'ge", "'eq", "'K", "'J", "'only", "'nothing",
];

/// The climb data is `ab_climb`'s own step: from every node, the brane the loop moves to (or its end).
#[test]
fn climb_links_are_the_step_the_climb_takes() {
    let mut nodes = 0;
    for src in DIRECT_PROGRAMS {
        let (storage, _) = compose(src);
        for node in every_node(&storage) {
            let st = node.get_my_statement(&storage);
            let expected = if st == node { None } else { st.home_brane(&storage) };
            assert_eq!(storage.climb_parent(node), expected, "{src}: {node:?}");
            nodes += 1;
        }
    }
    // A floor against an empty loop, not a measurement: the count was 1 000+ before the system brane shrank
    // on the work branch (957 at the merge).
    assert!(nodes > 500, "nodes = {nodes}");
}

/// The direct path answers exactly what the walk answers, from every brane-like node, for every asked
/// name, in bare and anchored form — wherever it answers at all — and it does answer for the system
/// names of a program that never redefines them.
#[test]
fn the_direct_path_agrees_with_the_walk_everywhere() {
    let (mut applied, mut declined) = (0, 0);
    for src in DIRECT_PROGRAMS {
        let (storage, _) = compose(src);
        for start in every_brane_like(&storage) {
            for name in ASKED {
                let mut steps = 0;
                let walked = search_dispatch::ab_climb(&storage, name, Some(start), &mut steps);
                match storage.climb_direct(name, start) {
                    Some(direct) => {
                        assert_eq!(direct, walked, "{src}: {name} from {start:?}");
                        applied += 1;
                    }
                    None => declined += 1,
                }
                assert_eq!(
                    climb(&storage, &format!("^{name}$"), start),
                    walked,
                    "{src}: ^{name}$ from {start:?}"
                );
            }
        }
    }
    assert!(
        applied > 500 && declined > 5,
        "applied {applied}, declined {declined}"
    );
}

/// The direct path stands down when a name has been written twice (a restatement or a copy), and
/// answers when it has one statement.
#[test]
fn the_direct_path_answers_only_for_a_name_with_one_statement() {
    let (storage, _) = compose("{inner = {'True = 'True; deeper = {p = 1}}}");
    let p = statements_named(&storage, "p")[0];
    let start = home_of(&storage, p);
    assert_eq!(
        storage.climb_direct("'True", start),
        None,
        "two statements named 'True"
    );
    assert!(storage.climb_direct("'False", start).is_some());
    assert!(
        storage.climb_direct("'nothing", start).is_some(),
        "no statement: a sure miss"
    );
    assert_eq!(storage.climb_direct("'nothing", start), Some(None));
}
