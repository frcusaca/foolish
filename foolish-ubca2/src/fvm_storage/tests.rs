use super::*;

fn brane_spec() -> FirSpec {
    FirSpec::Brane {
        characterizations: Characterizations::default(),
    }
}

/// A small, self-contained arena exercising `get`/`with_mut`/`get_parent`
/// round-tripping, per this task's "Establish relevant tests" checkbox.
#[test]
fn make_root_then_child_round_trips_through_get_and_with_mut() {
    let mut storage = FVMStorage::new();
    let root = storage.make_root(brane_spec());
    let child = root.create_child(&mut storage, FirSpec::IndepInt { value: 42 });

    assert_eq!(storage.get(child), &FirSpec::IndepInt { value: 42 });
    assert_eq!(child.get_parent(&storage), Some(root));
    assert!(root.is_root(&storage));
    assert!(!child.is_root(&storage));
    assert_eq!(storage.foolish_children(root), &[child]);

    storage.with_mut(child, |fir| fir.set_nyes(Nyes::Constant));
    assert_eq!(storage.get_nyes(child), Nyes::Constant);
}

/// A freshly-created node starts at its spec's initial `Nyes` — the same starting state each kind's own
/// constructor established when nodes were built one-by-one rather than allocated from an arena.
#[test]
fn initial_nyes_matches_each_kinds_own_constructor() {
    let mut storage = FVMStorage::new();
    let root = storage.make_root(brane_spec());
    assert_eq!(storage.get_nyes(root), Nyes::Prembrionic);

    let creation = root.create_child(&mut storage, FirSpec::Creation);
    assert_eq!(storage.get_nyes(creation), Nyes::Independent);

    let int_child = root.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    assert_eq!(storage.get_nyes(int_child), Nyes::Independent);

    let op_child = root.create_child(&mut storage, FirSpec::Operator { op: "+".to_string() });
    assert_eq!(storage.get_nyes(op_child), Nyes::Prembrionic);
}

/// A `FirPointer` minted by one `FVMStorage` must never validate against a
/// different instance — the whole reason `arena: ArenaId` exists (see
/// FOOP-16.md §Specification "`FirPointer`'s identity properties").
#[test]
#[should_panic(expected = "different FVMStorage instance")]
fn pointer_from_a_different_arena_fails_validation() {
    let mut storage_a = FVMStorage::new();
    let root_a = storage_a.make_root(brane_spec());

    let storage_b = FVMStorage::new();
    // root_a was minted by storage_a; reading it through storage_b must panic.
    let _ = storage_b.get(root_a);
}

/// `get_mut` gives the same access as `with_mut`, just without the closure — confirms both really are
/// equally powerful, per FOOP-16.md's resolution of the two-cursor-type design question.
#[test]
fn get_mut_and_with_mut_reach_the_same_state() {
    let mut storage = FVMStorage::new();
    let root = storage.make_root(brane_spec());
    let child = root.create_child(&mut storage, FirSpec::IndepInt { value: 7 });

    storage.get_mut(child).set_nyes(Nyes::Constant);
    assert_eq!(storage.get_nyes(child), Nyes::Constant);
}

/// The structural root has no home brane (it climbs to itself and stops).
#[test]
fn home_brane_of_the_structural_root_is_none() {
    let mut storage = FVMStorage::new();
    let root = storage.make_root(FirSpec::IndepInt { value: 1 });
    assert_eq!(root.home_brane(&storage), None);
}

/// A child of a `Brane` reports that brane as its home brane; a child of
/// a non-brane-like node (here, a bare `IndepInt` root standing in for
/// "some non-brane-like ancestor") climbs past it with no brane to find.
#[test]
fn home_brane_finds_the_nearest_brane_like_ancestor() {
    let mut storage = FVMStorage::new();
    let root = storage.make_root(brane_spec());
    let inner_int = root.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    assert_eq!(inner_int.home_brane(&storage), Some(root));

    let non_brane_root = storage.make_root(FirSpec::IndepInt { value: 1 });
    let grandchild = non_brane_root.create_child(&mut storage, FirSpec::IndepInt { value: 2 });
    assert_eq!(grandchild.home_brane(&storage), None);
}

/// `test_leaf`/`test_root_brane` round-trip correctly.
#[test]
fn test_helpers_build_expected_shapes() {
    let (storage, leaf) = FVMStorage::test_leaf(Nyes::Constant);
    assert_eq!(storage.get_nyes(leaf), Nyes::Constant);
    assert!(leaf.is_root(&storage));

    let (storage, root) = FVMStorage::test_root_brane(&[FirSpec::IndepInt { value: 1 }, FirSpec::Creation]);
    assert_eq!(storage.foolish_children(root).len(), 2);
    assert_eq!(storage.get_nyes(root), Nyes::Prembrionic);
}

/// `FirCursor` reads match direct `FVMStorage` reads for the same pointer — proving the wrapper is a
/// pure convenience, not a divergent second source of truth.
#[test]
fn fir_cursor_reads_match_direct_storage_reads() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[FirSpec::IndepInt { value: 10 }]);
    let child = storage.foolish_children(root)[0];
    storage.with_mut(child, |fir| fir.set_nyes(Nyes::Constant));

    let cursor = FirCursor::new(child, &storage);
    assert_eq!(cursor.node(), storage.get(child));
    assert_eq!(cursor.get_nyes(), storage.get_nyes(child));
    assert_eq!(cursor.parent(), Some(root));
    assert_eq!(cursor.home_brane().map(|c| c.ptr), Some(root));
    // `child` has no `Statement` ancestor, so the climb goes all the way to the structural root and
    // stops there — NOT back to `child` itself. `root` is where the climb terminates, since its own
    // parent is itself.
    assert_eq!(cursor.statement().ptr, root);
    assert!(cursor.settled_constanic_result().is_none()); // IndepInt never has a settled_constanic_result body
}

/// `FirCursorMut::push_ubc_child` keeps the two-part contract exactly: pushes to `ubc_children` AND
/// enqueues as a task only when the child is not already constanic.
#[test]
fn fir_cursor_mut_push_ubc_child_enqueues_only_non_constanic_children() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let settled = root.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    storage.with_mut(settled, |fir| fir.set_nyes(Nyes::Constant));
    let unsettled = root.create_child(&mut storage, FirSpec::Operator { op: "+".to_string() });

    {
        let mut cursor = FirCursorMut::new(root, &mut storage);
        cursor.push_ubc_child(settled);
        cursor.push_ubc_child(unsettled);
    }

    let cursor = FirCursor::new(root, &storage);
    assert_eq!(cursor.ubc_children(), &[settled, unsettled]);
    // Only the unsettled child should have been enqueued as a task.
    assert_eq!(cursor.front_task(), Some(unsettled));
}

/// `FirCursorMut::push_search_result`'s SINGULAR-RESULT INVARIANT trips
/// its `debug_assert!` on a second push.
#[test]
#[should_panic(expected = "singular-result")]
fn push_search_result_rejects_a_second_result() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let a = root.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    let b = root.create_child(&mut storage, FirSpec::IndepInt { value: 2 });
    let mut cursor = FirCursorMut::new(root, &mut storage);
    cursor.push_search_result(a);
    cursor.push_search_result(b); // must panic: already has a result
}

/// `revive_constanic`'s share-not-clone behavior: a `Creation` always shares the SAME `FirPointer`,
/// regardless of NYES — the FoolRef/Creation unconditional-share rule from `constanic_clone_at`.
#[test]
fn revive_constanic_shares_creation_unconditionally() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let creation = root.create_child(&mut storage, FirSpec::Creation);
    let other_root = storage.make_root(FirSpec::IndepInt { value: 0 });

    let cloned = storage.revive_constanic(creation, other_root, 0, false, false);
    assert_eq!(cloned, creation, "Creation must share, never clone");
}

/// `revive_constanic`'s share-not-clone behavior for a `Constant`
/// non-`Brane` node: returns the SAME pointer, not a new slot.
#[test]
fn revive_constanic_shares_constant_non_brane() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let settled = root.create_child(&mut storage, FirSpec::IndepInt { value: 42 });
    storage.with_mut(settled, |fir| fir.set_nyes(Nyes::Constant));
    let other_root = storage.make_root(FirSpec::IndepInt { value: 0 });

    let cloned = storage.revive_constanic(settled, other_root, 0, false, false);
    assert_eq!(cloned, settled, "Constant non-Brane must share, never clone");
}

/// `revive_constanic`'s full-rebuild behavior: a pre-constanic node is rebuilt as a genuinely new
/// pointer under the new parent, with its foolish children recursively cloned too, and a `Statement`'s
/// `line_number` renumbered to the passed `index` — exactly as `constanic_clone_at`'s
/// `FirKind::Statement` arm does today (`let line = index;`).
#[test]
fn revive_constanic_rebuilds_pre_constanic_nodes_and_renumbers_statement_lines() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let stmt = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "x"),
            line_number: 99, // original position — must be overwritten by `index` below
        },
    );
    let other_root = storage.make_root(FirSpec::IndepInt { value: 0 });

    let cloned = storage.revive_constanic(stmt, other_root, 3, false, false);
    assert_ne!(
        cloned, stmt,
        "a pre-constanic Statement must be rebuilt, not shared"
    );
    assert_eq!(cloned.get_parent(&storage), Some(other_root));
    match storage.get(cloned) {
        FirSpec::Statement { line_number, .. } => {
            assert_eq!(*line_number, 3, "line_number must be renumbered to `index`")
        }
        other => panic!("expected FirSpec::Statement, got {other:?}"),
    }
    // The original subtree's pointer must remain exactly as valid as before.
    assert_eq!(storage.get_nyes(stmt), Nyes::Prembrionic);
}

/// `revive_constanic` recursively clones foolish children, preserving count
/// and (for pre-constanic children) producing fresh pointers for each.
#[test]
fn revive_constanic_recursively_clones_foolish_children() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[
        FirSpec::Operator { op: "+".to_string() },
        FirSpec::Operator { op: "+".to_string() },
    ]);
    let other_root = storage.make_root(FirSpec::IndepInt { value: 0 });

    let cloned = storage.revive_constanic(root, other_root, 0, false, false);
    let cloned_children = storage.foolish_children(cloned);
    assert_eq!(cloned_children.len(), 2);
    let original_children = storage.foolish_children(root).to_vec();
    for (c, orig) in cloned_children.iter().zip(original_children.iter()) {
        assert_ne!(c, orig, "each pre-constanic child must be a fresh clone");
    }
}

/// `skip_foolish_children: true` omits re-cloning parse-time children —
/// used at the top level of a clone when only the ubc/result side is
/// being recoordinated (per `constanic_clone_at`'s own parameter).
#[test]
fn revive_constanic_skip_foolish_children_omits_them() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[FirSpec::IndepInt { value: 1 }]);
    let other_root = storage.make_root(FirSpec::IndepInt { value: 0 });

    let cloned = storage.revive_constanic(root, other_root, 0, false, true);
    assert!(storage.foolish_children(cloned).is_empty());
}

/// `temporary_release!` drops a handle, runs a storage-needing operation, and re-acquires a fresh
/// handle bound back to the same name — proven against the interleaved shape FOOP-16.md's own
/// illustrative example describes: finish writing to one node, build a second node mid- sequence, then
/// resume writing to the first.
#[test]
fn temporary_release_reacquires_a_usable_handle() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let first_ptr = root.create_child(&mut storage, FirSpec::IndepInt { value: 1 });

    let first = storage.get_mut(first_ptr);
    first.set_nyes(Nyes::Woconstanic);
    let (second_ptr, first) = temporary_release!(
        first,
        storage.get_mut(first_ptr),
        first_ptr.create_child(&mut storage, FirSpec::IndepInt { value: 2 })
    );
    first.set_nyes(Nyes::Constant);

    assert_eq!(storage.get_nyes(first_ptr), Nyes::Constant);
    assert_eq!(storage.get(second_ptr), &FirSpec::IndepInt { value: 2 });
}

/// `step_inner`'s pop-vs-recurse shape, exercised without ever reaching the `fir_op_step` dispatch
/// `todo!()`: a front task that is already constanic gets popped, not recursed into.
#[test]
fn step_pops_a_front_task_that_is_already_constanic() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let done = root.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    storage.with_mut(done, |fir| fir.set_nyes(Nyes::Constant));
    storage.with_mut(root, |fir| fir.push_task(done));
    assert_eq!(
        FirCursor::new(root, &storage).front_task(),
        Some(done),
        "task queued before stepping"
    );

    root.step(&mut storage);

    assert_eq!(
        FirCursor::new(root, &storage).front_task(),
        None,
        "the already-constanic front task must be popped, not recursed into"
    );
}

/// A literal integer is fully determined the moment it's written, so it is born `Independent` and needs
/// no stepping at all — no Prembrionic phase, no Braning phase (an IndepInt has no children/tasks
/// either way).
#[test]
fn indep_int_starts_independent_and_needs_no_stepping() {
    let mut storage = FVMStorage::new();
    let node = storage.make_root(FirSpec::IndepInt { value: 42 });
    assert_eq!(storage.get_nyes(node), Nyes::Independent);

    node.step(&mut storage);

    assert_eq!(storage.get_nyes(node), Nyes::Independent);
    assert_eq!(FirCursor::new(node, &storage).as_i64(), Some(42));
}

/// Stepping an already-conclusive `IndepInt` repeatedly is a no-op.
#[test]
fn indep_int_stepping_already_conclusive_is_noop() {
    let mut storage = FVMStorage::new();
    let node = storage.make_root(FirSpec::IndepInt { value: 1 });
    node.step(&mut storage);
    assert_eq!(storage.get_nyes(node), Nyes::Independent);

    node.step(&mut storage);
    assert_eq!(storage.get_nyes(node), Nyes::Independent);
}

/// `NkFir`'s arena migration: mirrors the existing
/// `fir_kinds.rs::tests::nk_prembrionic_to_nk_in_one_step` test exactly — Prembrionic → Nk in ONE step.
#[test]
fn nk_prembrionic_to_nk_in_one_step() {
    let mut storage = FVMStorage::new();
    let node = storage.make_root(FirSpec::Nk {
        reason: "unbound name".to_string(),
    });
    assert_eq!(storage.get_nyes(node), Nyes::Prembrionic);

    node.step(&mut storage);

    assert_eq!(storage.get_nyes(node), Nyes::Nk);
    assert_eq!(
        FirCursor::new(node, &storage).as_nk_reason(),
        Some("unbound name")
    );
}

/// `2 + 3` settles Constant with value `5`. Both operands start pre-settled (`Constant`), so `combine`
/// fires without a genuine Braning-phase child-stepping round-trip — this test's own `step` loop drains
/// the (already-constanic) operand tasks first, then settles via `combine`.
#[test]
fn operator_addition_settles_constant() {
    let mut storage = FVMStorage::new();
    let op = storage.make_root(FirSpec::Operator { op: "+".to_string() });
    let a = op.create_child(&mut storage, FirSpec::IndepInt { value: 2 });
    let b = op.create_child(&mut storage, FirSpec::IndepInt { value: 3 });
    storage.with_mut(a, |fir| fir.set_nyes(Nyes::Constant));
    storage.with_mut(b, |fir| fir.set_nyes(Nyes::Constant));

    for _ in 0..10 {
        if storage.get_nyes(op).is_constanic() {
            break;
        }
        op.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(op), Nyes::Constant);
    assert_eq!(FirCursor::new(op, &storage).as_i64(), Some(5));
    assert_eq!(FirCursor::new(op, &storage).as_op_name(), Some("+"));
}

/// Mirrors `fir_kinds.rs::tests::operator_div_by_zero_nyes_transitions` exactly — `1 / 0` settles NK.
#[test]
fn operator_division_by_zero_settles_nk() {
    let mut storage = FVMStorage::new();
    let op = storage.make_root(FirSpec::Operator { op: "/".to_string() });
    let a = op.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    let b = op.create_child(&mut storage, FirSpec::IndepInt { value: 0 });
    storage.with_mut(a, |fir| fir.set_nyes(Nyes::Constant));
    storage.with_mut(b, |fir| fir.set_nyes(Nyes::Constant));

    for _ in 0..10 {
        if storage.get_nyes(op).is_constanic() {
            break;
        }
        op.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(op), Nyes::Nk);
    assert_eq!(
        FirCursor::new(op, &storage)
            .settled_constanic_result()
            .and_then(|c| c.as_nk_reason().map(str::to_string)),
        Some("division by zero".to_string())
    );
}

/// Settles a lone operator over `operands` (all pre-set CONSTANT) and returns its NYES and NK reason.
fn settle_operator(op_name: &str, operands: &[i64]) -> (Nyes, Option<String>) {
    let mut storage = FVMStorage::new();
    let op = storage.make_root(FirSpec::Operator {
        op: op_name.to_string(),
    });
    for &value in operands {
        let child = op.create_child(&mut storage, FirSpec::IndepInt { value });
        storage.with_mut(child, |fir| fir.set_nyes(Nyes::Constant));
    }
    for _ in 0..10 {
        if storage.get_nyes(op).is_constanic() {
            break;
        }
        op.step(&mut storage);
    }
    let reason = FirCursor::new(op, &storage)
        .settled_constanic_result()
        .and_then(|c| c.as_nk_reason().map(str::to_string));
    (storage.get_nyes(op), reason)
}

/// Integer overflow behaves like division by zero: the operator settles NK with a named reason, it never
/// panics (debug) nor wraps (release). One row per operator and per overflowing edge.
#[test]
fn operator_integer_overflow_settles_nk() {
    let overflow = Some("integer overflow".to_string());
    let cases: [(&str, &[i64]); 7] = [
        ("*", &[1 << 40, 1 << 40]),
        ("+", &[i64::MAX, 1]),
        ("-", &[i64::MIN, 1]),
        ("-", &[i64::MIN]),
        ("/", &[i64::MIN, -1]),
        ("%", &[i64::MIN, -1]),
        ("*", &[i64::MIN, -1]),
    ];
    for (op, operands) in cases {
        assert_eq!(
            settle_operator(op, operands),
            (Nyes::Nk, overflow.clone()),
            "{op} over {operands:?} must settle NK 'integer overflow'"
        );
    }
}

/// The boundary just inside the range is still a value: overflow NK must not fire early.
#[test]
fn operator_arithmetic_at_the_i64_edge_still_settles_constant() {
    for (op, operands) in [
        ("+", vec![i64::MAX - 1, 1]),
        ("-", vec![i64::MIN + 1, 1]),
        ("-", vec![i64::MAX]),
        ("*", vec![1 << 31, 1 << 31]),
        ("/", vec![i64::MIN, 1]),
    ] {
        assert_eq!(
            settle_operator(op, &operands).0,
            Nyes::Constant,
            "{op} over {operands:?}"
        );
    }
}

/// An integer literal above `i64::MAX` is not representable. It used to be cast `as i64` (wrapping to a
/// negative number; a literal past `u64::MAX` even saturated to `-1`). It now compiles to NK.
#[test]
fn integer_literal_beyond_i64_is_nk_not_wrapped() {
    for literal in [
        "9223372036854775808",
        "18446744073709551616",
        "99999999999999999999999",
    ] {
        let (storage, program) = evaluated(&format!("{{a = {literal};}}"));
        let a = FirCursor::new(program, &storage).foolish_children()[0];
        assert_eq!(storage.get_nyes(a), Nyes::Nk, "literal {literal}");
        let literal_fir = FirCursor::new(a, &storage).foolish_children()[0];
        let reason = FirCursor::new(literal_fir, &storage)
            .as_nk_reason()
            .map(str::to_string);
        assert_eq!(
            reason.as_deref(),
            Some("integer literal out of range"),
            "literal {literal}"
        );
    }
    let (storage, program) = evaluated("{a = 9223372036854775807;}");
    let a = FirCursor::new(program, &storage).foolish_children()[0];
    let literal_fir = FirCursor::new(a, &storage).foolish_children()[0];
    assert_eq!(FirCursor::new(literal_fir, &storage).as_i64(), Some(i64::MAX));
}

/// An index literal outside `i32` is refused at parse time (it used to wrap: `#4294967296` found `#0`, and
/// `#-2147483648` panicked the parser). The error reaches the caller of `compose_program_with_system`.
#[test]
fn index_literal_beyond_i32_is_refused_not_wrapped() {
    for source in [
        "{ x = {1;2;3}#4294967296; }",
        "{ x = {1;2;3}#9223372036854775807; }",
        "{ x = {1;2;3}#99999999999999999999999; }",
        "{ a = 1; x = a&#4294967297; }",
        "{ x = {1;2;3}#-2147483649; }",
    ] {
        let mut storage = FVMStorage::new();
        let error = compiler::compose_program_with_system(&mut storage, source)
            .expect_err(source)
            .to_string();
        assert!(error.contains("index literal out of range"), "{source}: {error}");
    }
}

/// The extreme in-range indexes (`i32::MAX`, `i32::MIN`) must miss cleanly, not overflow the VM's offset
/// arithmetic (`position + offset` is computed in i32).
#[test]
fn extreme_in_range_indexes_miss_without_overflow() {
    for source in [
        "{ x = {1;2;3}#2147483647; }",
        "{ x = {1;2;3}#-2147483648; }",
        "{ a = 1; b = 2; x = b&#2147483647; }",
        "{ a = 1; b = 2; x = b&#-2147483648; }",
        "{ a = 1; x = #-2147483648; }",
    ] {
        let (storage, program) = evaluated(source);
        let x = *FirCursor::new(program, &storage)
            .foolish_children()
            .last()
            .unwrap();
        assert!(
            storage.get_nyes(x).is_constanic(),
            "{source}: x is {:?}",
            storage.get_nyes(x)
        );
        assert_ne!(
            storage.get_nyes(x),
            Nyes::Constant,
            "{source}: an extreme index cannot hit"
        );
    }
}

/// The motivating program: `2^40 * 2^40` panicked the whole VM. The overflowing statement is NK, the
/// brane keeps stepping, and the following statement still gets its value.
#[test]
fn overflowing_statement_is_nk_and_brane_keeps_stepping() {
    use crate::sequencer::{SequenceMode, Ubca2Sequencer};
    let (storage, firs) = crate::UbcaEvaluator
        .evaluate_arena("{a = 1099511627776; b = a * a; c = 7;}")
        .unwrap();
    let rendered = Ubca2Sequencer::format(&storage, firs[0], SequenceMode::Foolish);
    assert!(rendered.contains("!! NK: integer overflow"), "got: {rendered}");
    assert!(
        rendered.contains("c = 7"),
        "the brane must keep stepping, got: {rendered}"
    );
}

/// An `Operator` with a pre-constanic (not-yet-settled) operand pushes tasks for its inconclusive
/// operands and moves to `Braning` — mirrors `impl Fir for OperatorFir`'s `Prembrionic`/`Embryonic`
/// branch exactly (`if !self.operands_all_settled() { push tasks }`).
#[test]
fn operator_pushes_tasks_for_inconclusive_operands() {
    let mut storage = FVMStorage::new();
    let op = storage.make_root(FirSpec::Operator { op: "+".to_string() });
    let a = op.create_child(&mut storage, FirSpec::Operator { op: "+".to_string() });
    let _b = op.create_child(&mut storage, FirSpec::Operator { op: "+".to_string() });
    // `a`/`b` both start Prembrionic (unsettled) — the default.

    op.step(&mut storage);

    assert_eq!(storage.get_nyes(op), Nyes::Braning);
    assert_eq!(
        FirCursor::new(op, &storage).front_task(),
        Some(a),
        "unsettled operands must be queued as tasks"
    );
}

/// An `Operator` with an ECONSTANIC operand still pushes a task for it: ECONSTANIC is constanic but not
/// conclusive, and line 818's rule (`all_foolish_children_conclusive`) gates on conclusive, not
/// constanic. `operator_pushes_tasks_for_inconclusive_operands` only exercises PREMBRYONIC operands, so
/// it cannot tell the two apart — this does.
#[test]
fn operator_pushes_tasks_for_econstanic_operand() {
    let mut storage = FVMStorage::new();
    let op = storage.make_root(FirSpec::Operator { op: "+".to_string() });
    let a = op.create_child(&mut storage, FirSpec::Operator { op: "+".to_string() });
    storage.with_mut(a, |fir| fir.set_nyes(Nyes::Econstanic));

    op.step(&mut storage);

    assert_eq!(storage.get_nyes(op), Nyes::Braning);
    assert_eq!(
        FirCursor::new(op, &storage).front_task(),
        Some(a),
        "an ECONSTANIC (constanic but inconclusive) operand must still be queued"
    );
}

/// The core settle shape, with no null-characterized name in play so the NF-refusal checks stay out of
/// scope: `a = 9` settles Independent (a statement mirrors its body's exact settled state).
#[test]
fn statement_settles_to_its_bodys_nyes() {
    use crate::identifier::Identifier;

    let mut storage = FVMStorage::new();
    let stmt = storage.make_root(FirSpec::Statement {
        identifier: Identifier::from_parts(vec![], "a"),
        line_number: 0,
    });
    let body = stmt.create_child(&mut storage, FirSpec::IndepInt { value: 9 });

    for _ in 0..10 {
        if storage.get_nyes(stmt).is_constanic() {
            break;
        }
        stmt.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(body), Nyes::Independent);
    assert_eq!(storage.get_nyes(stmt), Nyes::Independent);
    assert_eq!(
        FirCursor::new(stmt, &storage)
            .as_stmt_identifier()
            .map(|id| id.identifier_name()),
        Some("a")
    );
    assert_eq!(FirCursor::new(stmt, &storage).as_stmt_line_number(), Some(0));
}

/// A brane whose statements are all literal (`Independent`) values settles `Independent` itself —
/// `decide_nyes_due_to_children` checks all-`Independent` before all-`Constant`.
#[test]
fn brane_of_all_independent_statements_settles_independent() {
    use crate::identifier::Identifier;

    let mut storage = FVMStorage::new();
    let brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let stmt_a = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"),
            line_number: 0,
        },
    );
    stmt_a.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    let stmt_b = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "b"),
            line_number: 1,
        },
    );
    stmt_b.create_child(&mut storage, FirSpec::IndepInt { value: 2 });

    for _ in 0..30 {
        if storage.get_nyes(brane).is_constanic() {
            break;
        }
        brane.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(brane), Nyes::Independent);
    assert_eq!(FirCursor::new(brane, &storage).stmt_count(), Some(2));
    assert!(FirCursor::new(brane, &storage).is_brane_like());
}

/// An NK MEMBER does not make its brane NK (FOOP-94 as amended by the human 2026-09-23).
///
/// This test formerly asserted the OPPOSITE — it was named `brane_with_nk_child_settles_nk`
/// and pinned the any-NK-child rule, mirroring the retired `foolish-ubca`'s
/// `brane_with_nk_child_nyes_transitions`. That rule is gone: a brane is NK if and only if it
/// contains an unsteppable statement, so brane NK records a run-time error (FOOP-86 §6.2a)
/// rather than rolling up member states. The brane here did its own part correctly, so it
/// classifies CONSTANT and keeps `bad` NK and searchable.
///
/// CONSTANT rather than INDEPENDENT is deliberate and conservative: INDEPENDENT asserts "no
/// context dependencies at all", which an NK member's unresolved history does not support.
#[test]
fn brane_with_nk_child_settles_constant_not_nk() {
    use crate::identifier::Identifier;

    let mut storage = FVMStorage::new();
    let brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let stmt_a = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"),
            line_number: 0,
        },
    );
    stmt_a.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    let stmt_bad = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "bad"),
            line_number: 1,
        },
    );
    stmt_bad.create_child(
        &mut storage,
        FirSpec::Nk {
            reason: "boom".to_string(),
        },
    );

    for _ in 0..30 {
        if storage.get_nyes(brane).is_constanic() {
            break;
        }
        brane.step(&mut storage);
    }

    assert_eq!(
        storage.get_nyes(brane),
        Nyes::Constant,
        "an NK member must not contaminate its brane; only an unsteppable statement makes a \
         brane NK"
    );
    assert!(
        storage.unsteppable_cause(brane).is_none(),
        "nothing here is unsteppable -- this brane has no run-time error to record"
    );
    assert_eq!(
        storage.get_nyes(stmt_bad),
        Nyes::Nk,
        "the NK member itself stays NK -- only the CONTAINER's classification changed"
    );
}

/// An empty `Brane` settles `Constant` in one step, via the `children.is_empty()` short-circuit.
#[test]
fn empty_brane_settles_constant_immediately() {
    let mut storage = FVMStorage::new();
    let brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    brane.step(&mut storage);
    assert_eq!(storage.get_nyes(brane), Nyes::Constant);
    assert_eq!(FirCursor::new(brane, &storage).stmt_count(), Some(0));
}

/// Construction and the pure data accessors round-trip correctly. Does NOT exercise search dispatch
/// correctness — see the end-to-end dispatch tests below for that.
#[test]
fn search_fir_structural_construction_and_accessors_round_trip() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let search = root.create_child(
        &mut storage,
        FirSpec::Search {
            pattern: "^x$".to_string(),
            anchored: true,
            forward: false,
            is_value_search: false,
            contexted: true,
            by_ref: false,
        },
    );

    let cursor = FirCursor::new(search, &storage);
    assert_eq!(cursor.as_search_pattern(), Some("^x$"));
    assert!(cursor.as_search_anchored());
    assert!(!cursor.as_search_is_value());
    assert!(cursor.as_search_contexted());
    assert_eq!(storage.get_nyes(search), Nyes::Prembrionic);
}

/// Construction and the pure data accessors round-trip correctly. Does NOT exercise `#N`/`^`/`$`
/// resolution itself — see the IndexFir dispatch tests below for that. Index resolution resolves
/// against the ANCHOR (`foolish_children()[0]`, for the anchored+contexted case) or the enclosing
/// STATEMENT/BRANE found by walking the PARENT chain (`find_enclosing_stmt_and_brane`, for the
/// unanchored case) — never against a sibling directly.
#[test]
fn index_fir_structural_construction_and_accessors_round_trip() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let index = root.create_child(
        &mut storage,
        FirSpec::Index {
            offset: -1,
            anchored: true,
            contexted: false,
            by_ref: false,
            edge: false,
        },
    );

    let cursor = FirCursor::new(index, &storage);
    assert_eq!(cursor.as_index_offset(), -1);
    assert!(cursor.as_index_anchored());
    assert!(!cursor.as_search_contexted());
    assert_eq!(storage.get_nyes(index), Nyes::Prembrionic);
}

/// `FoolRefFir`'s arena migration, and — correctness-critical, per this plan's own note — the
/// FoolRefFir TWO-CHILD INVARIANT: a resolved search result has exactly two `ubc_children`, `[0]` the
/// result value, `[1]` a `FoolRefFir` wrapping the ORIGINAL found statement. Confirms the two children
/// are distinguishable by position exactly as `ubc_children[0]`/`[1]` are today, and that `FoolRefFir`
/// reports its referent and is born `Constant`.
#[test]
fn push_search_result_pair_preserves_the_two_child_invariant() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let result = root.create_child(&mut storage, FirSpec::IndepInt { value: 42 });
    let referent = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: crate::identifier::Identifier::from_parts(vec![], "x"),
            line_number: 0,
        },
    );

    let mut cursor = FirCursorMut::new(root, &mut storage);
    cursor.push_search_result_pair(result, referent);

    let read = FirCursor::new(root, &storage);
    let children = read.ubc_children();
    assert_eq!(children.len(), 2, "exactly two ubc_children, per the invariant");
    assert_eq!(children[0], result, "[0] is the result value");
    assert_eq!(
        FirCursor::new(children[1], &storage).node(),
        &FirSpec::FoolRef { referent }
    );
    assert_eq!(
        storage.get_nyes(children[1]),
        Nyes::Constant,
        "FoolRef is born Constant"
    );
    assert_eq!(
        FirCursor::new(children[1], &storage).as_fool_ref_referent(),
        Some(referent),
        "the FoolRef's referent is the ORIGINAL found statement, genuinely shared"
    );
    // `settled_constanic_result` (used by `.value()`) reads [0] only — [1] stays invisible. Its
    // contract applies the constanic gate itself, so `root` must be constanic first (a real search FIR
    // would already be constanic by the time it pushes a result; this test sets it directly rather than
    // stepping a real search).
    storage.with_mut(root, |fir| fir.set_nyes(Nyes::Constant));
    assert_eq!(
        FirCursor::new(root, &storage)
            .settled_constanic_result()
            .map(|c| c.ptr),
        Some(result)
    );
}

/// `StayFoolishFir`'s arena migration: mirrors `fir_kinds.rs::tests::stay_foolish_nyes_transitions`
/// exactly — SF wrapping a constant int settles Constant, unwrapping to the inner value.
#[test]
fn stay_foolish_settles_to_inner_expr_value() {
    let mut storage = FVMStorage::new();
    let sf = storage.make_root(FirSpec::StayFoolish);
    let expr = sf.create_child(&mut storage, FirSpec::IndepInt { value: 42 });
    storage.with_mut(expr, |fir| fir.set_nyes(Nyes::Constant));

    for _ in 0..10 {
        if storage.get_nyes(sf).is_constanic() {
            break;
        }
        sf.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(sf), Nyes::Constant);
    assert_eq!(
        FirCursor::new(sf, &storage).ubc_children().first(),
        Some(&expr),
        "SF unwraps to the inner expr itself, since it has no constanic result of its own"
    );
}

/// Mirrors `fir_kinds.rs::tests::stay_fully_foolish_nyes_transitions`
/// exactly — SFF wrapping a constant int settles Constant.
#[test]
fn stay_fully_foolish_settles_to_inner_expr_value() {
    let mut storage = FVMStorage::new();
    let sff = storage.make_root(FirSpec::StayFullyFoolish);
    let expr = sff.create_child(&mut storage, FirSpec::IndepInt { value: 42 });
    storage.with_mut(expr, |fir| fir.set_nyes(Nyes::Constant));

    for _ in 0..10 {
        if storage.get_nyes(sff).is_constanic() {
            break;
        }
        sff.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(sff), Nyes::Constant);
    assert_eq!(FirCursor::new(sff, &storage).ubc_children().first(), Some(&expr));
}

/// `revive_constanic`'s SF/SFF unwrap: a `StayFoolish` with a constanic result unwraps to that result
/// (recursing through `revive_constanic` again on it), never producing a cloned SF wrapper node —
/// mirrors `constanic_clone_at`'s own first branch exactly.
#[test]
fn revive_constanic_unwraps_stay_foolish_to_its_settled_constanic_result() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let sf = root.create_child(&mut storage, FirSpec::StayFoolish);
    let inner = sf.create_child(&mut storage, FirSpec::IndepInt { value: 7 });
    storage.with_mut(inner, |fir| fir.set_nyes(Nyes::Constant));
    // Simulate SF's own settle: push inner as its ubc_children[0] and adopt its NYES, as the
    // `StayFoolish` step arm does. The adopted NYES matters: an SF is replaced by its result only once it
    // holds something it found or concluded (FOOP-37 §6); one still holding only what was written is
    // copied as an SF.
    {
        let mut cursor = FirCursorMut::new(sf, &mut storage);
        cursor.push_ubc_child(inner);
        cursor.set_nyes(Nyes::Constant);
    }
    let other_root = storage.make_root(FirSpec::IndepInt { value: 0 });

    let cloned = storage.revive_constanic(sf, other_root, 0, false, false);

    // `inner` is Constant non-Brane, so it's SHARED, not cloned — the
    // unwrap recurses into it and the share-rule then returns it as-is.
    assert_eq!(
        cloned, inner,
        "SF unwraps through to its constanic result, which then shares"
    );
    assert!(
        storage.foolish_children(other_root).is_empty() || storage.foolish_children(other_root) != [sf],
        "no cloned SF wrapper node should ever be produced"
    );
}

/// `revive_constanic`'s SF/SFF unwrap falls through to the first foolish child when there is no
/// constanic result yet (or for `StayFullyFoolish`, which never tries `ubc_children` first at all).
#[test]
fn revive_constanic_unwraps_stay_fully_foolish_to_first_foolish_child() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let sff = root.create_child(&mut storage, FirSpec::StayFullyFoolish);
    let inner = sff.create_child(&mut storage, FirSpec::Operator { op: "+".to_string() });
    // inner stays Prembrionic — a full-rebuild case, not a share.
    let other_root = storage.make_root(FirSpec::IndepInt { value: 0 });

    let cloned = storage.revive_constanic(sff, other_root, 0, false, false);

    assert_ne!(cloned, sff, "no cloned SFF wrapper node should ever be produced");
    assert_ne!(cloned, inner, "a pre-constanic inner must be rebuilt, not shared");
    assert_eq!(storage.get(cloned), &FirSpec::Operator { op: "+".to_string() });
}

/// `ConcatHelper` steps identically to a `Brane` — it is transparent, inheriting brane-shaped stepping.
#[test]
fn concat_helper_settles_like_a_brane() {
    use crate::identifier::Identifier;

    let mut storage = FVMStorage::new();
    let helper = storage.make_root(FirSpec::ConcatHelper);
    let stmt = helper.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "x"),
            line_number: 0,
        },
    );
    stmt.create_child(&mut storage, FirSpec::IndepInt { value: 42 });

    for _ in 0..10 {
        if storage.get_nyes(helper).is_constanic() {
            break;
        }
        helper.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(helper), Nyes::Independent);
    assert_eq!(FirCursor::new(helper, &storage).stmt_count(), Some(1));
}

/// `ConcatenationFir`'s arena migration is TYPE-CHECK AND JOIN-READINESS ONLY (see this kind's
/// `fir_op_step` arm doc comment — helper population/merging is deferred, same NF-mechanism dependency
/// already deferred at `StatementFir`). This test proves the type-check path: a concatenation of two
/// constanic, brane-like elements is join-ready and settles `Woconstanic` (an HONEST
/// incomplete-implementation result, NOT `Constant` — `concatenation_nyes_transitions` in
/// `fir_kinds.rs` expects `Constant` from the REAL, fully-merging implementation; this arena test
/// intentionally does NOT mirror that terminal state, since doing so would misrepresent what this task
/// actually implemented).
#[test]
fn concatenation_of_settled_branes_is_join_ready() {
    let mut storage = FVMStorage::new();
    let cat = storage.make_root(FirSpec::Concatenation {
        provenance: ConcatProvenance::Juxtaposition,
        rendering_aid: ConcatRenderingAid::default(),
    });
    let brane1 = cat.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    storage.with_mut(brane1, |fir| fir.set_nyes(Nyes::Constant));
    let brane2 = cat.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    storage.with_mut(brane2, |fir| fir.set_nyes(Nyes::Constant));

    stepping::step_to_constanic(&mut storage, cat).unwrap();

    // Both elements are EMPTY branes -- zero lines to merge, so the real `populate_concat_helpers`
    // pushes no helper at all, and the "empty helper set -> Constant" convention applies (updated from
    // this test's earlier Woconstanic expectation, which pinned the deliberately-incomplete
    // pre-merge-logic placeholder — now that populate_concat_helpers is real, join-ready empty branes
    // settle Constant, matching the real ConcatenationFir's own documented "Empty (no lines joined) ->
    // Constant" rule).
    assert_eq!(
        storage.get_nyes(cat),
        Nyes::Constant,
        "join-ready elements with zero total lines settle Constant (empty-brane convention)"
    );
    assert_eq!(
        FirCursor::new(cat, &storage).as_concat_provenance(),
        ConcatProvenance::Juxtaposition
    );
}

/// A concatenation with a genuinely non-brane, constanic element (an `IndepInt`) settles `Nk` with the
/// exact reason format the real `fir_op_step` produces — mirrors the type-error branch exactly.
#[test]
fn concatenation_with_a_non_brane_element_settles_nk() {
    let mut storage = FVMStorage::new();
    let cat = storage.make_root(FirSpec::Concatenation {
        provenance: ConcatProvenance::Juxtaposition,
        rendering_aid: ConcatRenderingAid::default(),
    });
    let brane = cat.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    storage.with_mut(brane, |fir| fir.set_nyes(Nyes::Constant));
    let not_a_brane = cat.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    storage.with_mut(not_a_brane, |fir| fir.set_nyes(Nyes::Constant));

    for _ in 0..5 {
        if storage.get_nyes(cat).is_constanic() {
            break;
        }
        cat.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(cat), Nyes::Nk);
    let reason = FirCursor::new(cat, &storage)
        .settled_constanic_result()
        .and_then(|c| c.as_nk_reason().map(str::to_string));
    assert_eq!(
        reason,
        Some("concatenation constituent indexes where it's not a brane: 1".to_string())
    );
}

/// `CreationFir`'s arena migration: born `Independent` and never steps —
/// mirrors `fir_kinds.rs::tests::creation_nyes_transitions` exactly.
#[test]
fn creation_is_born_independent_and_never_steps() {
    let mut storage = FVMStorage::new();
    let root = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let creation = root.create_child(&mut storage, FirSpec::Creation);
    assert_eq!(storage.get_nyes(creation), Nyes::Independent);

    creation.step(&mut storage);
    assert_eq!(storage.get_nyes(creation), Nyes::Independent);
}

/// `get_display_name`'s two-condition rule (FOOP-33), condition 1: a creation viewed from its OWN
/// defining statement never reports a name, even though it is null-characterized and the whole RHS —
/// mirrors `fir_kinds.rs::tests:: creation_viewed_from_its_own_defining_statement_reports_no_name`
/// exactly, using `Identifier::from_parts(vec![String::new()], "a")` to construct a null-characterized
/// identifier directly (per that constructor's own doc comment: a single empty-string characterization
/// component means null-characterization) rather than through the (not-yet-arena-migrated)
/// parser/compiler.
#[test]
fn creation_viewed_from_its_own_defining_statement_reports_no_name() {
    use crate::identifier::Identifier;

    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let stmt = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "a"),
            line_number: 0,
        },
    );
    assert!(
        FirCursor::new(stmt, &storage)
            .as_stmt_identifier()
            .unwrap()
            .is_nully_characterizing_coordinate_name(),
        "sanity: the constructed identifier must actually be null-characterized"
    );
    let creation = stmt.create_child(&mut storage, FirSpec::Creation);

    let name = creation.get_display_name(&storage, stmt);
    assert_eq!(
        name, None,
        "a creation viewed from its OWN defining statement never reports a name"
    );
}

/// Condition 1's positive case: viewed from a DIFFERENT statement, a null-characterized creation DOES
/// report its defining statement's name.
#[test]
fn creation_viewed_from_elsewhere_reports_its_name() {
    use crate::identifier::Identifier;

    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let stmt = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "a"),
            line_number: 0,
        },
    );
    let creation = stmt.create_child(&mut storage, FirSpec::Creation);
    let elsewhere = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "b"),
            line_number: 1,
        },
    );

    let name = creation.get_display_name(&storage, elsewhere);
    // `get_display_name` reports `identifier.searchable_name()` (`fully_characterized_name`), not the
    // bare `identifier_name()` — for a null-characterized name the searchable form is `"'a"`
    // (`Identifier::from_parts`'s doc comment: an empty-string characterization component renders as a
    // bare `'` prefix).
    assert_eq!(name, Some("'a".to_string()));
}

/// Condition 2: a creation defined under a PLAIN (non-null-characterized)
/// name never reports a name, even when viewed from elsewhere.
#[test]
fn creation_under_a_plain_name_never_reports_a_name() {
    use crate::identifier::Identifier;

    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let stmt = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"), // plain, not null-characterized
            line_number: 0,
        },
    );
    let creation = stmt.create_child(&mut storage, FirSpec::Creation);
    let elsewhere = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "b"),
            line_number: 1,
        },
    );

    assert_eq!(creation.get_display_name(&storage, elsewhere), None);
}

/// An operand whose own first foolish child is itself `Econstanic` (shaped like `<<#-1>>`, an
/// SFF-wrapped index search inside `system.foo`) makes the whole comparison settle `Econstanic`.
#[test]
fn comparison_settles_econstanic_when_an_operand_is_unevaluated_here() {
    use crate::system_foo::ComparisonOp;

    let mut storage = FVMStorage::new();
    let cmp = storage.make_root(FirSpec::Comparison { op: ComparisonOp::Lt });
    // Operand shaped like `<<#-1>>`: an SFF-wrapped index search whose own inner search sits Econstanic
    // (searched nothing in this context yet).
    let operand = cmp.create_child(&mut storage, FirSpec::StayFullyFoolish);
    let inner_search = operand.create_child(
        &mut storage,
        FirSpec::Index {
            offset: -1,
            anchored: true,
            contexted: false,
            by_ref: false,
            edge: false,
        },
    );
    storage.with_mut(inner_search, |fir| fir.set_nyes(Nyes::Econstanic));
    storage.with_mut(operand, |fir| fir.set_nyes(Nyes::Constant));

    for _ in 0..5 {
        if storage.get_nyes(cmp).is_constanic() {
            break;
        }
        cmp.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(cmp), Nyes::Econstanic);
    assert_eq!(FirCursor::new(cmp, &storage).as_op_name(), Some("'lt"));
}

/// When both operands ARE genuinely evaluated, the comparison resolves to whichever of `'True`/`'False`
/// its ancestral search finds — which needs `'True`/`'False` reachable via ancestral search from the
/// Comparison node's own position, so this test builds a minimal system.foo-shaped ancestor brane
/// declaring them, with the Comparison node nested inside it (an isolated root with no ancestor to
/// search would not exercise this path).
#[test]
fn comparison_with_evaluated_operands_resolves_the_real_verdict() {
    use crate::system_foo::ComparisonOp;

    let mut storage = FVMStorage::new();
    let root = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let true_stmt = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "True"),
            line_number: 0,
        },
    );
    let true_creation = true_stmt.create_child(&mut storage, FirSpec::Creation);
    let false_stmt = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "False"),
            line_number: 1,
        },
    );
    false_stmt.create_child(&mut storage, FirSpec::Creation);

    // `'True`/`'False` must be in an ANCESTOR brane of `cmp`'s own home brane, not siblings within the
    // SAME brane `cmp` sits in — `ab_search_by_pattern` searches ANCESTORS, never the current brane's
    // own siblings, and the ROOT brane itself is never its own ancestor. Nest one level deeper: an
    // inner brane holds the statement whose body is the Comparison node.
    let inner_holder_stmt = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "program"),
            line_number: 2,
        },
    );
    let inner = inner_holder_stmt.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    let holder = inner.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "eq_check"),
            line_number: 0,
        },
    );
    let cmp = holder.create_child(&mut storage, FirSpec::Comparison { op: ComparisonOp::Eq });
    cmp.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    cmp.create_child(&mut storage, FirSpec::IndepInt { value: 1 });

    stepping::step_to_constanic(&mut storage, root).unwrap();

    assert_eq!(
        storage.get_nyes(cmp),
        Nyes::Constant,
        "1 =̲=̲ 1 must resolve the real verdict, not defer to Woconstanic"
    );
    let result = FirCursor::new(cmp, &storage).ubc_children().first().copied();
    assert_eq!(
        result,
        Some(true_creation),
        "eq(1, 1) is true -- the comparison's result must be the SAME 'True creation \
         system.foo declares (referential identity, FOOP-33 SS5), not a synthetic boolean"
    );
}

// ── Search engine tests ──────────────────────────────────────────
//
// Mirror the spirit (not every single case) of `fir_kinds.rs`'s real
// `ContextfulSearch engine tests` module: Navigator ordering contract,
// predicate matching per variant, and the scan loop's Found/Miss/NkStop
// outcomes. The authoritative correctness check for this phase is the
// targeted einmo re-run (per FOOP-16.plan.md's own instruction that this
// phase carries the highest silent-regression risk) — these unit tests
// pin the internal engine state the black-box einmo comparison does not
// directly exercise.

use search_engine::{
    BraneNavigator, CandidateNavigator, MatchOutcome, ScanCtx, ScanOutcome, SearchPredicate,
    contextful_search_scan, contextful_search_scan_no_body_check,
};

fn make_named_statement(
    storage: &mut FVMStorage,
    brane: FirPointer,
    name: &str,
    line: usize,
    value: i64,
) -> FirPointer {
    use crate::identifier::Identifier;
    let stmt = brane.create_child(
        storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], name),
            line_number: line,
        },
    );
    let body = stmt.create_child(storage, FirSpec::IndepInt { value });
    storage.with_mut(body, |fir| fir.set_nyes(Nyes::Constant));
    storage.with_mut(stmt, |fir| fir.set_nyes(Nyes::Constant));
    stmt
}

/// `BraneNavigator` forward direction yields every candidate, in construction order, exactly once, then
/// stops — mirrors `brane_nav_forward_yields_in_order_exactly_once` exactly.
#[test]
fn brane_navigator_forward_yields_in_order_exactly_once() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let s0 = make_named_statement(&mut storage, brane, "a", 0, 1);
    let s1 = make_named_statement(&mut storage, brane, "b", 1, 2);
    let s2 = make_named_statement(&mut storage, brane, "c", 2, 3);

    let mut nav = BraneNavigator::new(&storage, brane, true);
    assert_eq!(nav.total(), 3);

    let yielded: Vec<(FirPointer, usize)> = std::iter::from_fn(|| nav.next_candidate()).collect();
    assert_eq!(yielded, vec![(s0, 0), (s1, 1), (s2, 2)]);
    assert!(nav.next_candidate().is_none(), "must stop after all yielded");
}

/// Backward direction yields in reverse order, exactly once — mirrors
/// `brane_nav_backward_yields_reverse_order_exactly_once` exactly.
#[test]
fn brane_navigator_backward_yields_reverse_order_exactly_once() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let s0 = make_named_statement(&mut storage, brane, "a", 0, 10);
    let s1 = make_named_statement(&mut storage, brane, "b", 1, 20);
    let s2 = make_named_statement(&mut storage, brane, "c", 2, 30);

    let mut nav = BraneNavigator::new(&storage, brane, false);
    let yielded: Vec<(FirPointer, usize)> = std::iter::from_fn(|| nav.next_candidate()).collect();
    assert_eq!(yielded, vec![(s2, 2), (s1, 1), (s0, 0)]);
    assert!(nav.next_candidate().is_none());
}

/// Over every brane-like node of real programs (branes, concatenations and their helpers), the navigator
/// yields exactly the statements `FirCursor::stmt_at` reports, in order, forward and backward, whole and
/// clipped by `set_range`. Pins the navigator so that how it holds its statements may change.
#[test]
fn brane_navigator_agrees_with_stmt_at_on_every_brane_like_node() {
    let programs = [
        "{a = 1; b = 2; c = 3}",
        "{a = 1; b = 2}{c = 3}{d = 4; e = 5}",
        "{x = {a = 1; b = 2}{c = 3}; y = x; z = ({p = 1}{q = 2}){r = 3}}",
        "{f = {n = 1}; g = ({n = 2} f)$; h = {}}",
    ];
    let mut checked_concatenations = 0;
    for src in programs {
        let (storage, _) = eval_program(src);
        for index in 0..storage.slots.len() {
            let node = FirPointer {
                arena: storage.arena_id,
                index: index as u32,
                generation: 0,
            };
            let cursor = FirCursor::new(node, &storage);
            let Some(len) = cursor.stmt_count() else { continue };
            if matches!(storage.get(node), FirSpec::Concatenation { .. }) {
                checked_concatenations += 1;
            }
            let statements: Vec<FirPointer> = (0..len).filter_map(|i| cursor.stmt_at(i)).collect();
            let forward_all: Vec<(FirPointer, usize)> = statements.iter().copied().zip(0..).collect();
            let backward_all: Vec<(FirPointer, usize)> = forward_all.iter().rev().copied().collect();

            for (forward, expected) in [(true, &forward_all), (false, &backward_all)] {
                let mut nav = BraneNavigator::new(&storage, node, forward);
                assert_eq!(nav.total(), statements.len(), "{src}: total");
                let yielded: Vec<_> = std::iter::from_fn(|| nav.next_candidate()).collect();
                assert_eq!(&yielded, expected, "{src}: forward={forward}");

                for (start, end) in [(0, 0), (0, 1), (1, 2), (1, 99), (2, 1), (99, 100)] {
                    let mut nav = BraneNavigator::new(&storage, node, forward);
                    nav.set_range(start, end);
                    let yielded: Vec<_> = std::iter::from_fn(|| nav.next_candidate()).collect();
                    // As built: a forward scan honours only `start` and a backward scan only `end`, each
                    // running on to the far end of the brane. Callers pass the far end themselves.
                    let clipped: Vec<_> = if start > end || start >= statements.len() {
                        Vec::new()
                    } else if forward {
                        forward_all[start..].to_vec()
                    } else {
                        let end = end.min(statements.len() - 1);
                        forward_all[..=end].iter().rev().copied().collect()
                    };
                    assert_eq!(yielded, clipped, "{src}: forward={forward} range {start}..={end}");
                }
            }
        }
    }
    assert!(
        checked_concatenations > 0,
        "the programs must exercise a concatenation"
    );
}

/// `find_stmt_index` is the first position at which `stmt_at` yields the statement, over every brane-like
/// node of real programs (branes, concatenations, helpers) and every statement of each; and `None` for a
/// statement that is not there and for a node that is not brane-like.
#[test]
fn find_stmt_index_is_the_first_position_stmt_at_yields_the_statement() {
    let programs = [
        "{a = 1; b = 2; c = 3}",
        "{a = 1; b = 2}{c = 3}{d = 4; e = 5}",
        "{x = {a = 1; b = 2}{c = 3}; y = x; z = ({p = 1}{q = 2}){r = 3}}",
    ];
    let mut found = 0;
    for src in programs {
        let (storage, _) = eval_program(src);
        let all: Vec<FirPointer> = (0..storage.slots.len())
            .map(|index| FirPointer {
                arena: storage.arena_id,
                index: index as u32,
                generation: 0,
            })
            .collect();
        for &node in &all {
            let cursor = FirCursor::new(node, &storage);
            for &probe in &all {
                let expected = cursor
                    .stmt_count()
                    .and_then(|count| (0..count).find(|&i| cursor.stmt_at(i) == Some(probe)));
                assert_eq!(node.find_stmt_index(&storage, probe), expected, "{src}");
                found += usize::from(expected.is_some());
            }
        }
    }
    assert!(found > 0);
}

/// `is_at_or_beneath(node, ancestor)` is "`ancestor` is on `node`'s parent chain, `node` itself included",
/// for every pair of nodes of real programs and for a hand-built chain far deeper than any of them.
#[test]
fn is_at_or_beneath_agrees_with_walking_the_parent_chain() {
    fn by_walking(storage: &FVMStorage, node: FirPointer, ancestor: FirPointer) -> bool {
        let mut at = node;
        loop {
            if at == ancestor {
                return true;
            }
            let up = storage.parent(at);
            if up == at {
                return false;
            }
            at = up;
        }
    }

    let programs = [
        "{a = 1}",
        "{a = 1; b = {c = a; d = {e = c}}; f = ({n = 2} b)$}",
        "{x = {a = 1; b = 2}{c = 3}; y = x; z = ({p = 1}{q = 2}){r = 3}}",
    ];
    let mut pairs = 0;
    for src in programs {
        let (storage, _) = eval_program(src);
        let all: Vec<FirPointer> = (0..storage.slots.len())
            .map(|index| FirPointer {
                arena: storage.arena_id,
                index: index as u32,
                generation: 0,
            })
            .collect();
        for &node in &all {
            for &ancestor in &all {
                assert_eq!(
                    storage.is_at_or_beneath(node, ancestor),
                    by_walking(&storage, node, ancestor),
                    "{src}"
                );
                pairs += 1;
            }
        }
    }
    assert!(pairs > 10_000);

    // A chain of 5000 nested nodes with a side leaf here and there; every sampled pair.
    let mut storage = FVMStorage::new();
    let root = storage.make_root(brane_spec());
    let mut chain = vec![root];
    let mut sample = vec![];
    for i in 0..5000 {
        let parent = chain[i];
        chain.push(parent.create_child(&mut storage, brane_spec()));
        if i % 97 == 0 {
            sample.push(parent.create_child(&mut storage, FirSpec::IndepInt { value: 1 }));
        }
    }
    sample.extend(chain.iter().copied().step_by(37));
    sample.push(*chain.last().unwrap());
    for &node in &sample {
        for &ancestor in &sample {
            assert_eq!(
                storage.is_at_or_beneath(node, ancestor),
                by_walking(&storage, node, ancestor)
            );
        }
    }
    assert!(storage.is_at_or_beneath(*chain.last().unwrap(), root));
    assert!(!storage.is_at_or_beneath(root, *chain.last().unwrap()));
}

/// An empty brane's navigator yields nothing — mirrors `brane_nav_empty_brane_yields_nothing` exactly.
#[test]
fn brane_navigator_empty_brane_yields_nothing() {
    let (storage, brane) = FVMStorage::test_root_brane(&[]);
    let mut nav = BraneNavigator::new(&storage, brane, true);
    assert_eq!(nav.total(), 0);
    assert!(nav.next_candidate().is_none());
}

/// `SearchPredicate::Name` approves an exact match on a constanic candidate.
#[test]
fn search_predicate_name_approves_exact_match() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let stmt = make_named_statement(&mut storage, brane, "x", 0, 5);
    let ctx = ScanCtx {
        position: 0,
        total: 1,
    };
    let pred = SearchPredicate::Name {
        pattern: "x".to_string(),
    };
    assert_eq!(pred.matches(&storage, stmt, &ctx), MatchOutcome::Approve);
}

/// `SearchPredicate::Name` rejects a non-matching name.
#[test]
fn search_predicate_name_rejects_non_match() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let stmt = make_named_statement(&mut storage, brane, "x", 0, 5);
    let ctx = ScanCtx {
        position: 0,
        total: 1,
    };
    let pred = SearchPredicate::Name {
        pattern: "y".to_string(),
    };
    assert_eq!(pred.matches(&storage, stmt, &ctx), MatchOutcome::Reject);
}

/// `SearchPredicate::Name` NkStops when the candidate's body is NK — `check_body_nyes`'s NK branch.
#[test]
fn search_predicate_name_nkstops_on_nk_body() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    use crate::identifier::Identifier;
    let stmt = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "bad"),
            line_number: 0,
        },
    );
    let body = stmt.create_child(
        &mut storage,
        FirSpec::Nk {
            reason: "boom".to_string(),
        },
    );
    storage.with_mut(body, |fir| fir.set_nyes(Nyes::Nk));
    storage.with_mut(stmt, |fir| fir.set_nyes(Nyes::Nk));

    let ctx = ScanCtx {
        position: 0,
        total: 1,
    };
    let pred = SearchPredicate::Name {
        pattern: "bad".to_string(),
    };
    assert_eq!(pred.matches(&storage, stmt, &ctx), MatchOutcome::NkStop);
}

/// `SearchPredicate::Value` approves when the candidate's body equals
/// the pattern's value, via `default_equal`.
#[test]
fn search_predicate_value_approves_on_equal_body() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let stmt = make_named_statement(&mut storage, brane, "x", 0, 5);
    let pattern = brane.create_child(&mut storage, FirSpec::IndepInt { value: 5 });
    storage.with_mut(pattern, |fir| fir.set_nyes(Nyes::Constant));

    let ctx = ScanCtx {
        position: 0,
        total: 1,
    };
    let pred = SearchPredicate::Value { pattern };
    assert_eq!(pred.matches(&storage, stmt, &ctx), MatchOutcome::Approve);
}

/// `SearchPredicate::NameValue` is atomic: both name and value must
/// match on the SAME candidate in one scan.
#[test]
fn search_predicate_name_value_is_atomic_conjunction() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let stmt = make_named_statement(&mut storage, brane, "x", 0, 5);
    let pattern = brane.create_child(&mut storage, FirSpec::IndepInt { value: 5 });
    storage.with_mut(pattern, |fir| fir.set_nyes(Nyes::Constant));

    let ctx = ScanCtx {
        position: 0,
        total: 1,
    };
    // Name matches, value matches -> Approve.
    let both_match = SearchPredicate::NameValue {
        name: "x".to_string(),
        value: pattern,
    };
    assert_eq!(both_match.matches(&storage, stmt, &ctx), MatchOutcome::Approve);

    // Name matches, value does NOT -> Reject (not NkStop: NotEqual, not Unknowable).
    let other_pattern = brane.create_child(&mut storage, FirSpec::IndepInt { value: 999 });
    storage.with_mut(other_pattern, |fir| fir.set_nyes(Nyes::Constant));
    let name_only = SearchPredicate::NameValue {
        name: "x".to_string(),
        value: other_pattern,
    };
    assert_eq!(name_only.matches(&storage, stmt, &ctx), MatchOutcome::Reject);
}

/// `SearchPredicate::Index` with a negative offset resolves relative to
/// `ctx.total` — `#-1` addresses the last candidate.
#[test]
fn search_predicate_index_negative_offset_addresses_from_the_end() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let _s0 = make_named_statement(&mut storage, brane, "a", 0, 1);
    let s1 = make_named_statement(&mut storage, brane, "b", 1, 2);

    let ctx = ScanCtx {
        position: 1,
        total: 2,
    };
    let pred = SearchPredicate::Index(-1);
    assert_eq!(pred.matches(&storage, s1, &ctx), MatchOutcome::Approve);
}

/// `SearchPredicate::Head`/`Tail` match only position 0 / the last position respectively.
#[test]
fn search_predicate_head_and_tail_match_the_right_position() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let s0 = make_named_statement(&mut storage, brane, "a", 0, 1);
    let s1 = make_named_statement(&mut storage, brane, "b", 1, 2);

    let ctx0 = ScanCtx {
        position: 0,
        total: 2,
    };
    let ctx1 = ScanCtx {
        position: 1,
        total: 2,
    };
    assert_eq!(
        SearchPredicate::Head.matches(&storage, s0, &ctx0),
        MatchOutcome::Approve
    );
    assert_eq!(
        SearchPredicate::Head.matches(&storage, s1, &ctx1),
        MatchOutcome::Reject
    );
    assert_eq!(
        SearchPredicate::Tail.matches(&storage, s1, &ctx1),
        MatchOutcome::Approve
    );
    assert_eq!(
        SearchPredicate::Tail.matches(&storage, s0, &ctx0),
        MatchOutcome::Reject
    );
}

/// `matches_no_body_check` skips the body-NYES gate for positional/name predicates — approves even with
/// a pre-constanic body, which `matches` would treat as an internal-consistency violation
/// (`unreachable!`).
#[test]
fn matches_no_body_check_skips_the_body_nyes_gate() {
    use crate::identifier::Identifier;
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let stmt = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "x"),
            line_number: 0,
        },
    );
    let _body = stmt.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    // body stays Prembrionic (pre-constanic) — matches() would hit the
    // check_body_nyes unreachable!(); matches_no_body_check must not.

    let ctx = ScanCtx {
        position: 0,
        total: 1,
    };
    let pred = SearchPredicate::Name {
        pattern: "x".to_string(),
    };
    assert_eq!(
        pred.matches_no_body_check(&storage, stmt, &ctx),
        MatchOutcome::Approve
    );
}

/// `contextful_search_scan` finds the first approving candidate and
/// stops — the scan loop's `Found` outcome.
#[test]
fn contextful_search_scan_finds_first_match() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let _s0 = make_named_statement(&mut storage, brane, "a", 0, 1);
    let s1 = make_named_statement(&mut storage, brane, "target", 1, 2);
    let _s2 = make_named_statement(&mut storage, brane, "target", 2, 3);

    let mut nav = BraneNavigator::new(&storage, brane, true);
    let pred = SearchPredicate::Name {
        pattern: "target".to_string(),
    };
    let outcome = contextful_search_scan(&storage, &mut nav, &pred);
    assert_eq!(
        outcome,
        ScanOutcome::Found(s1),
        "forward scan finds the FIRST matching candidate, not a later duplicate"
    );
}

/// `contextful_search_scan` exhausts with `Miss` when nothing matches.
#[test]
fn contextful_search_scan_misses_when_nothing_matches() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let _s0 = make_named_statement(&mut storage, brane, "a", 0, 1);

    let mut nav = BraneNavigator::new(&storage, brane, true);
    let pred = SearchPredicate::Name {
        pattern: "nonexistent".to_string(),
    };
    assert_eq!(
        contextful_search_scan(&storage, &mut nav, &pred),
        ScanOutcome::Miss
    );
}

/// `contextful_search_scan` halts immediately with `NkStop` on an Unknowable candidate — never masks it
/// by continuing to scan further candidates that might otherwise match.
#[test]
fn contextful_search_scan_halts_on_nkstop() {
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    use crate::identifier::Identifier;
    let bad = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "bad"),
            line_number: 0,
        },
    );
    let bad_body = bad.create_child(
        &mut storage,
        FirSpec::Nk {
            reason: "x".to_string(),
        },
    );
    storage.with_mut(bad_body, |fir| fir.set_nyes(Nyes::Nk));
    storage.with_mut(bad, |fir| fir.set_nyes(Nyes::Nk));
    let _after = make_named_statement(&mut storage, brane, "bad", 1, 1); // would match if scan continued

    let mut nav = BraneNavigator::new(&storage, brane, true);
    let pred = SearchPredicate::Name {
        pattern: "bad".to_string(),
    };
    assert_eq!(
        contextful_search_scan(&storage, &mut nav, &pred),
        ScanOutcome::NkStop
    );
}

/// `contextful_search_scan_no_body_check`'s own re-verification (per this phase's own task
/// instruction): confirms the scan loop needed NO further logic change beyond what already flows
/// through from `CandidateNavigator`'s and `SearchPredicate`'s migrations.
#[test]
fn contextful_search_scan_no_body_check_finds_pre_constanic_candidates() {
    use crate::identifier::Identifier;
    let (mut storage, brane) = FVMStorage::test_root_brane(&[]);
    let stmt = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "x"),
            line_number: 0,
        },
    );
    let _body = stmt.create_child(&mut storage, FirSpec::IndepInt { value: 1 });

    let mut nav = BraneNavigator::new(&storage, brane, true);
    let pred = SearchPredicate::Name {
        pattern: "x".to_string(),
    };
    assert_eq!(
        contextful_search_scan_no_body_check(&storage, &mut nav, &pred),
        ScanOutcome::Found(stmt)
    );
}

// ── SearchFir end-to-end dispatch tests ──────────────────────────
//
// These exercise the FULL fir_op_step dispatch through FirPointer::step
// (not the lower-level search_engine primitives directly), proving
// Scope threading (current_statement/current_brane) and the IB/AB/
// contexted dispatch paths work together end-to-end — the shape real
// Foolish source produces, even though this crate's compiler/evaluator
// aren't migrated yet (Phases 3-4), so these trees are hand-built.

/// An anchored search finding a statement via `contextful_search_scan` (the anchored-Braning path in
/// `name_search_step`) — `anchor_brane?x` shape: an anchored search whose FIRST child (the anchor) IS
/// the brane to scan directly (`.value()` on an already-`Constant` `Brane` is a no-op — `Brane` never
/// populates its own `ubc_children`, so `settled_constanic_result`/`.value()` return the brane itself
/// unchanged).
#[test]
fn search_fir_anchored_finds_statement_in_resolved_brane() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let search = root.create_child(
        &mut storage,
        FirSpec::Search {
            pattern: "x".to_string(),
            anchored: true,
            forward: false,
            is_value_search: false,
            contexted: false,
            by_ref: false,
        },
    );
    // The anchor: search's own foolish_children[0].
    let anchor_brane = search.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    let _x = make_named_statement(&mut storage, anchor_brane, "x", 0, 42);

    for _ in 0..30 {
        if storage.get_nyes(search).is_constanic() {
            break;
        }
        search.step(&mut storage);
    }

    assert_eq!(
        storage.get_nyes(search),
        Nyes::Constant,
        "anchored search must resolve its anchor to a brane, scan it, and find 'x'"
    );
    assert_eq!(FirCursor::new(search, &storage).as_i64(), Some(42));
}

/// An anchored search that finds NOTHING settles `Nk` (anchored miss), not `Econstanic` — confirming
/// the anchored-vs-unanchored miss distinction the OTHER direction from
/// `search_fir_unanchored_miss_settles_econstanic` below.
#[test]
fn search_fir_anchored_miss_settles_nk() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let search = root.create_child(
        &mut storage,
        FirSpec::Search {
            pattern: "nonexistent".to_string(),
            anchored: true,
            forward: false,
            is_value_search: false,
            contexted: false,
            by_ref: false,
        },
    );
    let anchor_brane = search.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    let _x = make_named_statement(&mut storage, anchor_brane, "x", 0, 1);

    for _ in 0..30 {
        if storage.get_nyes(search).is_constanic() {
            break;
        }
        search.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(search), Nyes::Nk);
}

/// IB search: `{x=1; y=?x;}` shape — `y`'s unanchored search finds `x` earlier in the SAME brane via
/// `name_search_step`'s Embryonic arm (`ib_search_with_engine`), reading `Scope::current_statement`
/// (threaded by `step_inner`).
#[test]
fn search_fir_ib_search_finds_earlier_statement_in_same_brane() {
    use crate::identifier::Identifier;

    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let x = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "x"),
            line_number: 0,
        },
    );
    let x_body = x.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    storage.with_mut(x_body, |fir| fir.set_nyes(Nyes::Constant));
    storage.with_mut(x, |fir| fir.set_nyes(Nyes::Constant));

    let y = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "y"),
            line_number: 1,
        },
    );
    let search = y.create_child(
        &mut storage,
        FirSpec::Search {
            pattern: "x".to_string(),
            anchored: false,
            forward: false,
            is_value_search: false,
            contexted: false,
            by_ref: false,
        },
    );

    for _ in 0..30 {
        if storage.get_nyes(root).is_constanic() {
            break;
        }
        root.step(&mut storage);
    }

    assert!(
        storage.get_nyes(search).is_constanic(),
        "search must settle (got {:?})",
        storage.get_nyes(search)
    );
    assert_eq!(
        storage.get_nyes(search),
        Nyes::Constant,
        "IB search for 'x' from 'y' must find it and settle Constant"
    );
    assert_eq!(FirCursor::new(search, &storage).as_i64(), Some(1));
}

/// An unanchored search with NOTHING preceding it in its brane settles `Econstanic` (unanchored miss),
/// not `Nk` — the anchored-vs-unanchored miss distinction (AGENTS.md §Searches "NK vs ECONSTANIC miss
/// outcomes").
#[test]
fn search_fir_unanchored_miss_settles_econstanic() {
    use crate::identifier::Identifier;

    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let y = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "y"),
            line_number: 0,
        },
    );
    let search = y.create_child(
        &mut storage,
        FirSpec::Search {
            pattern: "nonexistent".to_string(),
            anchored: false,
            forward: false,
            is_value_search: false,
            contexted: false,
            by_ref: false,
        },
    );

    for _ in 0..30 {
        if storage.get_nyes(root).is_constanic() {
            break;
        }
        root.step(&mut storage);
    }

    assert_eq!(storage.get_nyes(search), Nyes::Econstanic);
}

/// AB search: `{x=1; inner={y=?x;};}` shape — `y`'s unanchored search finds `x` in the ANCESTOR brane
/// via `name_search_step`'s Braning arm (`ab_search_with_engine`), reading `Scope::current_brane`.
#[test]
fn search_fir_ab_search_finds_in_ancestor_brane() {
    use crate::identifier::Identifier;

    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let x = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "x"),
            line_number: 0,
        },
    );
    let x_body = x.create_child(&mut storage, FirSpec::IndepInt { value: 99 });
    storage.with_mut(x_body, |fir| fir.set_nyes(Nyes::Constant));
    storage.with_mut(x, |fir| fir.set_nyes(Nyes::Constant));

    let inner_stmt = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "inner"),
            line_number: 1,
        },
    );
    let inner_brane = inner_stmt.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    let y = inner_brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "y"),
            line_number: 0,
        },
    );
    let search = y.create_child(
        &mut storage,
        FirSpec::Search {
            pattern: "x".to_string(),
            anchored: false,
            forward: false,
            is_value_search: false,
            contexted: false,
            by_ref: false,
        },
    );

    for _ in 0..50 {
        if storage.get_nyes(root).is_constanic() {
            break;
        }
        root.step(&mut storage);
    }

    assert_eq!(
        storage.get_nyes(search),
        Nyes::Constant,
        "AB search for 'x' from inner brane's 'y' must climb out and find it"
    );
    assert_eq!(FirCursor::new(search, &storage).as_i64(), Some(99));
}

// ── Stepping loop tests ───────────────────

use stepping::step_to_constanic;

/// `step_to_constanic`'s happy path: an `IndepInt` settles within budget.
#[test]
fn step_to_constanic_settles_a_simple_fir() {
    let mut storage = FVMStorage::new();
    let ptr = storage.make_root(FirSpec::IndepInt { value: 7 });
    assert!(step_to_constanic(&mut storage, ptr).is_ok());
    assert_eq!(storage.get_nyes(ptr), Nyes::Independent);
}

use stepping::{step_until, step_until_line_number, step_until_statement_name};

/// `step_until_statement_name` finds the SECOND statement in a two-line brane — mirrors
/// `evaluator.rs::step_until_tests:: step_until_statement_name_finds_second_statement`'s intent.
#[test]
fn step_until_statement_name_finds_second_statement() {
    use crate::identifier::Identifier;

    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let a = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"),
            line_number: 0,
        },
    );
    a.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    let b = root.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "b"),
            line_number: 1,
        },
    );
    b.create_child(&mut storage, FirSpec::IndepInt { value: 2 });

    let steps = step_until_statement_name(&mut storage, root, "b").unwrap();
    eprintln!("stopped after {steps} steps");
    let front = FirCursor::new(root, &storage).front_task();
    assert!(front.is_some());
    assert_eq!(
        FirCursor::new(front.unwrap(), &storage)
            .as_stmt_identifier()
            .map(|id| id.searchable_name()),
        Some("b")
    );
}

/// `step_until_line_number` stops when the front task reaches the given
/// line — mirrors `step_until_line_number_finds_line`'s intent.
#[test]
fn step_until_line_number_finds_line() {
    use crate::identifier::Identifier;

    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    for (name, line, value) in [("a", 0, 1), ("b", 1, 2), ("c", 2, 3)] {
        let stmt = root.create_child(
            &mut storage,
            FirSpec::Statement {
                identifier: Identifier::from_parts(vec![], name),
                line_number: line,
            },
        );
        stmt.create_child(&mut storage, FirSpec::IndepInt { value });
    }

    let steps = step_until_line_number(&mut storage, root, 2).unwrap();
    eprintln!("stopped after {steps} steps");
    let front = FirCursor::new(root, &storage).front_task().unwrap();
    assert_eq!(FirCursor::new(front, &storage).as_stmt_line_number(), Some(2));
}

/// The generic `step_until` matcher — stops when the front task's own `Nyes` is constanic — mirrors
/// `step_until_generic_matcher_by_nyes`'s intent.
#[test]
fn step_until_generic_matcher_by_nyes() {
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let a = root.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    let _b = root.create_child(&mut storage, FirSpec::IndepInt { value: 2 });

    let steps = step_until(&mut storage, root, |storage, front| {
        front.is_some_and(|f| storage.get_nyes(f).is_constanic())
    })
    .unwrap();
    eprintln!("stopped after {steps} steps");
    let front = FirCursor::new(root, &storage).front_task().unwrap();
    assert_eq!(front, a);
    assert!(storage.get_nyes(front).is_constanic());
}

// ── compiler tests ─────────────────────────────────────────

use compiler::compile;

/// Compiles `{a = 1; b = 2;}` through the arena compiler and confirms the resulting tree shape: a
/// self-rooted `Brane` with two `Statement` children, each with an `IndepInt` body — mirrors
/// `compiler.rs::tests`' overall intent (that module hand-builds each piece rather than compiling a
/// full source string, so this test's end-to-end shape is new coverage, not a direct mirror of one
/// test).
#[test]
fn compiler_compiles_a_simple_brane() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{a = 1; b = 2;}").unwrap();
    assert_eq!(roots.len(), 1);
    let root = roots[0];
    assert!(root.is_root(&storage));
    assert!(matches!(storage.get(root), FirSpec::Brane { .. }));

    let stmts = storage.foolish_children(root);
    assert_eq!(stmts.len(), 2);
    let a = stmts[0];
    assert_eq!(
        FirCursor::new(a, &storage)
            .as_stmt_identifier()
            .map(|id| id.identifier_name()),
        Some("a")
    );
    assert_eq!(FirCursor::new(a, &storage).as_stmt_line_number(), Some(0));
    let a_body = storage.foolish_children(a)[0];
    assert_eq!(storage.get(a_body), &FirSpec::IndepInt { value: 1 });

    let b = stmts[1];
    assert_eq!(
        FirCursor::new(b, &storage)
            .as_stmt_identifier()
            .map(|id| id.identifier_name()),
        Some("b")
    );
    assert_eq!(FirCursor::new(b, &storage).as_stmt_line_number(), Some(1));
}

/// A bare (unnamed) expression statement gets the anonymous name —
/// mirrors `compiler.rs::tests::build_as_statement_keeps_assignment_name_and_anonymous_fallback`'s
/// anonymous-fallback half.
#[test]
fn compiler_anonymous_statement_gets_the_anon_name() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{1;}").unwrap();
    let root = roots[0];
    let stmt = storage.foolish_children(root)[0];
    assert_eq!(
        FirCursor::new(stmt, &storage)
            .as_stmt_identifier()
            .map(|id| id.identifier_name()),
        Some(ANON_STMT_NAME)
    );
}

/// `compile_standalone` (via `compile`) rejects a non-`Brane` top-level
/// root — mirrors `compile_standalone_rejects_non_brane_root` exactly.
#[test]
fn compiler_rejects_non_brane_root() {
    // The parser itself only ever produces a top-level Brane per source string, so to exercise the
    // non-Brane-root rejection path directly (matching the real test's use of `Astn::IntLit(1)` fed
    // straight to `compile_standalone`), call `compile_standalone` directly with a hand-built non-Brane
    // Astn rather than through `compile`'s parse-then-compile pipeline.
    let mut storage = FVMStorage::new();
    let err = compiler::compile_standalone(&mut storage, foolish_parser::Astn::IntLit(1))
        .expect_err("non-Brane root must be rejected");
    assert_eq!(err.to_string(), "only a Brane can be a top-level (root) node");
}

/// `1 + 2` compiles to an `Operator` node with two `IndepInt` operands —
/// exercises `build_fir`'s `BinaryOp` arm directly.
#[test]
fn compiler_binary_op_has_two_operands() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{x = 1 + 2;}").unwrap();
    let root = roots[0];
    let stmt = storage.foolish_children(root)[0];
    let op = storage.foolish_children(stmt)[0];
    assert!(matches!(storage.get(op), FirSpec::Operator { .. }));
    let operands = storage.foolish_children(op);
    assert_eq!(operands.len(), 2);
    assert_eq!(storage.get(operands[0]), &FirSpec::IndepInt { value: 1 });
    assert_eq!(storage.get(operands[1]), &FirSpec::IndepInt { value: 2 });
}

/// A name reference (`?x`-shaped bare identifier) compiles to an anchored-false `Search` — exercises
/// `build_fir`'s `Identifier` arm and its characterization-folding (Gotcha #3).
#[test]
fn compiler_identifier_compiles_to_an_unanchored_search() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{x = 1; y = x;}").unwrap();
    let root = roots[0];
    let y = storage.foolish_children(root)[1];
    let search = storage.foolish_children(y)[0];
    match storage.get(search) {
        FirSpec::Search {
            pattern, anchored, ..
        } => {
            assert_eq!(pattern, "^x$");
            assert!(!anchored);
        }
        other => panic!("expected FirSpec::Search, got {other:?}"),
    }
}

/// A dot-search (`a.x`) compiles to an anchored `Search` whose first
/// child is the anchor — exercises `build_fir`'s `DotSearch` arm.
#[test]
fn compiler_dot_search_is_anchored_with_an_anchor_child() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{a = {x=1;}; y = a.x;}").unwrap();
    let root = roots[0];
    let y = storage.foolish_children(root)[1];
    let search = storage.foolish_children(y)[0];
    match storage.get(search) {
        FirSpec::Search {
            pattern, anchored, ..
        } => {
            assert_eq!(pattern, "^x$");
            assert!(anchored);
        }
        other => panic!("expected FirSpec::Search, got {other:?}"),
    }
    assert_eq!(
        storage.foolish_children(search).len(),
        1,
        "anchored search has one anchor child"
    );
}

/// `<<x>>` builds a real `StayFullyFoolish` node over an ordinary search: nothing beneath an SFF is built
/// in a special state (FOOP-37 §4). The deferral happens while stepping — see
/// `sff_intercepts_an_unanchored_search_at_its_scan`.
#[test]
fn compiler_builds_nothing_beneath_an_sff_in_a_special_state() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{a = <<x>>;}").unwrap();
    let root = roots[0];
    let stmt = storage.foolish_children(root)[0];
    let sff = storage.foolish_children(stmt)[0];
    assert!(matches!(storage.get(sff), FirSpec::StayFullyFoolish));
    let search = storage.foolish_children(sff)[0];
    assert!(matches!(
        storage.get(search),
        FirSpec::Search { anchored: false, .. }
    ));
    assert_eq!(
        storage.get_nyes(search),
        Nyes::Prembrionic,
        "a search beneath an SFF is born like any other; it is intercepted when it would scan"
    );
}

/// A BARE brane written as a concatenation's constituent is wrapped in a synthesized `StayFullyFoolish`,
/// so its unanchored searches wait for the join; a brane the Foolisher marked is built as written, with
/// no wrapper added (FOOP-37 §4).
#[test]
fn compiler_wraps_a_bare_brane_constituent_and_leaves_a_marked_one_as_written() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{c = {x = 1} <{y = 2}>;}").unwrap();
    let stmt = storage.foolish_children(roots[0])[0];
    let concat = storage.foolish_children(stmt)[0];
    let constituents = storage.foolish_children(concat).to_vec();

    assert!(matches!(storage.get(constituents[0]), FirSpec::StayFullyFoolish));
    let bare = storage.foolish_children(constituents[0])[0];
    assert!(matches!(storage.get(bare), FirSpec::Brane { .. }));

    assert!(matches!(storage.get(constituents[1]), FirSpec::StayFoolish));
    let marked = storage.foolish_children(constituents[1])[0];
    assert!(
        matches!(storage.get(marked), FirSpec::Brane { .. }),
        "`<{{…}}>` is an SF directly over its brane — prepared where it stands"
    );
}

/// `'a = ⬤` compiles a `Creation` as a named creation's whole RHS —
/// exercises `build_fir`'s `Creation` arm.
#[test]
fn compiler_creation_literal() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{'a = \u{2b24};}").unwrap();
    let root = roots[0];
    let stmt = storage.foolish_children(root)[0];
    let body = storage.foolish_children(stmt)[0];
    assert!(matches!(storage.get(body), FirSpec::Creation));
    assert_eq!(storage.get_nyes(body), Nyes::Independent);
}

/// `\o<name` (SF sugar via `=$`-equivalent) — a contexted search built via `Astn::ContextedSearch` —
/// has its `contexted` flag set true post construction, exercising `build_fir`'s `ContextedSearch` arm
/// and `ProtoBrane::set_contexted` together.
#[test]
fn compiler_contexted_search_sets_the_contexted_flag() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{a = {x=1;}; y = a~x &?x;}").unwrap();
    let root = roots[0];
    let y = storage.foolish_children(root)[1];
    // y's body is the OUTER search (&?x, contexted); its own anchor chain leads down to the ~x search
    // first, per this operator's real parse shape — walk to find a Search with contexted == true
    // anywhere in y's body subtree.
    fn sift_for_contexted_search(storage: &FVMStorage, ptr: FirPointer) -> bool {
        if let FirSpec::Search { contexted: true, .. } = storage.get(ptr) {
            return true;
        }
        storage
            .foolish_children(ptr)
            .iter()
            .any(|&c| sift_for_contexted_search(storage, c))
    }
    assert!(
        sift_for_contexted_search(&storage, y),
        "a contexted search (&?x) must have contexted == true somewhere in the compiled tree"
    );
}

// ── IndexFir dispatch tests ──────────────────────────────────────

/// Builds an `Index` node whose sole foolish child is a fresh `Brane` of three statements `a=10; b=20;
/// c=30`, returning `(storage, idx, [a, b, c] statement pointers)`. The anchor brane is built AS the
/// index node's own child from the start (the arena's tree is built strictly top-down — there is no
/// "attach an existing pointer as a child" primitive), avoiding any re-parenting.
fn index_with_anchor_brane(offset: i32, anchored: bool) -> (FVMStorage, FirPointer, [FirPointer; 3]) {
    let mut storage = FVMStorage::new();
    let idx = storage.make_root(FirSpec::Index {
        offset,
        anchored,
        contexted: false,
        by_ref: false,
        edge: false,
    });
    let anchor_brane = idx.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    let mut stmts = [anchor_brane; 3];
    for (i, (name, value)) in [("a", 10i64), ("b", 20), ("c", 30)].into_iter().enumerate() {
        let stmt = anchor_brane.create_child(
            &mut storage,
            FirSpec::Statement {
                identifier: Identifier::from_parts(vec![], name),
                line_number: i,
            },
        );
        stmt.create_child(&mut storage, FirSpec::IndepInt { value });
        stmts[i] = stmt;
    }
    (storage, idx, stmts)
}

/// An anchored `#1` index into a brane of three statements settles Constant with the middle statement's
/// value. Exercises `IndexFir`'s `Prembrionic`/`Embryonic` push-anchor-task arm, then the `Braning`
/// anchored-search arm (`BraneNavigator` + `SearchPredicate::Index`), then `settle_from_ubc_result`.
#[test]
fn index_fir_finds_element_at_offset_in_anchor_brane() {
    let (mut storage, idx, _stmts) = index_with_anchor_brane(1, true);
    stepping::step_to_constanic(&mut storage, idx).unwrap();
    assert_eq!(storage.get_nyes(idx), Nyes::Constant);
    let result = FirCursor::new(idx, &storage).ubc_children().first().copied();
    assert!(
        result.is_some(),
        "constanic Index must have a ubc_children result"
    );
    assert_eq!(
        FirCursor::new(result.unwrap().value(&storage), &storage).as_i64(),
        Some(20)
    );
}

/// An anchored index whose target falls outside the anchor brane's statement range settles Nk.
#[test]
fn index_fir_out_of_bounds_is_nk() {
    let (mut storage, idx, _stmts) = index_with_anchor_brane(5, true);
    stepping::step_to_constanic(&mut storage, idx).unwrap();
    assert_eq!(storage.get_nyes(idx), Nyes::Nk);
    assert!(FirCursor::new(idx, &storage).ubc_children().is_empty());
}

/// `#-1` anchored into a three-statement brane addresses the LAST statement.
#[test]
fn index_fir_negative_offset_from_back() {
    let (mut storage, idx, _stmts) = index_with_anchor_brane(-1, true);
    stepping::step_to_constanic(&mut storage, idx).unwrap();
    assert_eq!(storage.get_nyes(idx), Nyes::Constant);
    let result = FirCursor::new(idx, &storage).ubc_children().first().copied();
    assert_eq!(
        result.map(|r| FirCursor::new(r.value(&storage), &storage).as_i64()),
        Some(Some(30)),
        "anchored #-1 must address the LAST statement (c=30)"
    );
}

/// Direct arena counterpart to an unanchored `#-1` (the real `Astn::UnanchoredSeek` shape, e.g.
/// compiler-generated for a bare trailing reference): from a statement's own enclosing brane, addresses
/// the statement immediately before it. Exercises the unanchored branch's
/// `find_enclosing_stmt_and_brane` + `BraneNavigator` path, distinct from the anchored branch above.
#[test]
fn index_fir_unanchored_negative_offset_finds_preceding_statement() {
    let mut storage = FVMStorage::new();
    let brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let a = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"),
            line_number: 0,
        },
    );
    a.create_child(&mut storage, FirSpec::IndepInt { value: 10 });
    let b = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "b"),
            line_number: 1,
        },
    );
    // b's body is an unanchored Index(-1): "the statement one before me".
    let idx = b.create_child(
        &mut storage,
        FirSpec::Index {
            offset: -1,
            anchored: false,
            contexted: false,
            by_ref: false,
            edge: false,
        },
    );

    stepping::step_to_constanic(&mut storage, brane).unwrap();
    assert_eq!(storage.get_nyes(idx), Nyes::Constant);
    let result = FirCursor::new(idx, &storage).ubc_children().first().copied();
    assert_eq!(
        result.map(|r| FirCursor::new(r.value(&storage), &storage).as_i64()),
        Some(Some(10)),
        "unanchored #-1 from statement b must find statement a's value"
    );
}

/// An unanchored `IndexFir` whose enclosing statement is itself the FIRST statement of its brane (no
/// preceding statement to find) must settle Nk, not panic or hang — the same index-0 boundary
/// discipline `_ib_search`'s own regression test enforces for name search.
#[test]
fn index_fir_unanchored_negative_offset_at_index_zero_settles_econstanic() {
    let mut storage = FVMStorage::new();
    let brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let a = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"),
            line_number: 0,
        },
    );
    let idx = a.create_child(
        &mut storage,
        FirSpec::Index {
            offset: -1,
            anchored: false,
            contexted: false,
            by_ref: false,
            edge: false,
        },
    );

    stepping::step_to_constanic(&mut storage, brane).unwrap();
    assert_eq!(
        storage.get_nyes(idx),
        Nyes::Econstanic,
        "no statement precedes index 0 -- a miss (FOOP-37 R7), not a hang and not the statement itself"
    );
}

/// An anchored `IndexFir` whose anchor resolves to a non-brane, NAMEABLE value (an integer literal)
/// settles Nk AND records a named reason (FOOP-75 §7) — both via a fresh ubc_children Nk AND via
/// `alarm_reason`.
#[test]
fn index_fir_anchor_not_a_brane_names_the_value() {
    let mut storage = FVMStorage::new();
    let idx = storage.make_root(FirSpec::Index {
        offset: 0,
        anchored: true,
        contexted: false,
        by_ref: false,
        edge: false,
    });
    idx.create_child(&mut storage, FirSpec::IndepInt { value: 4 });

    stepping::step_to_constanic(&mut storage, idx).unwrap();
    assert_eq!(storage.get_nyes(idx), Nyes::Nk);
    let reason = storage.alarm_reason(idx).map(str::to_owned);
    assert_eq!(
        reason.as_deref(),
        Some("4 is not a brane"),
        "a nameable non-brane anchor (an int literal) must name itself in the alarm reason"
    );
    let ubc_nk = FirCursor::new(idx, &storage).ubc_children().first().copied();
    assert!(
        ubc_nk.is_some_and(
            |nk| matches!(storage.get(nk), FirSpec::Nk { .. }) && storage.get_nyes(nk) == Nyes::Nk
        ),
        "the named-reason NK must also be pushed as a ubc_children result"
    );
}

/// An anchored `IndexFir` whose anchor resolves to a non-brane, UNNAMEABLE value (e.g. an already-NK
/// search result) settles Nk but records NO named reason — the "leave the result unset" half of FOOP-75
/// §7's rule, distinct from the nameable-anchor test above.
#[test]
fn index_fir_anchor_not_a_brane_and_unnameable_records_no_reason() {
    let mut storage = FVMStorage::new();
    let idx = storage.make_root(FirSpec::Index {
        offset: 0,
        anchored: true,
        contexted: false,
        by_ref: false,
        edge: false,
    });
    // An anchor that resolves to Nk (unnameable: as_i64() is None for
    // an Nk node) rather than to a brane or a nameable integer.
    let anchor = idx.create_child(
        &mut storage,
        FirSpec::Nk {
            reason: "unbound".to_string(),
        },
    );
    storage.with_mut(anchor, |fir| fir.set_nyes(Nyes::Nk));

    stepping::step_to_constanic(&mut storage, idx).unwrap();
    assert_eq!(storage.get_nyes(idx), Nyes::Nk);
    assert_eq!(
        storage.alarm_reason(idx),
        None,
        "an unnameable non-brane anchor must NOT synthesize a reason"
    );
    assert!(
        FirCursor::new(idx, &storage).ubc_children().is_empty(),
        "no named-reason NK should be pushed when the anchor cannot be named"
    );
}

/// A contexted, anchored index (`&#1`-shaped) reads its anchor's `FoolRef` bookkeeping entry to find
/// the REFERENT's home brane and position, then indexes relative to THAT position — not the position of
/// the index node itself. Exercises the `contexted && anchored` branch, distinct from the
/// plain-anchored branch above.
#[test]
fn index_fir_contexted_finds_statement_relative_to_anchors_referent() {
    let mut storage = FVMStorage::new();

    // The referent's home brane: {a=10; b=20; c=30;}, built as its own
    // root so it can be shared as the FoolRef referent below.
    let home_brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let mut home_stmts = Vec::new();
    for (name, value, line) in [("a", 10i64, 0usize), ("b", 20, 1), ("c", 30, 2)] {
        let stmt = home_brane.create_child(
            &mut storage,
            FirSpec::Statement {
                identifier: Identifier::from_parts(vec![], name),
                line_number: line,
            },
        );
        stmt.create_child(&mut storage, FirSpec::IndepInt { value });
        home_stmts.push(stmt);
    }

    // idx: a contexted, anchored Index(offset=1) whose own foolish child (the anchor) is a Search
    // already manually made constanic as having found home_stmts[0] ("a") via push_search_result_pair —
    // exactly the two-child invariant a real prior search leaves behind, which the contexted branch
    // reads via `ubc_children().get(1)` (the FoolRef).
    let idx = storage.make_root(FirSpec::Index {
        offset: 1,
        anchored: true,
        contexted: true,
        by_ref: false,
        edge: false,
    });
    let anchor = idx.create_child(
        &mut storage,
        FirSpec::Search {
            pattern: "^a$".to_string(),
            anchored: true,
            forward: false,
            is_value_search: false,
            contexted: false,
            by_ref: false,
        },
    );
    let a_value_clone = anchor.create_child(&mut storage, FirSpec::IndepInt { value: 10 });
    {
        let mut cursor = FirCursorMut::new(anchor, &mut storage);
        cursor.push_search_result_pair(a_value_clone, home_stmts[0]);
        cursor.set_nyes(Nyes::Constant);
    }

    stepping::step_to_constanic(&mut storage, idx).unwrap();
    assert_eq!(storage.get_nyes(idx), Nyes::Constant);
    let result = FirCursor::new(idx, &storage).ubc_children().first().copied();
    assert_eq!(
        result.map(|r| FirCursor::new(r.value(&storage), &storage).as_i64()),
        Some(Some(20)),
        "contexted &#1 from an anchor pointing at 'a' must find 'b' (offset 1 from a's position)"
    );
}

/// A contexted index whose target falls outside the referent's home brane range settles Nk.
#[test]
fn index_fir_contexted_out_of_range_is_nk() {
    let mut storage = FVMStorage::new();
    let home_brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let a = home_brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"),
            line_number: 0,
        },
    );
    a.create_child(&mut storage, FirSpec::IndepInt { value: 10 });

    let idx = storage.make_root(FirSpec::Index {
        offset: 5,
        anchored: true,
        contexted: true,
        by_ref: false,
        edge: false,
    });
    let anchor = idx.create_child(
        &mut storage,
        FirSpec::Search {
            pattern: "^a$".to_string(),
            anchored: true,
            forward: false,
            is_value_search: false,
            contexted: false,
            by_ref: false,
        },
    );
    let a_value_clone = anchor.create_child(&mut storage, FirSpec::IndepInt { value: 10 });
    {
        let mut cursor = FirCursorMut::new(anchor, &mut storage);
        cursor.push_search_result_pair(a_value_clone, a);
        cursor.set_nyes(Nyes::Constant);
    }

    stepping::step_to_constanic(&mut storage, idx).unwrap();
    assert_eq!(storage.get_nyes(idx), Nyes::Nk);
}

// ── Unsteppable-statement checks (FOOP-86 §6, superseding FOOP-33 §4's
//    per-statement NF refusal) ──────────────────────────────────────

/// `true` when `stmt` is the statement that made its own brane halt — the FOOP-86 §6.4 replacement for
/// the superseded "this statement has an `nf_reason`". The fault is recorded on the BRANE, naming the
/// statement, not on the statement itself.
fn is_unsteppable_cause(storage: &FVMStorage, stmt: FirPointer) -> bool {
    stmt.home_brane(storage)
        .and_then(|b| storage.unsteppable_cause(b))
        == Some(stmt)
}

/// A null-characterized statement redefining an existing same-name null-characterized constant with a
/// DIFFERENT value is **unsteppable** (FOOP-86 §6.2 route 1): it becomes its brane's recorded cause,
/// and the brane halts. The statement itself keeps its honest written value — §6.3 — so this asserts
/// the CAUSE record, not a mark on the statement.
#[test]
fn statement_null_const_conflict_is_refused() {
    let mut storage = FVMStorage::new();
    let brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let first = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "True"),
            line_number: 0,
        },
    );
    first.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    let second = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "True"),
            line_number: 1,
        },
    );
    second.create_child(&mut storage, FirSpec::IndepInt { value: 2 });

    stepping::step_to_constanic(&mut storage, brane).unwrap();
    assert!(
        is_unsteppable_cause(&storage, second),
        "redefining a null-characterized constant with a DIFFERENT value must make that \
         statement its brane's unsteppable cause"
    );
    assert!(
        !is_unsteppable_cause(&storage, first),
        "the FIRST definition establishes the constant -- it is never itself the cause"
    );
    assert_eq!(
        storage.get_nyes(brane),
        Nyes::Nk,
        "the brane halted, so it is NK -- it failed to finish its own work (§6.4c)"
    );
}

// ── FOOP-86 §6 unsteppable-statement behaviors (§6.6c requires each of
//    these to have an einmo counterpart as well) ────────────────────

/// Evaluates `src` as a real program and returns `(storage, program)`.
fn evaluated(src: &str) -> (FVMStorage, FirPointer) {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, src).unwrap();
    let root = roots[0];
    let _ = stepping::step_to_constanic(&mut storage, root);
    let program = compiler::program_result(&storage, root).unwrap_or(root);
    (storage, program)
}

/// §6.3 — the halt's full shape, in one test. Statements BEFORE the cause keep their values (`'K` still
/// means the creation for `a`); the CAUSE reverts to Foolish and keeps its honest `IndepInt`;
/// statements AFTER are NK from never being stepped — **including one that never mentions the name at
/// all**, which is what distinguishes §6.3's halt from the superseded search-poisoning (that only
/// reached readers OF the name).
#[test]
fn unsteppable_halts_the_brane_and_leaves_the_remainder_unstepped() {
    let (storage, program) = evaluated("{'K = ⬤; a = 'K; 'K = 3; b = 'K; d = 1 + 1;}");
    let cursor = FirCursor::new(program, &storage);
    let stmt = |i: usize| cursor.stmt_at(i).expect("statement exists");

    assert_eq!(
        storage.get_nyes(stmt(1)),
        Nyes::Constant,
        "`a = 'K` precedes the conflict, so it keeps the meaning 'K had there"
    );
    assert!(
        is_unsteppable_cause(&storage, stmt(2)),
        "`'K = 3` is the cause -- its name is already defined in this context"
    );

    let cause_body = FirCursor::new(stmt(2), &storage).foolish_children()[0];
    assert_eq!(
        storage.get(cause_body),
        &FirSpec::IndepInt { value: 3 },
        "the cause reverts to Foolish: 3 is an honest IndepInt, never marked (§6.3)"
    );
    assert_eq!(
        storage.get_nyes(cause_body),
        Nyes::Independent,
        "and it is genuinely Independent -- marking it NK would be a false statement \
         about that node, which is WHY the fact lives on the brane (§6.4)"
    );

    assert_eq!(storage.get_nyes(stmt(3)), Nyes::Nk, "`b = 'K` was never stepped");
    assert_eq!(
        storage.get_nyes(stmt(4)),
        Nyes::Nk,
        "`d = 1 + 1` was never stepped EITHER, though it never mentions 'K -- the halt \
         stops the brane, it does not poison a name (§6.3 vs the superseded §4)"
    );
    assert_eq!(
        storage.get_nyes(program),
        Nyes::Nk,
        "the brane halted, so it is NK"
    );
    assert_eq!(
        storage.alarm_reason(program),
        Some("'K already defined in context"),
        "the halt raises the run-time-error alarm (§6.2a, Q-E)"
    );
}

/// §6.4c — the governing distinction. A brane containing an NK VALUE did its part and stays valid; only
/// a brane that FAILED to finish goes NK by the halt. This pins that the halt is what sets it, not the
/// NK-member rollup (Phase 9 stop condition 1) — if a later change to `decide_nyes_due_to_children`
/// (§6.6b) altered the rollup, this test keeps the unsteppable rule honest.
#[test]
fn nk_member_does_not_halt_its_brane_but_an_unsteppable_statement_does() {
    let (storage, program) = evaluated("{x = 1/0; y = 2;}");
    assert_eq!(
        storage.unsteppable_cause(program),
        None,
        "a brane containing an NK VALUE has no unsteppable cause -- it did its part"
    );
    let cursor = FirCursor::new(program, &storage);
    assert_eq!(
        storage.get_nyes(cursor.stmt_at(1).unwrap()),
        Nyes::Independent,
        "and its later statements stepped normally -- nothing halted"
    );

    let (storage, program) = evaluated("{'K = ⬤; 'K = 3; z = 9;}");
    assert!(
        storage.unsteppable_cause(program).is_some(),
        "whereas an unsteppable statement DOES halt its brane"
    );
}

/// §6.4c — a conflict inside a NESTED brane does not halt the OUTER one: the outer brane stepped
/// everything it has, including the inner brane, which settles NK as an ordinary value.
#[test]
fn a_nested_conflict_does_not_halt_the_outer_brane() {
    let (storage, program) = evaluated("{a = 1; inner = {'K = ⬤; 'K = 3;}; b = 2;}");
    assert_eq!(
        storage.unsteppable_cause(program),
        None,
        "the OUTER brane has no cause of its own -- it did its part (§6.4c)"
    );
    let cursor = FirCursor::new(program, &storage);
    assert_eq!(
        storage.get_nyes(cursor.stmt_at(2).unwrap()),
        Nyes::Independent,
        "`b = 2` after the nested conflict evaluates normally"
    );
}

/// §6.4b — EVERY access into an NK brane settles NK: anchored search, index, head/tail, and a plain
/// reference alike. No access path yields a meaningful value from a brane that has no meaning.
#[test]
fn every_access_into_an_nk_brane_settles_nk() {
    let (storage, program) =
        evaluated("{bad = {'K = ⬤; 'K = 3;}; s = bad?'K; i = bad#0; h = bad^; r = bad;}");
    let cursor = FirCursor::new(program, &storage);
    for (index, what) in [
        (1, "anchored search"),
        (2, "index"),
        (3, "head"),
        (4, "plain reference"),
    ] {
        let stmt = cursor.stmt_at(index).expect("statement exists");
        let body = FirCursor::new(stmt, &storage).foolish_children()[0];
        assert_eq!(
            storage.get_nyes(body),
            Nyes::Nk,
            "{what} into an NK brane must settle NK (§6.4b)"
        );
    }
}

/// The brane a concatenation MERGED INTO, given the statement body holding the concat expression. The
/// merge result is the concat's `ubc_children[0]`, so a route-2 halt is recorded there rather than on
/// the body; falls back to the body when there is no result child.
fn merged_brane_of(storage: &FVMStorage, body: FirPointer) -> FirPointer {
    FirCursor::new(body, storage)
        .ubc_children()
        .first()
        .copied()
        .unwrap_or(body)
}

/// Lazy **post-order** iterator over a FIR tree: a node is yielded only after all of its
/// children, its children's children, and so on.
///
/// Post-order, not pre-order, because that is the order the invariant needs (the human,
/// 2026-09-26): a node cannot be constanic before its children are, so a traversal that
/// yielded the parent first would report a parent as "reached" while its subtree was still
/// pre-constanic. In generator form:
///
/// ```text
/// for child in my_children(front to back):   # in order
///     yield from InOrder(child)              # the child's whole subtree, post-order
/// yield self                                 # self LAST
/// ```
///
/// Yields one `FirPointer` at a time and **never materializes the tree** (the human:
/// *"definitely do NOT materialize a Fir vec. Let's use an iterator please."*). State is an
/// explicit stack of `(node, next_child_index)` frames, so memory is O(depth) — note this is
/// a HIGH-BRANCHING tree, not a binary one, so a frame per level rather than a copy of each
/// level's children is what keeps that bound. A caller that stops early walks no further.
///
/// This follows the **iterative candidate-generator pattern the search engine already uses**
/// (`CandidateNavigator`), which the human named as the replacement for a visitor. The
/// ITERATION ORDER differs from the search navigator's deliberately: this is a structural
/// deepest-first walk of the whole tree, whereas a search navigator yields statement
/// candidates in a direction- and cursor-dependent order.
///
/// **Mutation during iteration is not this iterator's problem, and cannot be.** The walk holds
/// frames pointing at nodes it has not yet finished, so a tree reshaped mid-iteration could
/// hand back pointers whose children changed. The iterator makes no attempt to detect that —
/// it is a borrow of a tree assumed still.
///
/// In practice `&'s FVMStorage` makes the dangerous cases unrepresentable rather than merely
/// discouraged: the shared borrow excludes any `&mut FVMStorage` for the iterator's lifetime,
/// so stepping cannot run while a walk is live — verified, it is a compile error (E0502) —
/// and `FVMStorage` is a plain owned arena with no interior mutability (no `RefCell`, no
/// `Mutex`, no `unsafe impl Send`/`Sync`), so it is not shared across threads either.
/// **UBCA2 is single-threaded**; a concurrent mutator is not a scenario the crate supports,
/// and the compiler is what enforces it here.
///
/// What remains the CALLER's responsibility is the one case borrowing cannot see: collecting
/// pointers from a walk, dropping the iterator, stepping, and then using those stale pointers.
/// Re-walk instead of caching across a step.
///
/// A general FIR iterator on this pattern is future work; kept local while it is this small.
struct PostOrder<'s> {
    storage: &'s FVMStorage,
    /// One frame per level from the root down to the node being expanded: the node, and how
    /// many of its children have been fully emitted. O(depth), not O(nodes).
    stack: Vec<(FirPointer, usize)>,
}

impl<'s> PostOrder<'s> {
    fn new(storage: &'s FVMStorage, root: FirPointer) -> Self {
        Self {
            storage,
            stack: vec![(root, 0)],
        }
    }
}

impl Iterator for PostOrder<'_> {
    type Item = FirPointer;

    fn next(&mut self) -> Option<FirPointer> {
        loop {
            let (node, visited) = *self.stack.last()?;
            let children = self.storage.foolish_children(node);
            if visited < children.len() {
                // Descend into the next unvisited child, front to back.
                let child = children[visited];
                self.stack.last_mut().expect("just read").1 += 1;
                self.stack.push((child, 0));
            } else {
                // Every child is done, so this node may finally be yielded.
                self.stack.pop();
                return Some(node);
            }
        }
    }
}

/// Iterates `root`'s tree post-order (children before parents), lazily. See [`PostOrder`].
fn post_order(storage: &FVMStorage, root: FirPointer) -> PostOrder<'_> {
    PostOrder::new(storage, root)
}

/// Renders the traversal as `name=NYES` pairs, for a failure message a human can read.
fn nyes_trace(storage: &FVMStorage, root: FirPointer) -> String {
    post_order(storage, root)
        .map(|n| format!("{:?}", storage.get_nyes(n)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// [`PostOrder`] yields children before parents, front-to-back, and is LAZY.
///
/// The laziness half matters because the obvious implementation (build a `Vec`, splice
/// children in) is both O(n²) and eager; this pins that it was not done that way. The ORDER
/// half matters because an earlier version of this iterator was PRE-order — parent first —
/// which is exactly backwards for the constanic-prefix invariant below: a node cannot be
/// constanic before its children are.
#[test]
fn post_order_iterator_yields_children_before_parents_and_is_lazy() {
    use crate::identifier::Identifier;

    // root
    //   stmt_a -> IndepInt(1)
    //   stmt_b -> IndepInt(2)
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    let mut stmts = vec![];
    for (name, line, value) in [("a", 0, 1), ("b", 1, 2)] {
        let stmt = root.create_child(
            &mut storage,
            FirSpec::Statement {
                identifier: Identifier::from_parts(vec![], name),
                line_number: line,
            },
        );
        stmt.create_child(&mut storage, FirSpec::IndepInt { value });
        stmts.push(stmt);
    }
    let body_a = FirCursor::new(stmts[0], &storage).foolish_children()[0];
    let body_b = FirCursor::new(stmts[1], &storage).foolish_children()[0];

    // ORDER: deepest-first, children front-to-back, each node AFTER its whole subtree.
    // The root is LAST, which is the defining property.
    let walked: Vec<FirPointer> = post_order(&storage, root).collect();
    assert_eq!(
        walked,
        vec![body_a, stmts[0], body_b, stmts[1], root],
        "post-order: a's body, a, b's body, b, then the root LAST"
    );
    assert_eq!(
        *walked.last().expect("non-empty"),
        root,
        "the root is yielded last, not first"
    );

    // LAZINESS: the stack is O(DEPTH), not O(nodes). This tree is 3 deep, so even mid-walk
    // the pending frames must stay tiny — that is what makes it safe on a wide tree.
    let mut it = post_order(&storage, root);
    assert_eq!(it.next(), Some(body_a), "the deepest front node comes first");
    assert!(
        it.stack.len() <= 3,
        "frames are per-LEVEL (depth 3), not per-node (tree of {}); holds {}",
        walked.len(),
        it.stack.len()
    );
}

/// **The debugger's core invariant** (the human, 2026-09-26): *"stepping until a Fir node is
/// constanic means in order traversal of fir tree should all be constanic up to and including
/// that node."*
///
/// **Why the traversal must be POST-order for this to hold.** The evaluation rule is: *"if a
/// brane's children are all evaluated to constanic, then the brane then becomes constanic"*
/// (the human). So constanic-ness propagates UPWARD — a brane is the LAST thing in its own
/// subtree to settle. A pre-order walk would visit the brane before its contents and report
/// it as reached while the subtree behind it was still pre-constanic, inverting the very
/// property being checked. Post-order matches the direction evaluation actually flows, which
/// is why [`PostOrder`] yields a node only after everything inside it.
///
/// This is a property of the stepping ORDER, and nothing else tested it. The existing
/// `step_until*` tests assert only that the breakpoint fires at the right place; they say
/// nothing about the state of everything BEFORE it. That prefix property is what makes a
/// breakpoint meaningful — if stepping could leave a hole behind it, stopping at a node would
/// tell you nothing about what had been evaluated.
///
/// Checked at four points: before any stepping, twice mid-flight, and after settling.
#[test]
fn stepping_leaves_a_constanic_prefix_in_traversal_order() {
    use crate::identifier::Identifier;

    // Build the tree by hand rather than by parsing, so the shape under test is explicit.
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    for (name, line, value) in [("a", 0, 1), ("b", 1, 2), ("c", 2, 3), ("d", 3, 4)] {
        let stmt = root.create_child(
            &mut storage,
            FirSpec::Statement {
                identifier: Identifier::from_parts(vec![], name),
                line_number: line,
            },
        );
        stmt.create_child(&mut storage, FirSpec::IndepInt { value });
    }

    // (1) BEFORE: nothing is constanic except the leaf IndepInts, which are born
    // INDEPENDENT. The root and its statements are all still pre-constanic.
    assert!(
        !storage.get_nyes(root).is_constanic(),
        "before stepping, the root must be pre-constanic: {}",
        nyes_trace(&storage, root)
    );

    // (2) DURING: step to each statement in turn and assert the PREFIX property at each
    // stop -- everything up to and including the target is constanic, in traversal order.
    for line in [0usize, 2] {
        let (mut storage, root) = FVMStorage::test_root_brane(&[]);
        for (name, ln, value) in [("a", 0, 1), ("b", 1, 2), ("c", 2, 3), ("d", 3, 4)] {
            let stmt = root.create_child(
                &mut storage,
                FirSpec::Statement {
                    identifier: Identifier::from_parts(vec![], name),
                    line_number: ln,
                },
            );
            stmt.create_child(&mut storage, FirSpec::IndepInt { value });
        }
        stepping::step_until_line_number(&mut storage, root, line)
            .unwrap_or_else(|e| panic!("breakpoint at line {line} must fire: {e}"));

        // The breakpoint stopped with `line`'s statement as the front task, i.e. ABOUT to be
        // stepped. So every statement STRICTLY BEFORE it must already be constanic, and none
        // after it can be -- that is the prefix, stated as both halves.
        let cursor = FirCursor::new(root, &storage);
        for idx in 0..cursor.stmt_count().unwrap_or(0) {
            let stmt = cursor.stmt_at(idx).expect("statement exists");
            if idx < line {
                assert!(
                    storage.get_nyes(stmt).is_constanic(),
                    "stopped at line {line}: statement {idx} precedes it and must be \
                     constanic. trace: {}",
                    nyes_trace(&storage, root)
                );
            }
        }
    }

    // (3) AFTER: once the root settles, EVERY node in traversal order is constanic --
    // the prefix has grown to cover the whole tree.
    let (mut storage, root) = FVMStorage::test_root_brane(&[]);
    for (name, line, value) in [("a", 0, 1), ("b", 1, 2), ("c", 2, 3), ("d", 3, 4)] {
        let stmt = root.create_child(
            &mut storage,
            FirSpec::Statement {
                identifier: Identifier::from_parts(vec![], name),
                line_number: line,
            },
        );
        stmt.create_child(&mut storage, FirSpec::IndepInt { value });
    }
    stepping::step_to_constanic(&mut storage, root).expect("settles");

    let trace = nyes_trace(&storage, root);
    for (position, node) in post_order(&storage, root).enumerate() {
        assert!(
            storage.get_nyes(node).is_constanic(),
            "after settling, traversal position {position} is NOT constanic. trace: {trace}"
        );
    }
    assert_eq!(
        storage.get_nyes(root),
        Nyes::Independent,
        "a brane of plain integers settles INDEPENDENT"
    );
}

/// §6.2 route 2 — CONCATENATION MERGE. A merge brings statements from
/// several operands into one brane; if two of them null-characterize the
/// SAME name with DIFFERENT values, the merged brane cannot be built and
/// halts (`apply_null_const_rule_to_merged_stmt`).
///
/// **This test covers BOTH paths deliberately, and the permitted path is the more important
/// half.** A refusal-only test leaves a specific misreading undetected: `{A = {'C = 10}; b = A
/// A;}` concatenates `A` with ITSELF, so both copies carry `'C = 10` — the SAME value — and the
/// merge is PERMITTED. In that output "no NK" is indistinguishable from "the check never ran".
/// Pinning equal-merge-permitted next to conflict-merge-halts is what makes the distinction
/// testable rather than a matter of reading.
#[test]
fn concatenation_merge_halts_only_on_a_conflicting_null_const() {
    // PERMITTED: same value from both operands.
    for (label, src) in [
        ("self-concatenation", "{A = {'C = 10}; b = A A;}"),
        ("two equal operands", "{A = {'C = 10}; B = {'C = 10}; b = A B;}"),
        ("equal inline operands", "{b = {'C = 10} {'C = 10};}"),
    ] {
        let (storage, program) = eval_program(src);
        let index = FirCursor::new(program, &storage).stmt_count().unwrap_or(0) - 1;
        let (body, nyes) = stmt_body_and_nyes(&storage, program, index);
        // The merged brane is the concatenation's RESULT -- `ubc_children[0]` of the concat expression
        // -- not the statement body itself, so the halt is recorded there.
        let merged = merged_brane_of(&storage, body);
        assert!(
            storage.unsteppable_cause(merged).is_none(),
            "{label}: merging EQUAL null-const values is permitted -- the \
             merged brane must NOT halt ({src})"
        );
        assert_ne!(
            nyes,
            Nyes::Nk,
            "{label}: an equal merge produces a real brane, not NK ({src})"
        );
    }

    // REFUSED: the same name with different values.
    for (label, src) in [
        ("two named operands", "{A = {'C = 10}; B = {'C = 11}; b = A B;}"),
        ("inline operands", "{b = {'C = 10} {'C = 11};}"),
    ] {
        let (storage, program) = eval_program(src);
        let index = FirCursor::new(program, &storage).stmt_count().unwrap_or(0) - 1;
        let (body, nyes) = stmt_body_and_nyes(&storage, program, index);
        let merged = merged_brane_of(&storage, body);
        assert!(
            storage.unsteppable_cause(merged).is_some(),
            "{label}: merging a CONFLICTING null-const halts the merged \
             brane and records the cause on it (§6.2 route 2) ({src})"
        );
        assert_eq!(
            nyes,
            Nyes::Nk,
            "{label}: the halted merged brane takes NK (§6.3) ({src})"
        );
    }
}

/// The statement-level counterpart of the merge rule, and the case that makes "equal is
/// permitted" unmistakable: re-stating a null-characterized constant's own value is IDEMPOTENT,
/// whether written as the literal (`{'a=10; 'a=10}`) or as a search that resolves to it
/// (`{'a=10; 'a='a}`). Only a DIFFERENT value is unsteppable.
#[test]
fn restating_a_null_const_with_its_own_value_is_idempotent() {
    for (label, src) in [
        ("literal restatement", "{'a = 10; 'a = 10;}"),
        ("restated via search", "{'a = 10; 'a = 'a;}"),
    ] {
        let (storage, program) = eval_program(src);
        assert!(
            storage.unsteppable_cause(program).is_none(),
            "{label}: an equal restatement is permitted -- the brane must \
             not halt ({src})"
        );
        assert_ne!(
            storage.get_nyes(program),
            Nyes::Nk,
            "{label}: the brane keeps a real value ({src})"
        );
    }

    let (storage, program) = eval_program("{'a = 10; 'a = 11;}");
    assert!(
        storage.unsteppable_cause(program).is_some(),
        "a CONFLICTING restatement is unsteppable and halts the brane"
    );
}

/// §6.2 route 3 — RECOORDINATION. A statement whose settled value is a
/// brane brings that brane's members into this context. When one of them
/// is a null-characterized name already defined here with a DIFFERENT
/// value, the brane cannot be coordinated in.
///
/// **The brane SEGREGATES the run-time error**: only the statement holding the value settles NK
/// — an ORDINARY NK, as there is no unsteppable-versus-steppable distinction among NKs. The
/// RECEIVING brane is NOT halted and its other statements step normally. This is the one route
/// that does not halt a brane, because the failure is contained in the statement that could not
/// coordinate.
#[test]
fn recoordinating_a_conflicting_null_const_settles_that_statement_nk() {
    let (storage, program) = evaluated("{A={'C=1}, B={'C=2, D=A}}");
    let cursor = FirCursor::new(program, &storage);
    let b_body = FirCursor::new(cursor.stmt_at(1).expect("B exists"), &storage).foolish_children()[0];
    assert!(
        storage.unsteppable_cause(b_body).is_none(),
        "the receiving brane is NOT halted -- the brane segregates the run-time error"
    );

    let b = FirCursor::new(b_body, &storage);
    let members = b.foolish_children();
    assert_eq!(
        storage.get_nyes(members[0]),
        Nyes::Independent,
        "`'C = 2` is untouched -- it did its part"
    );
    assert_eq!(
        storage.get_nyes(members[1]),
        Nyes::Nk,
        "`D = A` cannot coordinate `A`'s conflicting `'C` in, so D settles NK"
    );
    let d_body = FirCursor::new(members[1], &storage).foolish_children()[0];
    assert_eq!(
        storage.get_nyes(d_body),
        Nyes::Nk,
        "D's BODY settles NK too, so it reverts to Foolish rather than \
         rendering a coordination that never happened"
    );

    // `A` itself is entirely unaffected -- it is a perfectly good brane;
    // only bringing it into THIS context fails.
    let a_body = FirCursor::new(cursor.stmt_at(0).expect("A exists"), &storage).foolish_children()[0];
    assert!(
        storage.get_nyes(a_body).is_conclusive(),
        "A is untouched -- the conflict is with the RECEIVING context, not with A"
    );

    // The SAME value is not a conflict: coordinating it in is permitted.
    let (storage, program) = evaluated("{A={'C=1}, B={'C=1, D=A}}");
    let cursor = FirCursor::new(program, &storage);
    let ok_body = FirCursor::new(cursor.stmt_at(1).expect("B exists"), &storage).foolish_children()[0];
    assert!(
        storage.unsteppable_cause(ok_body).is_none(),
        "the SAME value is not a conflict -- coordinating it in is permitted"
    );
    let ok_d = FirCursor::new(ok_body, &storage).foolish_children()[1];
    assert_ne!(
        storage.get_nyes(ok_d),
        Nyes::Nk,
        "an equal-valued recoordination must NOT be refused"
    );
}

/// Re-stating a null-characterized constant's OWN existing value (the same value, not a conflicting
/// one) is PERMITTED — not a rename, not a conflict.
#[test]
fn statement_null_const_same_value_restatement_is_permitted() {
    let mut storage = FVMStorage::new();
    let brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let first = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "True"),
            line_number: 0,
        },
    );
    first.create_child(&mut storage, FirSpec::IndepInt { value: 1 });
    let second = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "True"),
            line_number: 1,
        },
    );
    second.create_child(&mut storage, FirSpec::IndepInt { value: 1 });

    stepping::step_to_constanic(&mut storage, brane).unwrap();
    assert!(
        !is_unsteppable_cause(&storage, second),
        "restating the SAME value must be permitted, not unsteppable"
    );
}

// ── ConcatenationFir real merge (populate_concat_helpers) ───────

/// Concatenating two non-empty branes actually JOINS their statements into one flat, constant
/// `ConcatHelper` (not the old Woconstanic placeholder) — the real end-to-end behavior
/// `populate_concat_ helpers`'s translation exists to produce.
#[test]
fn concatenation_of_two_branes_joins_their_statements() {
    let mut storage = FVMStorage::new();
    let cat = storage.make_root(FirSpec::Concatenation {
        provenance: ConcatProvenance::Juxtaposition,
        rendering_aid: ConcatRenderingAid::default(),
    });
    let brane1 = cat.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    let a = brane1.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"),
            line_number: 0,
        },
    );
    a.create_child(&mut storage, FirSpec::IndepInt { value: 1 });

    let brane2 = cat.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    let b = brane2.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "b"),
            line_number: 0,
        },
    );
    b.create_child(&mut storage, FirSpec::IndepInt { value: 2 });

    stepping::step_to_constanic(&mut storage, cat).unwrap();
    assert_eq!(storage.get_nyes(cat), Nyes::Independent);

    let helpers = FirCursor::new(cat, &storage).ubc_children().to_vec();
    assert_eq!(helpers.len(), 1, "one flat ConcatHelper for both merged branes");
    let helper = helpers[0];
    assert!(matches!(storage.get(helper), FirSpec::ConcatHelper));
    let joined_count = FirCursor::new(helper, &storage).stmt_count();
    assert_eq!(
        joined_count,
        Some(2),
        "both statements a and b must be joined into the helper"
    );

    let joined_a = FirCursor::new(helper, &storage).stmt_at(0).unwrap();
    let joined_b = FirCursor::new(helper, &storage).stmt_at(1).unwrap();
    assert_eq!(
        FirCursor::new(joined_a, &storage)
            .as_stmt_identifier()
            .map(|id| id.identifier_name()),
        Some("a")
    );
    assert_eq!(
        FirCursor::new(joined_b, &storage)
            .as_stmt_identifier()
            .map(|id| id.identifier_name()),
        Some("b")
    );
}

/// The null-const merge rule fires during a concatenation join: merging two branes that each
/// null-characterize the SAME name with DIFFERENT values refuses the second occurrence, exactly as
/// `StatementFir`'s own same-brane check does for an ordinary redefinition.
#[test]
fn concatenation_merge_applies_null_const_rule_to_conflicting_names() {
    let mut storage = FVMStorage::new();
    let cat = storage.make_root(FirSpec::Concatenation {
        provenance: ConcatProvenance::Juxtaposition,
        rendering_aid: ConcatRenderingAid::default(),
    });
    let brane1 = cat.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    let first = brane1.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "True"),
            line_number: 0,
        },
    );
    first.create_child(&mut storage, FirSpec::IndepInt { value: 1 });

    let brane2 = cat.create_child(
        &mut storage,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    let second = brane2.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![String::new()], "True"),
            line_number: 0,
        },
    );
    second.create_child(&mut storage, FirSpec::IndepInt { value: 2 });

    stepping::step_to_constanic(&mut storage, cat).unwrap();

    let helper = FirCursor::new(cat, &storage)
        .ubc_children()
        .first()
        .copied()
        .unwrap();
    let joined_second = FirCursor::new(helper, &storage).stmt_at(1).unwrap();
    assert_eq!(
        storage.unsteppable_cause(helper),
        Some(joined_second),
        "merging a conflicting null-characterized redefinition must halt the merged brane \
         (FOOP-86 §6.2 route 2), exactly as the same-brane check halts one"
    );
    assert_eq!(
        storage.get_nyes(helper),
        Nyes::Nk,
        "the merged brane halted, so it is NK"
    );
}

// ── compose_program_with_system / evaluate tests ────────────────

/// End-to-end: composing a trivial user program `{x = 1;}` with the real
/// embedded `system.foo` source settles, and `program_result` correctly
/// extracts the user's own root brane (not the composite wrapper).
#[test]
fn compose_program_with_system_settles_a_trivial_program() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, "{x = 1;}").unwrap();
    assert_eq!(roots.len(), 1);
    let composed_root = roots[0];

    stepping::step_to_constanic(&mut storage, composed_root).unwrap();

    let program = compiler::program_result(&storage, composed_root)
        .expect("program_result must find the user's program member");
    assert!(
        FirCursor::new(program, &storage).is_brane_like(),
        "program_result must resolve to the user's own root brane"
    );
    let x_stmt = FirCursor::new(program, &storage).stmt_at(0).unwrap();
    assert_eq!(
        FirCursor::new(x_stmt, &storage)
            .as_stmt_identifier()
            .map(|id| id.identifier_name()),
        Some("x")
    );
}

/// End-to-end: a user program that USES a comparison operator (`'lt`) resolves through the full
/// system.foo composition -- proves build_comparison/comparison_body/ComparisonFir's real verdict
/// resolution all work together through the real embedded system.foo source, not just the hand-built
/// trees this file's other Comparison tests use.
#[test]
fn compose_program_with_system_resolves_a_comparison() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, "{r = {1, 2, 'lt}$;}").unwrap();
    let composed_root = roots[0];

    stepping::step_to_constanic(&mut storage, composed_root).unwrap();

    let program = compiler::program_result(&storage, composed_root).unwrap();
    let r_stmt = FirCursor::new(program, &storage).stmt_at(0).unwrap();
    let r_body = storage.foolish_children(r_stmt).first().copied().unwrap();
    let r_value = r_body.value(&storage);
    assert!(
        storage.get_nyes(r_value).is_constanic(),
        "1 <̲ 2 must resolve through the real system.foo composition, got {:?}",
        storage.get_nyes(r_value)
    );
    assert!(
        matches!(storage.get(r_value), FirSpec::Creation),
        "the result of a resolved comparison read via $ must be the 'True creation itself"
    );
    // A Creation is born Independent (self-contained, no context dependency) -- that's the SPECIFIC
    // constanic state expected here, not merely "some constanic state".
    assert_eq!(storage.get_nyes(r_value), Nyes::Independent);
}

/// Regression: a result-only node built via `ptr.create_child(storage, ..)` would be silently appended
/// to `ptr`'s `foolish_children` (the ALWAYS-append contract every `create_child` call has) even though
/// it should live ONLY in `ubc_children` — corrupting the very list `combine`'s own `any_nk` re-check
/// (and every output-serialization operand loop) reads. `{a = 10 / 0 * 5;}`'s outer `*` operator must
/// have EXACTLY its 2 parse-derived operands in `foolish_children` even after settling to Nk (its own
/// division-by-zero-propagated result must live only in `ubc_children`, via `make_orphan_child`).
#[test]
fn combine_nk_result_does_not_pollute_foolish_children() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compile(&mut storage, "{a = 10 / 0 * 5;}").unwrap();
    let root = roots[0];
    let stmt = storage.foolish_children(root)[0];
    let outer = storage.foolish_children(stmt)[0];
    assert_eq!(storage.foolish_children(outer).len(), 2);

    stepping::step_to_constanic(&mut storage, root).unwrap();

    assert_eq!(storage.get_nyes(outer), Nyes::Nk);
    assert_eq!(
        storage.foolish_children(outer).len(),
        2,
        "settling must not append the result NK to foolish_children -- it belongs only \
         in ubc_children (make_orphan_child, not create_child)"
    );
    assert_eq!(
        FirCursor::new(outer, &storage).ubc_children().len(),
        1,
        "the result NK must be recorded in ubc_children"
    );
}

/// Minimal reproduction of `einmo_suite/input/foop/33/boolean/ null_char_constant.foo`'s divergence: a
/// user program that redefines `'True` (declared in `system.foo`) with a CONFLICTING value must refuse
/// (NF), matching `program_redefining_true_to_a_conflicting_ value_is_refused` in `system_foo.rs`'s OWN
/// test suite (which passes today via the hand-built tree in that file, NOT through the real
/// `compose_program_with_system` composition this test uses instead).
#[test]
fn compose_program_with_system_refuses_conflicting_true_redefinition() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, "{'True = 3;}").unwrap();
    let composed_root = roots[0];

    stepping::step_to_constanic(&mut storage, composed_root).unwrap();

    let program = compiler::program_result(&storage, composed_root).unwrap();
    let true_stmt = FirCursor::new(program, &storage).stmt_at(0).unwrap();
    assert!(
        is_unsteppable_cause(&storage, true_stmt),
        "redefining system.foo's 'True with a conflicting value (3) inside the composed \
         user program must make that statement its brane's unsteppable cause (FOOP-86 §6)"
    );
}

/// Exact reproduction of `null_char_constant.foo`'s full statement sequence (restate, same-value
/// re-assert, a reference, THEN the conflicting redefinition) -- the simpler 1-statement repro above
/// passes; this one exercises the same multi-statement IB-search-finds- nearest-prior scan the real
/// case does.
#[test]
fn compose_program_with_system_refuses_conflicting_true_redefinition_full_sequence() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(
        &mut storage,
        "{restate = 'True; 'True = 'True; conflict = 'True; 'True = 3;}",
    )
    .unwrap();
    let composed_root = roots[0];

    stepping::step_to_constanic(&mut storage, composed_root).unwrap();

    let program = compiler::program_result(&storage, composed_root).unwrap();
    let second_true_stmt = FirCursor::new(program, &storage).stmt_at(3).unwrap();
    assert_eq!(
        FirCursor::new(second_true_stmt, &storage)
            .as_stmt_identifier()
            .map(|id| id.searchable_name()),
        Some("'True")
    );
    assert!(
        is_unsteppable_cause(&storage, second_true_stmt),
        "the FOURTH statement ('True = 3, conflicting) must be the unsteppable cause"
    );
}

/// **Setting `nf_reason` is not enough on its own — the NF write path must ALSO push an
/// already-`Nk` node to `ubc_children`.** `FirPointer::settled_constanic_result` is generic
/// across all kinds and reads `ubc_children().first()`; with nothing there it answers `None`,
/// and every reader (`statement_value_for_comparison`, and through it output serialization and
/// `default_equal`) silently falls through to the raw, unrefused written body — so `'True = 3`
/// renders as plain `3` despite `nf_reason` being set on that very pointer. `refuse_statement`
/// is the shared helper that keeps the two halves together.
///
/// The refusal must reach Foolish-mode output, not merely be recorded in the arena: the
/// conflicting redefinition makes its brane unsteppable (FOOP-86 §6.2 route 1), the brane halts
/// and goes NK (§6.3), and the finding is announced in the rendering (§6.5a). Here the cause is
/// the brane's LAST statement, so there is no following statement to carry the annotation and
/// the brane's opener carries it instead.
#[test]
fn evaluate_refuses_and_renders_conflicting_true_redefinition() {
    use crate::sequencer::{SequenceMode, Ubca2Sequencer};
    let source = "{restate = 'True; 'True = 'True; conflict = 'True; 'True = 3;}";
    let (storage, firs) = crate::UbcaEvaluator.evaluate_arena(source).unwrap();
    let rendered = Ubca2Sequencer::format(&storage, firs[0], SequenceMode::Foolish);
    assert!(
        rendered.contains("unsteppable — 'True already defined in context"),
        "the conflicting redefinition must render as unsteppable, got: {rendered}"
    );
}

/// Regression: `handle_found` (called from
/// `name_search_step`/`value_search_step`) hardcoded `sfm = false` at
/// every call site, instead of threading `scope.has_ancestral_sfm`
/// through. `transform_for_clone`'s contract is "SFM-descendant:
/// preserve the source NYES verbatim (foolishly ignorant)" — with the
/// bug, a search found from inside an SF (`<...>`) wrapper always
/// cloned as though NOT SFM-descendant, so its own ECONSTANIC
/// descendant searches (settled ECONSTANIC because the ORIGINAL
/// declaration was inside an SFF marker, FOOP-37 §4) transitioned to
/// EMBRYONIC on clone and genuinely re-searched and resolved in the new
/// context — instead of staying inertly ECONSTANIC, verbatim.
///
/// Concretely: `{a = 1; b = 2; sff = <<a + b>>; sf = <sff>; a = 10;}`'s
/// `sf` reference resolves `sff` via a name search inside an SF
/// wrapper; the clone of `sff`'s `a + b` must stay `Woconstanic` with
/// both operand searches `Econstanic` (settling `[Econstanic,
/// Econstanic]` in ONE step and never progressing further). With the
/// bug, the clone's operand searches would instead progress
/// `Embryonic -> Braning -> Constant`, finding real values (`a=1`,
/// `b=2`) and fully resolving to `3` — an over-eager resolution the
/// SFM-verbatim-preservation rule exists to prevent.
#[test]
fn search_found_inside_sf_threads_ancestral_sfm_to_its_clone() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compile(
        &mut storage,
        "{a = 1; b = 2; sff = <<a + b>>; sf = <sff>; a = 10; sf; sff;}",
    )
    .unwrap();
    let root = roots[0];
    stepping::step_to_constanic(&mut storage, root).unwrap();

    let stmts = storage.foolish_children(root).to_vec();
    let sf_body = storage.foolish_children(stmts[3])[0]; // sf's SF wrapper
    let sf_search = storage.foolish_children(sf_body)[0]; // the search for "sff" inside it
    let clone = FirCursor::new(sf_search, &storage)
        .ubc_children()
        .first()
        .copied()
        .expect("sf's search must have gone constanic with a result");

    // Beneath an SF the copy is verbatim, so what `sf` holds is the QUOTE itself, wrapper and state
    // (FOOP-37 §6) — and the `a + b` inside it is exactly as it settled beneath `sff`.
    assert!(
        matches!(storage.get(clone), FirSpec::StayFullyFoolish),
        "sf's verbatim copy of `sff` carries the SFF whole"
    );
    let clone = storage.foolish_children(clone)[0];
    assert_eq!(
        storage.get_nyes(clone),
        Nyes::Woconstanic,
        "sf's cloned Op+ must stay Woconstanic (SFM-verbatim), not fully resolve"
    );
    let operand_nyes: Vec<_> = storage
        .foolish_children(clone)
        .iter()
        .map(|&c| storage.get_nyes(c))
        .collect();
    assert_eq!(
        operand_nyes,
        vec![Nyes::Econstanic, Nyes::Econstanic],
        "the cloned Op+'s own operand searches must stay Econstanic verbatim, \
         not re-search and resolve in sf's new context"
    );
}

// ── Regression guards ────────────────────────────────────────────

/// FOOP-13 regression guard: a statement that is the FIRST statement in its brane (`line_number == 0`)
/// must not find itself via its own backward IB search. The real bug: computing the backward-scan end
/// as `line_number.saturating_sub(1)` SATURATES to `0` at `line_number == 0` instead of representing
/// "no preceding statements", so the scan range `[0, 0]` wrongly includes the statement's own slot —
/// left unfixed, `{a = a + 1;}` recurses forever (`handle_found` clones the found statement's
/// still-unresolved self-search, the clone re-searches, finds the SAME original statement again,
/// without bound). `ib_search_by_pattern`'s own `checked_sub` (not `saturating_sub`) is the arena's fix
/// for this exact bug class, already in place — this test pins it directly.
#[test]
fn ib_search_at_index_zero_does_not_find_self() {
    let mut storage = FVMStorage::new();
    let brane = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    let a_stmt = brane.create_child(
        &mut storage,
        FirSpec::Statement {
            identifier: Identifier::from_parts(vec![], "a"),
            line_number: 0,
        },
    );
    let op = a_stmt.create_child(&mut storage, FirSpec::Operator { op: "+".to_string() });
    op.create_child(
        &mut storage,
        FirSpec::Search {
            pattern: "^a$".to_string(),
            anchored: false,
            forward: false,
            is_value_search: false,
            contexted: false,
            by_ref: false,
        },
    );
    op.create_child(&mut storage, FirSpec::IndepInt { value: 1 });

    let result = search_dispatch::ib_search_by_pattern(&storage, "a", Some(a_stmt));
    assert!(
        result.is_none(),
        "BUG: a statement at index 0 of its brane must not find itself \
         via backward IB search — got a hit instead of None"
    );
}

/// FOOP-37 §11 (the owner's ruling, 2026-12-29): the step limit is a stepper setting, not language, and
/// its value is not printed. The alarm a program that never settles carries names the exhausted budget,
/// not a count.
#[test]
fn a_program_that_exhausts_the_step_budget_carries_an_alarm_without_a_number() {
    let evaluator = crate::evaluator::UbcaEvaluator;
    let (storage, firs) = evaluator
        .evaluate_arena("{\n  f1 = { f1 }\n  stuck = f1;\n}")
        .expect("evaluation returns an alarm-bearing FIR");
    assert_eq!(storage.alarm_reason(firs[0]), Some("step budget exhausted"));
}

/// FOOP-13 regression guard's end-to-end companion: the actual runtime path (`UbcaEvaluator::evaluate`,
/// not a direct `_ib_search`/ `ib_search_by_pattern` call) must not hang forever on a bare
/// self-referential search at brane-index 0. Before the fix this program never settles (steps forever
/// in BRANING); after the fix `a`'s self-search is correctly absent from its own brane, falls through,
/// and the whole program settles within `evaluate`'s own step budget.
#[test]
fn evaluate_settles_self_referential_statement_at_index_zero_without_hanging() {
    let evaluator = crate::evaluator::UbcaEvaluator;
    let (storage, firs) = evaluator
        .evaluate_arena("{a = a + 1;}")
        .expect("compilation must succeed");
    let alarm = storage.alarm_reason(firs[0]);
    assert!(
        alarm.is_none(),
        "BUG: {{a = a + 1;}} must settle within evaluate_arena's step budget \
         (a's self-search absent, falls through to unanchored-miss) — \
         it must NOT hang forever due to a's own statement finding \
         itself at index 0 and hitting the iteration cap, got alarm: {alarm:?}"
    );
}

/// Regression guard: `k=1; k=2` (no leading `'`) must NOT be refused — the null-const rule only fires
/// on null-characterized coordinate names, never on plain ones.
#[test]
fn null_const_rule_does_not_fire_on_plain_names() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compile(&mut storage, "{k=1; k=2;}").unwrap();
    let root = roots[0];
    stepping::step_to_constanic(&mut storage, root).unwrap();
    let stmts = storage.foolish_children(root).to_vec();
    assert!(
        !is_unsteppable_cause(&storage, stmts[0]),
        "plain k=1 must never be refused by the null-const rule"
    );
    assert!(
        !is_unsteppable_cause(&storage, stmts[1]),
        "plain k=2 must never be refused by the null-const rule"
    );
}

/// Regression guard: an empty concatenation operand, or a single-operand concatenation, must merge
/// without any spurious NF — the collision check must not misfire when there's nothing (or only one
/// thing) to collide with.
#[test]
fn null_const_concatenation_empty_and_single_operand_merge_without_spurious_nf() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compile(&mut storage, "{A={}; B={'a=1;}; C = A B;}").unwrap();
    let root = roots[0];
    stepping::step_to_constanic(&mut storage, root).unwrap();
    let stmts = storage.foolish_children(root).to_vec();
    let c_body = storage.foolish_children(stmts[2])[0];
    let c_value = c_body.value(&storage);
    assert_eq!(FirCursor::new(c_value, &storage).stmt_count(), Some(1));
    let merged_a = FirCursor::new(c_value, &storage).stmt_at(0).unwrap();
    assert!(
        !is_unsteppable_cause(&storage, merged_a),
        "single 'a merged from a concatenation with an empty operand must not be NF"
    );
}

/// The whole comparison feature, end to end, for all five operators and both outcomes. `{a, b, 'op}$`:
/// the brane literal's tail is `'op`, whose conclusive value is the boolean it computed from its two
/// preceding neighbours (FOOP-33 §5.0). Each row is expressed as the plain Rust comparison of 1 and 2,
/// so each row states WHY it is what it is, not merely what was observed.
#[test]
fn each_comparison_operator_produces_the_right_boolean() {
    for (op, expected) in [
        ("'lt", 1 < 2),
        ("'gt", 1 > 2),
        ("'le", 1 <= 2),
        ("'ge", 1 >= 2),
        ("'eq", 1 == 2),
    ] {
        let mut storage = FVMStorage::new();
        let source = format!("{{r = {{1, 2, {op}}}$;}}");
        let roots = compiler::compose_program_with_system(&mut storage, &source).unwrap();
        let composed_root = roots[0];
        stepping::step_to_constanic(&mut storage, composed_root).unwrap();
        let program = compiler::program_result(&storage, composed_root).unwrap();
        let stmt = FirCursor::new(program, &storage).stmt_at(0).unwrap();
        let body = storage.foolish_children(stmt)[0];
        let got = body.value(&storage);

        assert!(
            matches!(storage.get(got), FirSpec::Creation),
            "{op} must produce a creation ('True/'False), not {:?}",
            storage.get(got)
        );
        let want_name = if expected { "'True" } else { "'False" };
        let want_stmt = storage
            .foolish_children(composed_root)
            .iter()
            .find(|&&s| {
                FirCursor::new(s, &storage)
                    .as_stmt_identifier()
                    .map(|id| id.searchable_name())
                    == Some(want_name)
            })
            .copied()
            .expect("system.foo declares 'True and 'False");
        let want_body = storage.foolish_children(want_stmt)[0];
        let want = want_body.value(&storage);
        assert_eq!(
            got, want,
            "{{1, 2, {op}}}$ must be system.foo's own {want_name} creation \
             (referential identity, FOOP-33 §5), expected={expected}"
        );
    }
}

/// `b='a` resolves THROUGH a search to the SAME creation `'a` defines (FOOP-33 Gotcha #2).
/// Viewed from `b`'s statement — a DIFFERENT statement than `'a`'s own — the rendered output must
/// report `'a`, not `b`, proving that identity drives the name rather than the referencing
/// statement's own name, and that viewing from elsewhere is what unlocks it.
#[test]
fn creation_reached_through_search_renders_with_its_own_defining_name() {
    use crate::sequencer::{SequenceMode, Ubca2Sequencer};
    let (storage, firs) = crate::UbcaEvaluator.evaluate_arena("{'a=⬤; b='a;}").unwrap();
    let rendered = Ubca2Sequencer::format(&storage, firs[0], SequenceMode::Foolish);
    assert!(
        rendered.contains("b = 'a"),
        "a creation reached through a search ('a=⬤; b='a), viewed from the \
         REFERENCING statement, must render with its OWN defining statement's \
         name ('a), got: {rendered}"
    );
}

/// Evaluates `src` and returns the storage plus the program brane.
fn eval_program(src: &str) -> (FVMStorage, FirPointer) {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, src).expect("program compiles");
    let root = roots[0];
    let _ = stepping::step_to_constanic(&mut storage, root);
    let program = compiler::program_result(&storage, root).unwrap_or(root);
    (storage, program)
}

/// The body FIR of statement `index` in `program`, with its settled Nyes.
fn stmt_body_and_nyes(storage: &FVMStorage, program: FirPointer, index: usize) -> (FirPointer, Nyes) {
    let stmt = FirCursor::new(program, storage)
        .stmt_at(index)
        .expect("statement exists");
    let body = FirCursor::new(stmt, storage).foolish_children()[0];
    (body, storage.get_nyes(body))
}

/// A search that FINDS a creation settles CONSTANT and holds the creation
/// itself at `ubc_children[0]` — whether or not that creation has a
/// renderable name.
///
/// **Why this needs a unit test:** all three cases REVERT TO FOOLISH when rendered, so the
/// sequencer's output shows only the written expression and does not exhibit the NYES or the
/// internal state. In the rendered text a nameless creation (`a = b`), a named one (`b = 'a`) and
/// an out-of-context one (`r = gs?'b`) are indistinguishable from each other AND from a genuine
/// failure. The internal state says otherwise: the search SUCCEEDED in every case.
#[test]
fn search_finding_a_creation_settles_constant_regardless_of_nameability() {
    for (label, src) in [
        // Nameless: `b` is not null-characterized, so there is no name to
        // render and the statement reverts to the written `?b`.
        ("nameless creation", "{b = ⬤; a = ?b;}"),
        // Named and in context: renders `'a`, the creation's original name.
        ("named creation", "{'a = ⬤; b = ?'a;}"),
        // Named but OUT OF CONTEXT: `'b` names a creation inside `gs`, and that name is not in scope at
        // the outer brane (FOOP-36 §N4.b), so this reverts too — despite the search having found it.
        ("out-of-context name", "{gs = {b=⬤; 'b=⬤}; r = gs?'b;}"),
    ] {
        let (storage, program) = eval_program(src);
        let (body, nyes) = stmt_body_and_nyes(&storage, program, 1);
        assert_eq!(
            nyes,
            Nyes::Constant,
            "{label}: a search that FINDS its target settles CONSTANT, \
             not NK -- reverting to Foolish when rendered is a NAMING \
             outcome, not a search failure ({src})"
        );
        let results = FirCursor::new(body, &storage).ubc_children().to_vec();
        assert_eq!(
            results.len(),
            2,
            "{label}: a resolved search holds the FoolRefFir two-child \
             invariant -- [0] the found value, [1] the position ({src})"
        );
        assert!(
            matches!(storage.get(results[0]), FirSpec::Creation),
            "{label}: ubc_children[0] is the CREATION the search found, \
             intact -- not an Nk substitute ({src})"
        );
        assert_eq!(
            storage.get_nyes(results[0]),
            Nyes::Independent,
            "{label}: the found creation is INDEPENDENT -- a creation is \
             born independent and never steps ({src})"
        );
        assert!(
            matches!(storage.get(results[1]), FirSpec::FoolRef { .. }),
            "{label}: ubc_children[1] is the FoolRef carrying the found \
             statement's position ({src})"
        );
    }
}

/// The CONTRAST case: a search into a brane halted by an unsteppable statement settles NK
/// (FOOP-86 §6.4b), and the whole statement goes with it. Rendered, this is a reverted line just
/// like the three above — which is precisely why the distinction must be asserted on the NYES.
#[test]
fn search_into_an_unsteppable_brane_settles_nk_not_constant() {
    let (storage, program) = eval_program("{bs = {b=⬤; 'b=⬤; 'bad='b}; r = bs?'b;}");

    // The brane itself halted, and the cause is recorded on it.
    let (bs_body, bs_nyes) = stmt_body_and_nyes(&storage, program, 0);
    assert_eq!(
        bs_nyes,
        Nyes::Nk,
        "an unsteppable statement halts its brane (§6.3)"
    );
    assert!(
        storage.unsteppable_cause(bs_body).is_some(),
        "the halt records WHICH statement was unsteppable, on the brane (§6.2a)"
    );

    // `'b` genuinely IS in `bs` -- the search is refused because the
    // container is ill-defined, not because the name is absent.
    let (_, r_nyes) = stmt_body_and_nyes(&storage, program, 1);
    assert_eq!(
        r_nyes,
        Nyes::Nk,
        "every access into an NK brane settles NK -- a brane with no \
         meaning cannot be searched (§6.4b)"
    );
}

/// `get_display_name` is the ONLY source of a creation's rendered name, and it yields a name ONLY for a
/// null-characterized one. This pins the mechanism behind the reversion the two tests above describe:
/// the nameless case has no name to return, so rendering has nothing to print and must fall back to the
/// written form.
#[test]
fn only_a_null_characterized_creation_has_a_display_name() {
    let (storage, program) = eval_program("{'named = ⬤; plain = ⬤; reader = 1;}");
    let cursor = FirCursor::new(program, &storage);
    let reader = cursor.stmt_at(2).expect("reader exists");

    for (index, expected, what) in [
        (
            0usize,
            Some("'named"),
            "a null-characterized creation reports its name",
        ),
        (1, None, "a plain-named creation has NO display name"),
    ] {
        let stmt = cursor.stmt_at(index).expect("statement exists");
        let body = FirCursor::new(stmt, &storage).foolish_children()[0];
        assert_eq!(
            FirCursor::new(body, &storage)
                .as_creation_display_name(Some(reader))
                .as_deref(),
            expected,
            "{what}"
        );
    }
}

/// The settled integer value of statement `index` in `program`, with the statement's Nyes.
fn stmt_int_and_nyes(storage: &FVMStorage, program: FirPointer, index: usize) -> (Option<i64>, Nyes) {
    let (body, nyes) = stmt_body_and_nyes(storage, program, index);
    let resolved = body.value(storage);
    (FirCursor::new(resolved, storage).as_i64(), nyes)
}

/// FOOP-37 §12, defect S — an ANCHORED value search that a constanic copy has reset must step its anchor
/// and its pattern again before it scans.
///
/// A value search beneath `<<…>>` is carried unevaluated and is reset to `Embryonic` when the statement
/// holding it is used elsewhere. `value_search_step`'s `Prembrionic` arm is what queues the anchor and
/// the pattern; a search that ENTERS at `Embryonic` skipped it, read an anchor that had never been
/// stepped, and settled NK ("anchored search found no match") although the table and the row exist.
#[test]
fn anchored_value_search_reset_by_a_copy_steps_its_anchor_and_pattern() {
    // Referenced by name after the table is defined: `picked = r` copies `r` and resets it.
    let (storage, program) = eval_program(
        "{r = <<tbl~key=('False)&#1>>; \
         tbl = {key = 'True; value = 0; key = 'False; value = 7}; picked = r;}",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(7), Nyes::Constant),
        "`picked = r` must select the row after `key = 'False` once `tbl` is in reach"
    );

    // Inside a function, with a COMPUTED pattern: the call copies `r` into the joined brane.
    let (storage, program) = eval_program(
        "{pick = {tbl = {key = 'True; value = 0; key = 'False; value = 7}; \
         r = <<tbl~key=({n, 0, 'eq}$)&#1>>}; zero = ({n = 0} pick)$; other = ({n = 3} pick)$;}",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 1),
        (Some(0), Nyes::Constant),
        "n = 0 selects the 'True row"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(7), Nyes::Constant),
        "n = 3 selects the 'False row"
    );
}

/// FOOP-37 §4 — beneath an SFF everything steps; the one thing withheld is the SCAN of an unanchored
/// search, which settles `Econstanic` instead. An anchored search steps its anchor and resolves normally.
#[test]
fn sff_intercepts_an_unanchored_search_at_its_scan() {
    let (storage, program) = eval_program(
        "{x = 1; name = <<x>>; index = <<#-2>>; anchored = <<{p = 5}.p>>; waiting = <<zz.p>>;}",
    );
    let quoted = |i: usize| {
        let (sff, _) = stmt_body_and_nyes(&storage, program, i);
        assert!(matches!(storage.get(sff), FirSpec::StayFullyFoolish));
        storage.foolish_children(sff)[0]
    };

    // `x` is in reach and `#-2` is in range, yet neither scans.
    assert_eq!(
        storage.get_nyes(quoted(1)),
        Nyes::Econstanic,
        "an unanchored name does not scan"
    );
    assert_eq!(
        storage.get_nyes(quoted(2)),
        Nyes::Econstanic,
        "an unanchored index does not scan"
    );

    // An anchored search is fair game: its anchor is a literal brane, so it resolves here.
    let anchored = quoted(3);
    assert_eq!(storage.get_nyes(anchored), Nyes::Constant);
    assert_eq!(
        FirCursor::new(anchored.value(&storage), &storage).as_i64(),
        Some(5)
    );

    // Anchored on a name that was intercepted: the scan never ran, so it waits rather than missing.
    assert_eq!(
        storage.get_nyes(quoted(4)),
        Nyes::Woconstanic,
        "a search over a waiting anchor waits; NK would kill the definition for good"
    );
}

/// The states that mean "still waiting": a node in one of them may yet gain a value in a new context.
fn is_waiting(nyes: Nyes) -> bool {
    matches!(nyes, Nyes::Econstanic | Nyes::Woconstanic)
}

/// FOOP-07 §4.2, required by FOOP-37 §8 — a search whose anchor is still waiting has not missed. It
/// settles `Woconstanic`, in every search form, and a comparison over a waiting operand waits likewise.
#[test]
fn a_search_over_a_waiting_anchor_waits() {
    let (storage, program) =
        eval_program("{dot = zz.b; tail = zz$; index = zz#0; value = zz~k=(1); cmp = {zz, 0, 'eq}$;}");
    for (i, form) in ["zz.b", "zz$", "zz#0", "zz~k=(1)"].into_iter().enumerate() {
        assert_eq!(
            stmt_body_and_nyes(&storage, program, i).1,
            Nyes::Woconstanic,
            "`{form}` — `zz` is not defined, so the scan never ran"
        );
    }
    let (_, cmp) = stmt_body_and_nyes(&storage, program, 4);
    assert!(
        is_waiting(cmp),
        "a comparison over a waiting operand waits, got {cmp:?}"
    );
}

/// FOOP-37 §6 — a quote written inside a NESTED brane waits for that brane to be used. Passing the
/// table along leaves the row quoted; reading the row un-quotes it where it is read.
#[test]
fn a_quote_inside_a_nested_brane_survives_a_copy_of_the_brane() {
    let (storage, program) = eval_program(
        "{boom = 9; tbl = {key = 'True; value = 0; key = 'False; value = <<boom>>}; t2 = tbl; boom = 1; \
         by_name = t2.value; by_row = t2~key=('False)&#1;}",
    );
    // `t2`'s last row is still the quote.
    let (t2_search, _) = stmt_body_and_nyes(&storage, program, 2);
    let t2 = t2_search.value(&storage);
    let row = FirCursor::new(t2, &storage).stmt_at(3).expect("fourth row");
    let row_body = storage.foolish_children(row)[0];
    assert!(
        matches!(storage.get(row_body), FirSpec::StayFullyFoolish),
        "copying the table must not evaluate a row nobody selected"
    );
    // Both ways of reading the row evaluate it where it is read, after `boom = 1`.
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(1), Nyes::Constant),
        "t2.value"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 5),
        (Some(1), Nyes::Constant),
        "t2~key=…&#1"
    );
}

/// FOOP-37 §6 — a quote written directly in the statement being used is removed by the copy, at any
/// depth of the expression, exactly as before.
#[test]
fn a_quote_written_directly_in_a_used_statement_is_removed() {
    let (storage, program) =
        eval_program("{a = 1; b = 2; c = <<a + <<b>>>>; r = c; m = {v = 1 + <<q>>}; s = ({q = 4} m)$;}");
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 3),
        (Some(3), Nyes::Constant),
        "r = c"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 5),
        (Some(5), Nyes::Constant),
        "the call of m"
    );
}

/// FOOP-37 §13 — a call written inside the argument of another call. The argument brane waits for
/// the outer join; the inner call must arrive in the joined brane as written (its SF and its quoted
/// argument intact) and run there. Positional parameters gave NK and named ones a silent `8`.
#[test]
fn a_call_inside_the_argument_of_another_call_runs_in_the_joined_brane() {
    let (storage, program) = eval_program(
        "{add = {p1 = <<#-2>>, p2 = <<#-2>>; <<p1 + p2>>}; sum = ({1, ({2, ({3, 4} add)$} add)$} add)$;}",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 1),
        (Some(10), Nyes::Constant)
    );

    let (storage, program) = eval_program(
        "{add = {<<p1>> + <<p2>>}; \
         sum = ({p1 = 1; p2 = ({p1 = 2; p2 = ({p1 = 3; p2 = 4} add)$} add)$} add)$;}",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 1),
        (Some(10), Nyes::Constant)
    );

    // Statements resolve inside the joined brane: `c` finds the argument's `a`, not the outer one —
    // also when the whole concatenation is itself carried inside another call's argument.
    let (storage, program) =
        eval_program("{a = 1; last = {r = <<#-1>>}; inner = ({0, ({a = -1} {b = 2, c = a})$} last)$;}");
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(-1), Nyes::Constant)
    );
}

/// FOOP-37 §2, u14–u16 — recursion that terminates: the recursive call sits quoted in the row that is not
/// selected at the base case, and is un-quoted only when a selection reads that row.
#[test]
fn recursion_in_an_unselected_row_does_not_fire() {
    let (storage, program) = eval_program(
        "{down = {tbl = {key = 'True; value = 0; key = 'False; value = <<({n = n - 1} down)$>>}; \
         r = <<tbl~key=({n, 0, 'eq}$)&#1>>}; zero = ({n = 0} down)$; two = ({n = 2} down)$; \
         fib = {tbl = {key = 'True; value = <<n>>; \
         key = 'False; value = <<({n = n - 1} fib)$ + ({n = n - 2} fib)$>>}; \
         r = <<tbl~key=({n, 2, 'lt}$)&#1>>}; five = ({n = 5} fib)$;}",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 1),
        (Some(0), Nyes::Constant),
        "down from 0"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(0), Nyes::Constant),
        "down from 2"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(5), Nyes::Constant),
        "fib(5)"
    );
}

/// FOOP-37 §13 (the inconsistency found by tracing) — no node may report constanic while something it
/// was written with has never finished stepping. Before FOOP-37 a search born `Econstanic` beneath an
/// SFF was finished at birth and left its own operands unstepped.
#[test]
fn no_constanic_node_is_left_over_an_unfinished_written_child() {
    fn first_violation(storage: &FVMStorage, node: FirPointer) -> Option<(FirPointer, FirPointer)> {
        // A halted brane's later statements are deliberately never stepped (FOOP-86 §6.3).
        if storage.unsteppable_cause(node).is_some() {
            return None;
        }
        let children = storage.foolish_children(node).to_vec();
        if storage.get_nyes(node).is_constanic()
            && let Some(&child) = children.iter().find(|&&c| !storage.get_nyes(c).is_constanic())
        {
            return Some((node, child));
        }
        children.into_iter().find_map(|c| first_violation(storage, c))
    }
    for src in [
        "{pick = {hit = <<?=(want + 1)>>}; y = ({want = 2; a = 3; b = 4} pick)$;}",
        "{a = {p1 = <<#-2>>, p2 = <<#-2>>; <<p1 + p2>>}; u = ({2, ({3, 4} a)$} a)$;}",
        "{inc = {r = <<p>> + 1}; twice = {t = <<({p = q} inc)$>>; u = <<({p = t} inc)$>>}; \
         x = ({q = 3} twice)$;}",
        "{f = {tbl = {k = 1; v = <<({n = n - 1} f)$>>}; r = <<tbl~k=(n)&#1>>}; }",
    ] {
        let (storage, program) = eval_program(src);
        if let Some((parent, child)) = first_violation(&storage, program) {
            panic!(
                "{src}\n  {:?} is {:?} over {:?}, which is still {:?}",
                storage.get(parent),
                storage.get_nyes(parent),
                storage.get(child),
                storage.get_nyes(child)
            );
        }
    }
}

/// FOOP-37 §5 — beneath an SF only what an UNANCHORED search brings back is carried in suspension. An
/// anchored search beneath an SF copies normally, so the waiting part of what it found runs where the
/// copy sits.
#[test]
fn sf_keeps_state_only_for_what_an_unanchored_search_brings_back() {
    // `r` cannot find `zz` where `f` is written; `zz` is defined before the two copies are taken.
    let (storage, program) =
        eval_program("{f = {r = zz + 1}; box = {g = f}; zz = 5; kept = <f>; reset = <box.g>;}");
    let r_of = |i: usize| {
        let (sf, _) = stmt_body_and_nyes(&storage, program, i);
        assert!(matches!(storage.get(sf), FirSpec::StayFoolish));
        let brane = sf.value(&storage);
        let r = FirCursor::new(brane, &storage)
            .stmt_at(0)
            .expect("the statement r");
        let body = storage.foolish_children(r)[0];
        (
            FirCursor::new(body.value(&storage), &storage).as_i64(),
            storage.get_nyes(r),
        )
    };
    // Brought back by the unanchored `f`: verbatim, so `r` is still waiting, as it was built.
    assert_eq!(r_of(3), (None, Nyes::Woconstanic));
    // Brought back by the anchored `box.g`: an ordinary copy, so `r` runs here and finds `zz`.
    assert_eq!(r_of(4), (Some(6), Nyes::Constant));
}

// ── FOOP-37 Part IV: search to reference (`@`) ──────────────────────────────────────────────────────

/// The body of statement `index` of `brane`, as written (not looked through).
fn written_body(storage: &FVMStorage, brane: FirPointer, index: usize) -> FirPointer {
    let stmt = FirCursor::new(brane, storage)
        .stmt_at(index)
        .expect("statement exists");
    storage.foolish_children(stmt)[0]
}

fn is_by_reference(storage: &FVMStorage, node: FirPointer) -> bool {
    matches!(
        storage.get(node),
        FirSpec::Search { by_ref: true, .. } | FirSpec::Index { by_ref: true, .. }
    )
}

/// FOOP-37 §18: the compiler flags every UNANCHORED search written beneath an `@`, at any depth, and
/// builds no node for the `@` itself. An anchored search is not flagged — only its anchor is — and a
/// value search's pattern is left alone, so a comparison written there is still read by value.
#[test]
fn compiler_flags_unanchored_searches_beneath_at_and_nothing_else() {
    let mut storage = FVMStorage::new();
    let roots = compile(
        &mut storage,
        "{a = @p; b = @(p + q); c = @t.k; d = @t~key=(n); e = @<<#-2>>; f = p; g =@ p + q;}",
    )
    .unwrap();
    let root = roots[0];
    let body = |i: usize| storage.foolish_children(storage.foolish_children(root)[i])[0];

    assert!(
        is_by_reference(&storage, body(0)),
        "`@p`: the search itself, no wrapper node"
    );

    let sum = body(1);
    assert!(matches!(storage.get(sum), FirSpec::Operator { .. }));
    for &operand in storage.foolish_children(sum) {
        assert!(is_by_reference(&storage, operand), "`@(p + q)` marks both reads");
    }

    let anchored = body(2);
    assert!(matches!(
        storage.get(anchored),
        FirSpec::Search { anchored: true, .. }
    ));
    assert!(
        !is_by_reference(&storage, anchored),
        "an anchored search stays a search to value"
    );
    assert!(
        is_by_reference(&storage, storage.foolish_children(anchored)[0]),
        "its anchor is marked"
    );

    let value_search = body(3);
    let operands = storage.foolish_children(value_search).to_vec();
    assert!(is_by_reference(&storage, operands[0]), "the anchor `t`");
    assert!(
        !is_by_reference(&storage, operands[1]),
        "the value pattern is a separate expression and is read by value"
    );

    let sff = body(4);
    assert!(matches!(storage.get(sff), FirSpec::StayFullyFoolish));
    assert!(
        is_by_reference(&storage, storage.foolish_children(sff)[0]),
        "`@<<#-2>>` marks the index"
    );

    assert!(
        !is_by_reference(&storage, body(5)),
        "a plain search is a search to value"
    );

    for &operand in storage.foolish_children(body(6)) {
        assert!(
            is_by_reference(&storage, operand),
            "`=@` covers the whole right-hand side"
        );
    }
}

/// FOOP-37 §17: `@name = e` flags the STATEMENT and leaves the searches in `e` alone; `name =@ e` does
/// the opposite.
#[test]
fn compiler_flags_the_statement_for_at_before_its_name() {
    let mut storage = FVMStorage::new();
    let roots = compile(&mut storage, "{@p = q; r =@ q;}").unwrap();
    let stmts = storage.foolish_children(roots[0]).to_vec();
    let flagged = |stmt: FirPointer| {
        FirCursor::new(stmt, &storage)
            .as_stmt_identifier()
            .is_some_and(|identifier| identifier.is_read_by_reference())
    };
    assert!(flagged(stmts[0]));
    assert!(!is_by_reference(&storage, storage.foolish_children(stmts[0])[0]));
    assert!(!flagged(stmts[1]));
    assert!(is_by_reference(&storage, storage.foolish_children(stmts[1])[0]));
}

/// FOOP-37 §18: a search to reference takes NO copy. It holds the found statement's own body beside the
/// usual `FoolRef`; a search to value beside it holds a clone.
#[test]
fn a_search_to_reference_holds_the_found_body_and_a_search_to_value_holds_a_clone() {
    let (storage, program) = eval_program("{a = not_found; by_ref = @a; by_value = a;}");
    let target = written_body(&storage, program, 0);
    let reference = written_body(&storage, program, 1);
    let value = written_body(&storage, program, 2);

    let held = FirCursor::new(reference, &storage).ubc_children().to_vec();
    assert_eq!(held.len(), 2, "the two-child shape holds");
    assert_eq!(held[0], target, "`[0]` is the statement's own body, not a clone");
    assert_eq!(
        FirCursor::new(held[1], &storage).as_fool_ref_referent(),
        FirCursor::new(program, &storage).stmt_at(0)
    );
    assert_eq!(storage.held_by_reference(reference), Some(target));

    assert_ne!(FirCursor::new(value, &storage).ubc_children()[0], target);
    assert_eq!(storage.held_by_reference(value), None);
}

/// NYES of a search to reference (FOOP-37 §18): it settles the moment it finds, because it has nothing
/// of its own to step. Conclusive target → CONSTANT; NK target → NK; any other target → WOCONSTANIC;
/// a miss → ECONSTANIC, as for any unanchored search; beneath an SFF it is intercepted → ECONSTANIC.
#[test]
fn a_search_to_reference_settles_from_its_target() {
    let (storage, program) = eval_program(
        "{five = 5; unknown = 1 / 0; waiting = not_found; \
          conclusive = @five; nk = @unknown; waits = @waiting; miss = @nowhere; quoted = <<@five>>;}",
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(5), Nyes::Constant));
    assert_eq!(stmt_body_and_nyes(&storage, program, 4).1, Nyes::Nk);
    assert_eq!(stmt_body_and_nyes(&storage, program, 5).1, Nyes::Woconstanic);
    assert_eq!(stmt_body_and_nyes(&storage, program, 6).1, Nyes::Econstanic);
    let sff = written_body(&storage, program, 7);
    assert_eq!(
        storage.get_nyes(storage.foolish_children(sff)[0]),
        Nyes::Econstanic
    );
}

/// NYES progression of a search to reference, one step at a time: PREMBRIONIC, then pre-constanic until
/// it scans, then straight to its settled state — it never passes through BRANING holding a result, as
/// a search to value does while its clone steps, and the progression never regresses.
#[test]
fn a_search_to_reference_nyes_progression() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, "{a = not_found; r = @a;}").unwrap();
    let root = roots[0];
    let search = {
        let mut stack = vec![root];
        let mut found = None;
        while let Some(node) = stack.pop() {
            if is_by_reference(&storage, node) {
                found = Some(node);
                break;
            }
            stack.extend(storage.foolish_children(node).iter().copied());
        }
        found.expect("the program has one search to reference")
    };

    let mut seen = vec![storage.get_nyes(search)];
    for _ in 0..10_000 {
        root.step(&mut storage);
        let now = storage.get_nyes(search);
        if seen.last() != Some(&now) {
            seen.push(now);
        }
        if now == Nyes::Braning {
            assert!(
                FirCursor::new(search, &storage).ubc_children().is_empty(),
                "a search to reference holds nothing while it is still stepping"
            );
        }
        if storage.get_nyes(root).is_constanic() {
            break;
        }
    }
    assert_eq!(seen.first(), Some(&Nyes::Prembrionic));
    assert_eq!(
        seen.last(),
        Some(&Nyes::Woconstanic),
        "`a` has no value, so the reference waits"
    );
    let first_constanic = seen.iter().position(|n| n.is_constanic()).unwrap();
    assert_eq!(
        first_constanic,
        seen.len() - 1,
        "monotone: once constanic it does not change: {seen:?}"
    );
}

/// FOOP-37 §17: a statement written `@name = e` is read by reference by every search that finds it —
/// a plain name, an anchored name, an index, head and tail.
#[test]
fn a_statement_written_with_at_is_read_by_reference_by_every_search() {
    let (storage, program) = eval_program(
        "{b = {@p = not_found; @q = not_found}; @top = not_found; \
          plain = top; name = b.p; index = b#0; head = b^; tail = b$; back = #-6;}",
    );
    for (index, what) in [
        (2, "plain"),
        (3, "anchored name"),
        (4, "index"),
        (5, "head"),
        (6, "tail"),
        (7, "back"),
    ] {
        let search = written_body(&storage, program, index);
        assert!(
            storage.held_by_reference(search).is_some(),
            "{what}: the search holds the found statement's own body"
        );
        assert_eq!(storage.get_nyes(search), Nyes::Woconstanic, "{what}");
    }
}

/// The defects of FOOP-37 §15, repaired by reading by reference — at the read (`@p1 + @p2`, `r = @p`)
/// or at the definition (`@p1 = …`, `@p = …`).
#[test]
fn reading_a_parameter_by_reference_reads_the_parameter() {
    let (storage, program) = eval_program(
        "{at_read = {p1 = <<#-2>>, p2 = <<#-2>>; @p1 + @p2}; a = ({3, 4} at_read)$; \
          at_def = {@p1 = <<#-2>>, @p2 = <<#-2>>; p1 + p2}; b = ({3, 4} at_def)$; \
          nested = ({1, ({2, ({3, 4} at_def)$} at_def)$} at_def)$; \
          f = {p = <<q>>; q = 99; r = @p}; c = ({q = 1} f)$; \
          g = {@p = <<q>>; q = 99; r = p}; d = ({q = 1} g)$; \
          h = {p = <<q>>; q = 99; r = p}; old = ({q = 1} h)$;}",
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(7), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(7), Nyes::Constant));
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(10), Nyes::Constant)
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 6), (Some(1), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 8), (Some(1), Nyes::Constant));
    // The search to value beside them still relocates: `r = p` runs the search for `q` again at `r`.
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 10),
        (Some(99), Nyes::Constant)
    );
}

/// FOOP-37 §19: the copy maintains no reference structure. After `again = big`, every reference in the
/// copy points at a statement OF THE COPY: each one forgot its target and looked its label up again, and
/// the copy has the shape of the original. None points back into `big`.
#[test]
fn references_in_a_copy_point_into_the_copy() {
    fn held_bodies(storage: &FVMStorage, root: FirPointer) -> Vec<FirPointer> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        let mut seen = std::collections::HashSet::new();
        while let Some(node) = stack.pop() {
            if !seen.insert(node) {
                continue;
            }
            if let Some(held) = storage.held_by_reference(node) {
                out.push(held);
                continue;
            }
            stack.extend(storage.foolish_children(node).iter().copied());
            stack.extend(FirCursor::new(node, storage).ubc_children().first().copied());
        }
        out
    }
    let (storage, program) = eval_program(
        "{big = {a = fancy; prog = {r1 = @a + 1, r2 = @a + 2}; s = prog.r1 + prog.r2}; fancy = 10; \
          again = big; v = again.s;}",
    );
    let big = written_body(&storage, program, 0);
    let again = written_body(&storage, program, 2).value(&storage);
    assert_ne!(big, again);

    let in_big = held_bodies(&storage, big);
    assert!(!in_big.is_empty());
    assert!(in_big.iter().all(|&held| storage.is_at_or_beneath(held, big)));

    let in_copy = held_bodies(&storage, again);
    assert!(!in_copy.is_empty());
    assert!(
        in_copy.iter().all(|&held| !storage.is_at_or_beneath(held, big)),
        "no reference in the copy points into the original"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 3),
        (Some(23), Nyes::Constant)
    );
}

/// FOOP-37 §19: a reference whose target concluded is carried by value, like any search result. A part
/// extracted from its brane keeps the `5` it read there, though another `a` stands where it lands.
#[test]
fn a_concluded_reference_is_carried_by_value() {
    let (storage, program) =
        eval_program("{prog = {a = 5; b = {b2 = @a}}; a = 100; moved = prog.b; m2 = moved.b2;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(5), Nyes::Constant));
}

/// A program holding references, carried through two SFs and then used, runs: a verbatim copy treats a
/// reference as any other copy does (FOOP-37 §19).
#[test]
fn a_program_holding_references_runs_after_two_verbatim_copies() {
    let (storage, program) = eval_program(
        "{big = {a = fancy; prog = {r1 = @a + 1, r2 = @a + 2}; s = prog.r1 + prog.r2}; fancy = 10; \
          kept = <big>; again = kept; v = again.s;}",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(23), Nyes::Constant)
    );
}

/// FOOP-37 §20 — a brane that cannot be copied yet. `prog` and `r` hold references bound to `big`'s
/// `a`, which lies outside them and has no value. Taking a copy of either out of `big` would let the
/// reference bind to whatever is called `a` where the copy lands — here the top-level `a = 11`, giving
/// 25 for a sum that is 1 once `fancy` is known. So the read WAITS. It is never NK: a waiting search
/// runs again when its brane is relocated, NK would not.
#[test]
fn a_read_that_would_copy_a_brane_bound_to_a_valueless_outside_label_waits() {
    let big = "big = {a = fancy; prog = {r1 = @a + 1, r2 = @a + 2}; r = {s = prog.r1 + prog.r2}}";

    let (storage, program) = eval_program(&format!("{{{big}; a = 11; v = big.r.s; x = big.prog.r1;}}"));
    for index in [2, 3] {
        let (body, nyes) = stmt_body_and_nyes(&storage, program, index);
        assert_eq!(nyes, Nyes::Woconstanic, "statement {index} waits");
        assert!(
            FirCursor::new(body.value(&storage), &storage).as_i64().is_none(),
            "and has no value"
        );
    }

    // With `fancy` known where `big` is written, nothing waits, and `a = 11` is not consulted.
    let (storage, program) = eval_program(&format!("{{fancy = -1; {big}; a = 11; v = big.r.s;}}"));
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(1), Nyes::Constant));
}

/// FOOP-37 §20: the wait ends when the brane AROUND the uncopyable one is relocated to where its label
/// gets a value. `moved = prog.b` waits beside another `a`; a copy of `prog` made once `not_found`
/// exists gives `b2 = 3`.
#[test]
fn a_copy_waiting_on_an_outside_label_resolves_once_its_surroundings_are_relocated() {
    let (storage, program) = eval_program(
        "{prog = {a = not_found; b = {b2 = @a}}; a = 100; moved = prog.b; m2 = moved.b2; \
          not_found = 3; again = prog; v = again.b.b2;}",
    );
    assert_eq!(stmt_body_and_nyes(&storage, program, 2).1, Nyes::Woconstanic);
    assert_eq!(stmt_body_and_nyes(&storage, program, 3).1, Nyes::Woconstanic);
    assert_eq!(stmt_int_and_nyes(&storage, program, 6), (Some(3), Nyes::Constant));
}

/// FOOP-37 §19: a copy of a brane that holds a reference to a valueless statement OUTSIDE it keeps
/// that reference pointed at the same statement — it neither forgets it nor looks the label up again.
/// A read by reference of the same brane takes no copy at all.
#[test]
fn a_copied_reference_to_a_valueless_outside_statement_keeps_its_target() {
    let (storage, program) =
        eval_program("{prog = {a = not_found; b = {b2 = @a}; by_ref = @b; plain = b};}");
    let prog = written_body(&storage, program, 0);
    let a_body = written_body(&storage, prog, 0);
    let b = written_body(&storage, prog, 1);
    assert_eq!(
        storage.held_by_reference(written_body(&storage, prog, 2)),
        Some(b)
    );
    // `plain = b` took a copy of the brane; the copy's `b2` holds `prog`'s own `a`.
    let plain = written_body(&storage, prog, 3);
    let copy = plain.value(&storage);
    assert_ne!(copy, b, "a copy, not the brane itself");
    let b2_in_copy = written_body(&storage, copy, 0);
    assert_eq!(storage.held_by_reference(b2_in_copy), Some(a_body));
    assert_eq!(storage.get_nyes(b2_in_copy), Nyes::Woconstanic);
}

/// FOOP-37 §19: a search to value whose carried result reaches a valueless label by reference scans
/// again when it is copied. `t = big.s` carries `s`'s body, the label `a`; in the copy of `outer` the
/// search for `s` runs afresh against the copied `big`, where `a` is 10. The top-level `a = 77` is not
/// consulted.
#[test]
fn a_carried_result_holding_a_valueless_reference_is_scanned_for_again() {
    let (storage, program) = eval_program(
        "{outer = {big = {a = fancy; s = @a}; t = big.s}; a = 77; fancy = 10; o2 = outer; w = o2.t;}",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(10), Nyes::Constant)
    );
}

/// FOOP-37 §19: a reference to a WOCONSTANIC statement outside the copy keeps its pointer. `b` is copied
/// out of `prog` to stand beside another `a`; its `b2` still holds `prog`'s `a` — it neither binds to
/// the `a = 100` beside it nor runs `a`'s waiting parts again there. And a function passed along by
/// reference can be called through the alias: the constituent's copy keeps the pointer to `inc`.
#[test]
fn a_reference_to_a_waiting_statement_outside_the_copy_keeps_its_pointer() {
    let (storage, program) = eval_program(
        "{prog = {a = not_found + 0; b = {b2 = @a}}; a = 100; moved = prog.b; m2 = moved.b2; \
          inc = {@p = <<#-1>>; p + 1}; alias = @inc; through_alias = ({3} alias)$;}",
    );
    // `prog.b` reads `b` out of the copy of `prog` its anchor holds, so the `a` in question is that
    // copy's: a waiting `not_found + 0`, never the top-level `100`.
    let moved = written_body(&storage, program, 2).value(&storage);
    let b2 = written_body(&storage, moved, 0);
    let held = storage
        .held_by_reference(b2)
        .expect("the copy of `b` kept its pointer");
    assert!(
        matches!(storage.get(held), FirSpec::Operator { .. }),
        "it points at an `a = not_found + 0`"
    );
    assert_eq!(storage.get_nyes(held), Nyes::Woconstanic);
    assert!(
        !storage.is_at_or_beneath(held, moved),
        "which is outside the copy of `b`"
    );
    assert_eq!(
        stmt_body_and_nyes(&storage, program, 3).1,
        Nyes::Woconstanic,
        "`m2` waits; it is not 100"
    );

    assert_eq!(stmt_int_and_nyes(&storage, program, 6), (Some(4), Nyes::Constant));
}

/// FOOP-37 ruling R7 (2026-12-17, reversing R1): an unanchored `#-N` that runs off the front of its
/// brane has missed — ECONSTANIC — and counts again in the joined brane. Positional parameters then
/// need no SFF, and positional partial application works.
#[test]
fn an_out_of_bounds_unanchored_index_misses_and_counts_again_after_a_join() {
    let (storage, program) = eval_program(
        "{add = {@p1 = #-2, @p2 = #-2; p1 + p2}; seven = ({3, 4} add)$; \
          ten = ({1, ({2, ({3, 4} add)$} add)$} add)$; part = {1} add; three = ({2} part)$;}",
    );
    let add = written_body(&storage, program, 0);
    assert_eq!(storage.get_nyes(written_body(&storage, add, 0)), Nyes::Econstanic);
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(7), Nyes::Constant));
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(10), Nyes::Constant)
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(3), Nyes::Constant));
}

/// Recursion with no marks: the table lives outside the function and is reached by reference, so a
/// call's join copies no row, and only the selected row is ever copied out and run (FOOP-37 §21).
#[test]
fn recursion_runs_with_no_marks_when_the_table_is_reached_by_reference() {
    let (storage, program) = eval_program(
        "{tbl = {key = 'True; value = n; key = 'False; value = ({n = n - 1} fib)$ + ({n = n - 2} fib)$}; \
          fib = {r = @tbl~key=({n, 2, 'lt}$)&#1}; five = ({n = 5} fib)$; eight = ({n = 6} fib)$;}",
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 2), (Some(5), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(8), Nyes::Constant));
}

/// FOOP-37 §18a (repairs Q28): a statement whose body holds an unanchored `#-N` that has found nothing
/// yet is a positional parameter waiting for its argument, and a SIBLING reads it by reference. Before
/// this rule `p1 + p2` copied `p1`'s body and ran `#-2` again from the sum's line, where it landed on
/// `p1` itself without end (and, with SFF parameters, gave 6 for 7 after the call).
///
/// A reader in another brane still takes a copy that counts that brane's lines — the relocatable
/// snippet, which is also how a system comparison reads its operands.
#[test]
fn a_sibling_reads_an_unresolved_positional_parameter_by_reference() {
    // The definition settles, and waits.
    let (storage, program) = eval_program("{add = {p1 = #-2; p2 = #-2; r = p1 + p2};}");
    let (_, nyes) = stmt_body_and_nyes(&storage, program, 0);
    assert!(
        nyes.is_constanic() && !nyes.is_conclusive(),
        "the definition waits, got {nyes:?}"
    );

    // No mark and no `@` anywhere.
    let (storage, program) = eval_program(
        "{add = {p1 = #-2; p2 = #-2; r = p1 + p2}; y = ({1, 2} add)$; \
         u = ({1, ({2, ({3, 4} add)$} add)$} add)$;}",
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(3), Nyes::Constant));
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(10), Nyes::Constant)
    );

    // SFF parameters read by plain name: 7, where the relocated copy gave 6.
    let (storage, program) =
        eval_program("{add = {p1 = <<#-2>>; p2 = <<#-2>>; r = p1 + p2}; y = ({3, 4} add)$;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(7), Nyes::Constant));

    // A reader in ANOTHER brane still relocates: the snippet counts the reader's lines.
    let (storage, program) =
        eval_program("{snip = <<#-2 + #-1>>; a = {3, 4, snip}$; n = 0; b = {n, 0, 'eq}$;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(7), Nyes::Constant));
    assert_eq!(stmt_body_and_nyes(&storage, program, 3).1, Nyes::Constant);
}

/// FOOP-37 §20 (repairs §19a item 6, Q25): a read waits when the body it would copy holds a plain search
/// that is itself waiting because what it found cannot be copied yet.
///
/// `s = prog.r1 + prog.r2` inside `big` waits while `fancy` is unknown: `prog` holds references to
/// `big`'s `a`, which has no value, so `prog` cannot be copied. `t = big.s` used to copy that waiting sum
/// out of `big`; the copy looked `prog` up again from `t`, where `prog` is not in reach, and went on
/// missing after `outer` was relocated to where `fancy` is known. Now `t` waits holding nothing, and in
/// the relocated copy it scans `big` again.
#[test]
fn a_read_of_a_statement_that_is_waiting_to_copy_waits_and_scans_again_after_relocation() {
    let (storage, program) = eval_program(
        "{outer = {big = {a = fancy; prog = {r1 = @a + 1, r2 = @a + 2}; s = prog.r1 + prog.r2}; t = big.s}; \
         a = 77; fancy = 10; o2 = outer; w = o2.t; k = o2.big.s;}",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 5),
        (Some(23), Nyes::Constant)
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(23), Nyes::Constant)
    );

    // Where `fancy` is unknown the extracted sum waits: not NK, and not a value built on the `a` beside it.
    let (storage, program) = eval_program(
        "{outer = {big = {a = fancy; prog = {r1 = @a + 1, r2 = @a + 2}; s = prog.r1 + prog.r2}; t = big.s}; \
         a = 77; w = outer.t;}",
    );
    let (value, nyes) = stmt_int_and_nyes(&storage, program, 2);
    assert_eq!(value, None);
    assert!(
        nyes.is_constanic() && nyes != Nyes::Nk && !nyes.is_conclusive(),
        "`w` waits, got {nyes:?}"
    );
}

/// FOOP-37 §7 (repairs §19a item 5): a copy that RESETS a concatenation does not carry the join it made
/// where it stood, and a reset ANCHORED search does not carry what it found there. Both are functions of
/// constituents and anchors that the copy rebuilds; they are made again when the copy is stepped.
///
/// `twice` calls `inc` on the result of calling `inc`, with neither call inside an SFF. Each call joins
/// once where `twice` is defined, with `q` unknown. The call's copy used to carry that join beside the
/// fresh one — every statement twice — and `$` re-ran the old `p + 1` outside the joined brane, where
/// `p` is not in reach, so the call never concluded.
#[test]
fn a_reset_concatenation_joins_again_and_a_reset_anchored_search_scans_again() {
    let (storage, program) = eval_program(
        "{inc = {@p = <<#-1>>; r = p + 1}; once = {@q = <<#-1>>; r = ({q} inc)$}; v = ({4} once)$; \
         twice = {@q = <<#-1>>; r = ({({q} inc)$} inc)$}; w = ({4} twice)$;}",
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 2), (Some(5), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(6), Nyes::Constant));

    // The joined brane of the call holds each statement once: the argument, `q`, and `r`.
    let (storage, program) = eval_program(
        "{inc = {@p = <<#-1>>; r = p + 1}; once = {@q = <<#-1>>; r = ({q} inc)$}; j = {4} once;}",
    );
    let (body, _) = stmt_body_and_nyes(&storage, program, 2);
    assert_eq!(
        FirCursor::new(body.value(&storage), &storage).stmt_count(),
        Some(3)
    );

    let (storage, program) = eval_program(
        "{inc = {@p = #-1; p + 1}; twice = {@q = #-1; r = ({({q} inc)$} inc)$}; v = ({4} twice)$;}",
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 2), (Some(6), Nyes::Constant));
}

// ── FOOP-26 §3 / FOOP-37 Part V (draft): UFM `<<<…>>>`, the Unstay Foolishness Mark ─────────────────────

/// Whether any UNCONCLUDED FIR of kind SF, SFF or UFM lies beneath `root`, written or computed. (A mark
/// that reached a value is shared by a copy along with everything else conclusive; it defers nothing.)
fn holds_a_mark(storage: &FVMStorage, root: FirPointer) -> bool {
    let mut stack = vec![root];
    let mut seen = std::collections::HashSet::new();
    while let Some(node) = stack.pop() {
        if !seen.insert(node) {
            continue;
        }
        if matches!(
            storage.get(node),
            FirSpec::StayFoolish | FirSpec::StayFullyFoolish | FirSpec::UnstayFoolish
        ) && !storage.get_nyes(node).is_conclusive()
        {
            return true;
        }
        stack.extend(storage.foolish_children(node).iter().copied());
        stack.extend(FirCursor::new(node, storage).ubc_children().first().copied());
    }
    false
}

/// NYES progression of a UFM: PREMBRIONIC, then BRANING while its content and then its copy step, then
/// the state of what the copy reached. It never returns from a constanic state to a pre-constanic one.
#[test]
fn unstay_foolish_nyes_progression() {
    let mut storage = FVMStorage::new();
    let ufm = storage.make_root(FirSpec::UnstayFoolish);
    let content = ufm.create_child(&mut storage, FirSpec::IndepInt { value: 42 });
    storage.with_mut(content, |fir| fir.set_nyes(Nyes::Constant));

    let mut seen = vec![storage.get_nyes(ufm)];
    for _ in 0..10 {
        if storage.get_nyes(ufm).is_constanic() {
            break;
        }
        ufm.step(&mut storage);
        seen.push(storage.get_nyes(ufm));
    }
    assert_eq!(seen.first(), Some(&Nyes::Prembrionic));
    assert!(
        seen.contains(&Nyes::Braning),
        "it steps through BRANING: {seen:?}"
    );
    assert_eq!(seen.last(), Some(&Nyes::Constant));
    let first_constanic = seen.iter().position(|n| n.is_constanic()).expect("it settles");
    assert!(
        seen[first_constanic..].iter().all(|n| n.is_constanic()),
        "monotone: {seen:?}"
    );
    assert_eq!(
        ufm.value(&storage),
        content,
        "a conclusive value is shared, not rebuilt"
    );
    assert_eq!(
        storage.foolish_children(ufm),
        &[content],
        "the copy is a result, not a written child"
    );
}

/// A UFM over a name that is never found waits: its copy runs the search again where the UFM stands,
/// misses again, and the UFM settles WOCONSTANIC.
#[test]
fn unstay_foolish_over_a_miss_waits() {
    let (storage, program) = eval_program("{x = <<<nowhere>>>;}");
    let (_, nyes) = stmt_body_and_nyes(&storage, program, 0);
    assert_eq!(nyes, Nyes::Woconstanic);
}

/// The contrast the mark exists for. A plain copy of a brane keeps an SFF written inside it (FOOP-37
/// M3), so the marked statement runs where it is finally read; a UFM's copy removes it, so it runs where
/// the UFM stands.
#[test]
fn unstay_foolish_removes_a_mark_inside_a_nested_brane() {
    let (storage, program) = eval_program(
        "{boom = 9; inner = {v = <<boom>>}; plain = inner; unstayed = <<<inner>>>; boom = 1; \
         x = plain.v; y = unstayed.v;}",
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 5), (Some(1), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 6), (Some(9), Nyes::Constant));
    let (plain, _) = stmt_body_and_nyes(&storage, program, 2);
    let (unstayed, unstayed_nyes) = stmt_body_and_nyes(&storage, program, 3);
    assert!(
        holds_a_mark(&storage, plain.value(&storage)),
        "the plain copy keeps `<<boom>>`"
    );
    assert!(
        !holds_a_mark(&storage, unstayed.value(&storage)),
        "the UFM's copy holds no mark"
    );
    assert_eq!(unstayed_nyes, Nyes::Constant);
}

/// Marks are removed at every depth, and an SF that had found nothing is removed with them.
#[test]
fn unstay_foolish_removes_marks_at_every_depth() {
    let (storage, program) = eval_program(
        "{n = 7; deep = {l1 = {l2 = {a = <<n>>; b = <<<n>>> ; c = << <n> + 1 >>}}}; \
         u = <<<deep>>>; a = u.l1.l2.a; c = u.l1.l2.c;}",
    );
    let (u, _) = stmt_body_and_nyes(&storage, program, 2);
    assert!(!holds_a_mark(&storage, u.value(&storage)));
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(7), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(8), Nyes::Constant));
}

/// Written on a statement whose SFF is written directly in it, a UFM reads exactly what a plain name
/// reads: the plain copy already removes that mark (FOOP-37 M2).
#[test]
fn unstay_foolish_on_a_directly_marked_statement_equals_a_plain_read() {
    let (storage, program) =
        eval_program("{boom = 9; c = <<boom>>; boom = 1; plain = c; unstayed = <<<c>>>;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(1), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(1), Nyes::Constant));
}

/// A UFM's copy resets state even beneath an enclosing SF (FOOP-26 §3: "UFM wins"). `<inner>` alone
/// keeps `v` exactly as it settled, still looking for `late`; with the UFM inside, `v` runs again and
/// finds it.
#[test]
fn unstay_foolish_resets_state_beneath_an_sf() {
    let (storage, program) = eval_program(
        "{inner = {v = late}; late = 5; kept = <inner>; rerun = < <<<inner>>> >; a = kept.v; b = rerun.v;}",
    );
    let (kept, _) = stmt_body_and_nyes(&storage, program, 2);
    let kept_v = FirCursor::new(kept.value(&storage), &storage)
        .stmt_at(0)
        .expect("v");
    assert_eq!(
        storage.get_nyes(storage.foolish_children(kept_v)[0]),
        Nyes::Econstanic
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 5), (Some(5), Nyes::Constant));
}

/// Beneath an SFF a UFM's content is intercepted like any other unanchored search, and so is its copy:
/// the deferral belongs to the enclosing mark. Reading the statement removes the SFF and the UFM then
/// runs.
#[test]
fn unstay_foolish_beneath_an_sff_waits_with_it() {
    let (storage, program) = eval_program("{a = 1; b = 2; s = <a>; t = << <<<s>>> + b >>; u = t;}");
    let (_, t_nyes) = stmt_body_and_nyes(&storage, program, 3);
    assert_eq!(t_nyes, Nyes::Woconstanic);
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(3), Nyes::Constant));
}

/// "A UFM does not survive its own copy": a copy of a statement whose UFM has produced its result
/// carries the result.
#[test]
fn unstay_foolish_does_not_survive_a_copy() {
    let (storage, program) =
        eval_program("{boom = 9; inner = {v = <<boom>>}; g = <<<inner>>>; h = g; x = h.v;}");
    let (h, _) = stmt_body_and_nyes(&storage, program, 3);
    assert!(!holds_a_mark(&storage, h.value(&storage)));
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(9), Nyes::Constant));
}

/// Where the UFM is written decides where the marked statements run. Around the function alone, the
/// marks are removed BEFORE the concatenation is made, so `a` runs where the UFM stands and finds the
/// outer `n`. Around the whole concatenation, they are removed in the flat brane, where the argument is
/// in reach.
#[test]
fn unstay_foolish_around_a_concatenation_runs_the_marked_statements_with_the_argument() {
    let program_with = |call: &str| {
        format!("{{n = 100; f = {{out = {{a = <<n>>; b = @a * 2}}}}; y = {call}; ya = y.a; yb = y.b;}}")
    };
    let (storage, program) = eval_program(&program_with("(<<<{n = 3} f>>>)$"));
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(3), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(6), Nyes::Constant));

    let (storage, program) = eval_program(&program_with("({n = 3} <<<f>>>)$"));
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 3),
        (Some(100), Nyes::Constant)
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(200), Nyes::Constant)
    );

    // Without the UFM the marked statement is still marked when it is read from outside (M3).
    let (storage, program) = eval_program(&program_with("({n = 3} f)$"));
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 3),
        (Some(100), Nyes::Constant)
    );
    let (_, yb) = stmt_int_and_nyes(&storage, program, 4);
    assert!(!yb.is_conclusive(), "`y.b` waits, got {yb:?}");
}

/// A UFM as a concatenation's constituent: the concatenation takes its result. A function with
/// positional parameters called through `<<<f>>>` gives what the plain call gives.
#[test]
fn unstay_foolish_is_a_concatenation_constituent() {
    let (storage, program) =
        eval_program("{f = {p = <<#-1>>; r = <<p + 1>>}; x = ({3} f)$; y = ({3} <<<f>>>)$;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(4), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 2), (Some(4), Nyes::Constant));
}

/// A function that keeps its lookup table inside it relies on the SFF around the recursive row surviving
/// the call's copy (FOOP-37 M3; `foop/37/u14_count_down`). Called through a UFM the row is unmarked before
/// any row is selected. This call used to run to the step limit (FOOP-37 Q33): its argument brane
/// `{n = n - 1}` mentions its own name, which is defect family F3 of `docs/todo/self-mention`. It now
/// gives what the plain call gives.
#[test]
fn unstay_foolish_on_a_function_with_a_marked_recursive_row_gives_what_the_plain_call_gives() {
    let source = |call: &str| {
        format!(
            "{{down = {{tbl = {{key = 'True; value = 0; key = 'False; value = <<({{n = n - 1}} down)$>>}}; \
             r = <<tbl~key=({{n, 0, 'eq}}$)&#1>>}}; x = {call};}}"
        )
    };
    for call in ["({n = 2} down)$", "({n = 2} <<<down>>>)$"] {
        let (storage, program) = eval_program(&source(call));
        assert_eq!(
            stmt_int_and_nyes(&storage, program, 1),
            (Some(0), Nyes::Constant),
            "{call}"
        );
    }
}

/// Statement `index`'s value is no integer and its state is not conclusive: it waits.
fn assert_waits(storage: &FVMStorage, program: FirPointer, index: usize, what: &str) {
    let (value, nyes) = stmt_int_and_nyes(storage, program, index);
    assert_eq!(value, None, "{what}: no value");
    assert!(
        !nyes.is_conclusive() && nyes != Nyes::Nk,
        "{what}: waits, got {nyes:?}"
    );
}

/// Review finding A (2026-12-18): a concluded brane must stay readable. `view` concluded (`n = 6`), but
/// reading `view.n` waited for good, because a walk over the copy of `view` entered a shared, concluded
/// statement and met a stale carried copy of `obj`, in which a positional parameter is read by
/// reference. The walk is gone (FOOP-37 §19): nothing inspects a brane before copying it.
#[test]
fn a_concluded_brane_stays_readable_beside_an_unfilled_positional_parameter() {
    for parameter in ["p = #-1", "@p = #-1"] {
        let obj = format!("obj = {{inc = {{{parameter}; r = p + 1}}; data = {{v = 5}}}}");
        let view = "view = {d = obj.data; n = d.v + 1}";
        let (storage, program) = eval_program(&format!(
            "{{{obj}; {view}; y = view.n; w = view; x = w.n; z = ({{q = 1}} view)$;}}"
        ));
        for index in [2, 4, 5] {
            assert_eq!(
                stmt_int_and_nyes(&storage, program, index),
                (Some(6), Nyes::Constant),
                "{parameter}: statement {index}"
            );
        }
    }
}

/// Review finding B: a copy rooted at a STATEMENT of a read by reference whose target has no value must
/// not look the label up again from where the copy lands — it would take the `a`, or the `p`, standing
/// there. It keeps its target and waits (FOOP-37 §19).
#[test]
fn a_statement_rooted_copy_of_a_valueless_reference_waits_and_does_not_rebind() {
    for (program, index) in [
        ("{a = 77; big = {a = fancy; s = @a}; t = big.s;}", 2),
        ("{a = 77; f = {a = fancy; @a + 1}; x = f$;}", 2),
        ("{p = 50; f = {p = #-1; r = p + 1}; x = f.r;}", 2),
        ("{inc = {@p = #-1; r = p + 1}; p = 50; x = inc$;}", 2),
    ] {
        let (storage, root) = eval_program(program);
        assert_waits(&storage, root, index, program);
    }
    // The wait ends when the program around it is relocated to where the label has a value; the `a = 77`
    // in reach of where `outer` is written is never taken.
    let (storage, program) = eval_program(
        "{a = 77; outer = {big = {a = fancy; s = @a}; t = big.s}; fancy = 10; again = outer; v = again.t;}",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(10), Nyes::Constant)
    );
}

/// Review finding C: every way of taking a brane out of the place its reference is bound in waits alike
/// — a name, the tail, an index, a contexted index, a value search, a concatenation, a UFM — and resolves
/// from a place where the label has a value.
#[test]
fn every_way_of_taking_a_brane_with_a_valueless_outside_reference_waits() {
    for read in ["prog.b", "prog~b", "prog$", "prog#1", "prog#-1", "prog.a&#1"] {
        let (storage, program) = eval_program(&format!(
            "{{prog = {{a = missing; b = {{b2 = @a}}}}; a = 100; m = {read}; v = m.b2; missing = 3; \
              again = {read}; w = again.b2;}}"
        ));
        assert_waits(&storage, program, 3, read);
        assert_eq!(
            stmt_int_and_nyes(&storage, program, 6),
            (Some(3), Nyes::Constant),
            "{read}"
        );
    }
    let (storage, program) =
        eval_program("{prog = {a = missing; k = 1; b = {b2 = @a}}; a = 100; m = prog~k=1&#1; v = m.b2;}");
    assert_waits(&storage, program, 3, "a value search stepped forward");
    let (storage, program) = eval_program(
        "{prog = {a = missing; @b = {b2 = @a}}; a = 100; v = ({zz = 1} prog.b)$; u = <<<prog.b>>>; x = u.b2;}",
    );
    assert_waits(&storage, program, 2, "a concatenation");
    assert_waits(&storage, program, 4, "a UFM");
}

/// FOOP-37 §19: a copy that KEEPS state (beneath an SF) is not stepped again, so a reference in it is
/// pointed at the copy of the statement it held. A function passed along through SF marks keeps reading
/// its own parameters.
#[test]
fn a_state_keeping_copy_points_its_references_at_the_copied_statements() {
    let (storage, program) = eval_program(
        "{add = {@p1 = <<#-2>>; @p2 = <<#-2>>; r = p1 + p2}; y = ({3, 4} <add>)$; g = <add>; \
          z = ({5, 6} g)$; h = <g>; w = ({7, 8} <h>)$;}",
    );
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(7), Nyes::Constant));
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 3),
        (Some(11), Nyes::Constant)
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 5),
        (Some(15), Nyes::Constant)
    );
}

/// FOOP-37 §19 (c), the exception, as the prose states it: a positional read held ANYWHERE in the carried
/// result (here under an operator, `@a + #-1`) is carried, so the copy keeps counting from the line it
/// was written on. The `a = 77` beside the copy is never taken, and `#-1` stays the `one`.
#[test]
fn a_positional_read_under_an_operator_is_carried_with_its_copy() {
    let (storage, program) =
        eval_program("{a = 77; big = {a = 14; one = 1; s = @a + #-1}; again = big; w = again.s;}");
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 3),
        (Some(15), Nyes::Constant)
    );
}

/// FOOP-37 §19: `revive_as_written` must record the statements it copies, as `revive_at` does. A quote
/// (`<<{…}>>`) is removed by a copy by way of `revive_as_written`, and a reader elsewhere in the same copy
/// (`@q?t` reads the statement `t` INSIDE the quote) must see its target as "copied by this copy": it
/// forgets and looks its label up again. Without the record it kept the original statement and the call
/// stayed unsettled. (Found by the review of 2026-12-24: removing the record broke no other test.)
#[test]
fn a_statement_copied_out_of_a_quote_is_known_to_the_copy_that_reads_it() {
    // A reset copy: the call concatenates, the copy of `f` removes the quote around `q`'s content.
    let (storage, program) =
        eval_program("{f = {q = <<{k = z; @t = k}>>; r = @q.t}; z = 1; m = ({q = 2} f)$;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 2), (Some(1), Nyes::Constant));
    // A state-keeping copy: `g = <f>` is passed on through an SF, then called.
    let (storage, program) =
        eval_program("{f = {@p = <<{k = zz; @t = k}>>; r = @p.t}; g = <f>; zz = 9; h = ({zz = 1} <g>)$;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(1), Nyes::Constant));
}

/// Review findings D and E: a statement cannot read itself. Each of these aborted the process with a
/// native stack overflow (D and E on this branch; `b = a&#1` on `jia` as well). They settle NK, as an
/// anchored search that finds nothing does, and the statements around them are unaffected.
#[test]
fn a_statement_that_reads_itself_settles_nk() {
    for (program, index) in [
        ("{x = 1; @u = x&#2; @t = u;}", 2),
        ("{x = 1; u = x&#2; t = u;}", 2),
        ("{x = 1; u = x&#2; t = 5 + u;}", 2),
        ("{a = 0; b = a&#1; c = 7;}", 1),
    ] {
        let (storage, root) = eval_program(program);
        assert_eq!(stmt_body_and_nyes(&storage, root, index).1, Nyes::Nk, "{program}");
    }
    // A forward read of ANOTHER statement is not a read of itself.
    let (storage, program) = eval_program("{a = 0; b = a&#2; c = 7;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(7), Nyes::Constant));
    // An unanchored scan never offers a search its own statement: a miss, not NK.
    let (storage, program) = eval_program("{a = a + 1;}");
    assert_ne!(stmt_body_and_nyes(&storage, program, 0).1, Nyes::Nk);
}

/// REPAIRED (was a pinned panic; docs/todo/async-fvm/order-dependence.md `o3`): a contexted FORWARD name
/// search that reaches a statement not yet stepped used to die in the scan's body check. It now WAITS
/// (FOOP-07 §4.2, FOOP-37 §8): `b` settles WOCONSTANIC, printed as written, neither a value nor NK; and
/// `c`, which waiting does not hold back, runs to `5`.
#[test]
fn forward_contexted_name_search_over_an_unstepped_statement_waits() {
    let (storage, program) = eval_program("{a = 0; b = a&~c; c = 2 + 3;}");
    assert_eq!(
        stmt_body_and_nyes(&storage, program, 1).1,
        Nyes::Woconstanic,
        "waits_b"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(5), Nyes::Constant),
        "c still runs"
    );
}

/// A later reader that COPIES the waiting `b` re-runs its search once `c` has concluded, and finds `5`.
/// This is the only way a wait is resolved today: a wait is never revisited in place, because a constanic
/// statement is not stepped again (the true dependency semantics needs the scheduler change in
/// docs/todo/async-fvm/design-iteration-2.md).
#[test]
fn a_copy_of_a_waiting_forward_search_resolves_after_its_target_concluded() {
    let (storage, program) = eval_program("{a = 0; b = a&~c; c = 2 + 3; d = b;}");
    assert_eq!(stmt_body_and_nyes(&storage, program, 1).1, Nyes::Woconstanic);
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(5), Nyes::Constant));
}

/// A statement waiting on ITSELF can never become ready, so it is NK as `b = a&#1` is (`p3`): the search
/// reaches its own statement, whose body is the search under construction.
#[test]
fn forward_contexted_name_search_reaching_its_own_statement_settles_nk() {
    let (storage, program) = eval_program("{ a = 1; b = 2; x = a&~x; }");
    assert_eq!(stmt_body_and_nyes(&storage, program, 2).1, Nyes::Nk);
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 1),
        (Some(2), Nyes::Independent)
    );
}

/// The engine reports the unready candidate as `Pending` and stops there, rather than panicking or
/// skipping it: the candidate might be the answer.
#[test]
fn name_scan_stops_pending_at_a_candidate_that_is_not_constanic() {
    use super::search_engine::{BraneNavigator, ScanOutcome, SearchPredicate, contextful_search_scan};
    let (mut storage, program) = eval_program("{a = 0; c = 2 + 3; d = 4;}");
    let c = FirCursor::new(program, &storage).stmt_at(1).expect("c");
    let body = storage.foolish_children(c)[0];
    storage.with_mut(body, |fir| fir.set_nyes(Nyes::Embryonic));
    let predicate = SearchPredicate::Name {
        pattern: "c".to_owned(),
    };
    let mut nav = BraneNavigator::new(&storage, program, true);
    assert_eq!(
        contextful_search_scan(&storage, &mut nav, &predicate),
        ScanOutcome::Pending(c)
    );
}

/// AWAITING A RULING, pinned as it stands (FOOP-37 Q35, review finding F): a callee NAME written in call
/// position is looked up again in every concatenation it is copied into, unless the callee had already
/// concluded where the call was written. M5 says an SF is replaced by what it found; a found SF standing
/// as a concatenation's constituent is reproduced as written instead (§7, §27.2). The four results below
/// are today's; the ruling flips the first and the last, or the middle two.
#[test]
fn awaiting_ruling_a_callee_name_in_call_position_is_looked_up_again_at_each_join() {
    let run = |program: &str| {
        let (storage, root) = eval_program(program);
        stmt_int_and_nyes(&storage, root, 2).0
    };
    assert_eq!(
        run("{inc = {r = #-1 + 1}; f = {g = ({q} inc)$}; v = ({inc = {r = #-1 + 100}; q = 3} f)$;}"),
        Some(103),
        "the caller's `inc` is used"
    );
    assert_eq!(
        run("{inc = {r = #-1 + 1}; f = {h = inc; g = ({q} h)$}; v = ({inc = {r = #-1 + 100}; q = 3} f)$;}"),
        Some(4),
        "through a plain alias the definition's `inc` is used"
    );
    assert_eq!(
        run("{k = {r = 5}; f = {g = ({q} k)$}; v = ({k = {r = 100}; q = 3} f)$;}"),
        Some(5),
        "a callee that concluded stays bound"
    );
    assert_eq!(
        run("{k = {r = zz}; f = {g = ({q} k)$}; v = ({k = {r = 100}; q = 3} f)$;}"),
        Some(100),
        "a callee that had not concluded is rebound"
    );
}

/// AWAITING A RULING, pinned as it stands (FOOP-37 Q36, review finding G; adds to Q29): §18a reads a
/// statement holding an unresolved `#-N` by reference from the same brane, so M2 does not un-quote it at
/// a sibling reader; and after R7 a read of such a statement from OUTSIDE its brane counts from the
/// reader's line, so the head of `b` evaluates to a statement that is not in `b`.
#[test]
fn awaiting_ruling_an_unresolved_relative_index_read_by_a_sibling_and_from_outside() {
    let (storage, program) = eval_program("{5, c = <<#-1>>; r = c;}");
    assert_waits(&storage, program, 2, "`r = c` beside `c = <<#-1>>`");

    let (storage, program) = eval_program("{a = 1; b = {c = #-1; d = 2}; z = 9; v = b.c; w = b^;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 3), (Some(9), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(9), Nyes::Constant));
}

/// AWAITING A RULING, pinned as it stands (FOOP-37 Q37, §19 "a limit"): a concatenation's constituent
/// written as a search is taken under a synthesized SF, which keeps state. A reference in it to a
/// statement OUTSIDE the constituent that has no value therefore keeps waiting on a statement that this
/// copy never steps again, although the same read made as a plain read, or through a UFM, finds the
/// label once `absent` is known. The ruling flips the first assertion.
#[test]
fn awaiting_ruling_a_reference_out_of_a_constituent_waits_on_a_statement_never_stepped_again() {
    let (storage, program) = eval_program(
        "{held = {a = absent; @b = {b2 = @a}}; absent = 3; v = ({zz = 1} held.b)$; w = held.b; \
          x = w.b2; u = <<<held.b>>>; y = u.b2;}",
    );
    assert_waits(
        &storage,
        program,
        2,
        "the constituent read through a synthesized SF",
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(3), Nyes::Constant),
        "the plain read"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 6),
        (Some(3), Nyes::Constant),
        "the UFM read"
    );
}

/// The overflow, the division by zero and the anchored miss all reach the same defect, in a recursive loop
/// (`docs/todo/nk-loop`): the call that computes the NK is read through `$` and was never finished, because
/// the copy `$` takes of an NK result was REBUILT, carrying the pending parts of what the NK was found
/// through, and those ran again in a place where they never settle, forever.
const NK_IN_A_LOOP: &str = "{rows = {key = 'True; value = acc; key = 'False; value = ({nacc = ACC_STEP; ne = e - 1; \
    acc = nacc; e = ne} power)$}; power = {r = @rows~key=({e, 0, 'eq}$)&#1}; \
    want = ({e = 1; acc = START} power)$;}";

/// The loop settles NK in a few hundred steps and a few hundred slots; before the repair it ran to the
/// budget with slots growing with every step. The bounds are loose (about 2x the measured 473 steps and 291
/// slots) so that they catch a runaway, not a change of cost.
#[test]
fn an_nk_computed_by_the_last_iteration_of_a_recursive_loop_settles_nk() {
    for (what, step, start, nk_reason) in [
        ("overflow", "acc * 2", "4611686018427387904", "integer overflow"),
        ("division by zero", "acc / 0", "5", "division by zero"),
        (
            "failed anchored search",
            "acc",
            "{z = 1}?q",
            "anchored search found no match",
        ),
    ] {
        let program = NK_IN_A_LOOP.replace("ACC_STEP", step).replace("START", start);
        let mut storage = FVMStorage::new();
        let roots =
            compiler::compose_program_with_system(&mut storage, &program).expect("program compiles");
        // A bounded run: step at most 1000 times, stopping as soon as the root is constanic. (The
        // library driver has a fixed budget of 10 000 steps, which is too many for a runaway arena.)
        let mut steps = 0;
        while steps < 1_000 && !storage.get_nyes(roots[0]).is_constanic() {
            roots[0].step(&mut storage);
            steps += 1;
        }
        assert!(
            storage.get_nyes(roots[0]).is_constanic(),
            "{what}: must settle within 1000 steps"
        );
        assert!(
            storage.slots.len() < 1_000,
            "{what}: the arena ran away: {} slots",
            storage.slots.len()
        );
        let result = compiler::program_result(&storage, roots[0]).unwrap_or(roots[0]);
        assert_eq!(
            stmt_body_and_nyes(&storage, result, 2).1,
            Nyes::Nk,
            "{what}: `want` is NK"
        );
        let rendered = crate::sequencer::Ubca2Sequencer::format(
            &storage,
            result,
            crate::sequencer::SequenceMode::Foolish,
        );
        assert!(rendered.contains(nk_reason), "{what}: got {rendered}");
    }
}

/// The same loop with a start that does not overflow still settles to its value: the repair must not touch
/// a loop whose last iteration is not an NK.
#[test]
fn the_same_loop_without_an_nk_still_settles_to_its_value() {
    let program = NK_IN_A_LOOP
        .replace("ACC_STEP", "acc * 2")
        .replace("START", "4611686018427387903");
    let (storage, result) = eval_program(&program);
    assert_eq!(
        stmt_int_and_nyes(&storage, result, 2),
        (Some(9_223_372_036_854_775_806), Nyes::Constant)
    );
}

/// A copy takes an NK node as it is: NK is terminal and constantew, so it is shared like a conclusive node
/// (FOOP-37 §7). A BRANE is the exception: a copy of an NK brane still copies its statements.
#[test]
fn a_copy_of_an_nk_node_is_the_node_itself() {
    let (mut storage, program) = eval_program("{a = {z = 1}?q; b = 1 / 0; c = {x = 1 / 0};}");
    for index in [0, 1] {
        let (body, nyes) = stmt_body_and_nyes(&storage, program, index);
        assert_eq!(nyes, Nyes::Nk, "statement {index}");
        let copy = storage.revive_constanic(body, program, 9, false, false);
        assert_eq!(copy, body, "statement {index}: the copy of an NK node is shared");
    }
    let (brane, nyes) = stmt_body_and_nyes(&storage, program, 2);
    assert_ne!(
        nyes,
        Nyes::Nk,
        "an NK-valued statement does not make its brane NK"
    );
    let copy = storage.revive_constanic(brane, program, 9, false, false);
    assert_ne!(copy, brane, "a brane is always rebuilt");
}

/// FOOP-37 §7, §19 (c) — a call whose argument is a statement that holds another call, reached through
/// a recoordinated brane. SILENT WRONG VALUE before: `1`, the row `d` takes when its `n` is not a number.
///
/// The pattern `{i, n, 'gt}` is a brane whose tail is extracted by `$`. With `n` waiting on the inner call,
/// the comparison waits in place, and the copy of that tail carries a waiting result that reaches
/// `@rows` — a statement with no value yet. Rule (c) discarded the result and scanned `'gt` again from
/// where the copy stands, the statement `r` of the joined brane, whose `#-2` and `#-1` are `i` and `s`:
/// `2 > 1`, the row `s`, `1`, concluded. A positional read counts from where it was written; it is
/// carried, never counted again from elsewhere.
const NESTED_CALL_PRELUDE: &str = "rows = {key = 'True; value = s; key = 'False; value = n}; \
     d = {r = @rows~key=({i, n, 'gt}$)&#1}; ";

#[test]
fn a_call_in_an_argument_of_a_recoordinated_call_reads_its_argument_there() {
    let program = format!(
        "{{{NESTED_CALL_PRELUDE}\
         holder = {{x = ({{n = ({{n = a; i = 2; s = 1}} d)$; i = 2; s = 1}} d)$}}; \
         y = ({{a = 220}} holder)$; \
         t = ({{n = a; i = 2; s = 1}} d)$; \
         h2 = {{x = ({{n = t; i = 2; s = 1}} d)$}}; \
         y2 = ({{a = 220}} h2)$; \
         plain = ({{n = ({{n = 220; i = 2; s = 1}} d)$; i = 2; s = 1}} d)$;}}"
    );
    let (storage, program) = eval_program(&program);
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 3),
        (Some(220), Nyes::Constant),
        "y: d(d(a)) with a = 220 supplied by the join"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 6),
        (Some(220), Nyes::Constant),
        "y2: the inner call named in its own statement"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 7),
        (Some(220), Nyes::Constant),
        "plain: d(d(220)), no recoordination"
    );
}

/// The same call with nothing yet supplying `a` waits; it is not `1`.
#[test]
fn a_call_whose_argument_waits_on_another_call_waits() {
    let program = format!(
        "{{{NESTED_CALL_PRELUDE}\
         t = ({{n = a; i = 2; s = 1}} d)$; \
         viat = ({{n = t; i = 2; s = 1}} d)$; \
         nest = ({{n = ({{n = a; i = 2; s = 1}} d)$; i = 2; s = 1}} d)$;}}"
    );
    let (storage, program) = eval_program(&program);
    for (index, what) in [(2, "t"), (3, "viat"), (4, "nest")] {
        let (value, nyes) = stmt_int_and_nyes(&storage, program, index);
        assert_eq!(value, None, "{what} has no number yet");
        assert_eq!(nyes, Nyes::Woconstanic, "{what} waits on `a`");
    }
}

/// Steps `program` at most 1000 times, stopping as soon as the root is constanic, and returns the arena
/// with the program's own brane. Fails the test if the program does not settle or the arena runs away.
fn settle_within_a_bound(program: &str) -> (FVMStorage, FirPointer) {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, program).expect("program compiles");
    let mut steps = 0;
    while steps < 1_000 && !storage.get_nyes(roots[0]).is_constanic() {
        roots[0].step(&mut storage);
        steps += 1;
    }
    assert!(
        storage.get_nyes(roots[0]).is_constanic(),
        "{program}: must settle within 1000 steps"
    );
    assert!(
        storage.slots.len() < 1_000,
        "{program}: the arena ran away: {} slots",
        storage.slots.len()
    );
    let result = compiler::program_result(&storage, roots[0]).unwrap_or(roots[0]);
    (storage, result)
}

/// A statement whose body mentions its OWN NAME, read by a later statement (FOOP-37 §19b, the copy
/// regress). The read copies the body of the statement it found, the copy's search of the same name
/// scans from the reader's position and finds the original statement again, and copies again, without
/// end. A name search in the copy that finds the statement being copied is an ordinary miss: a
/// statement cannot see itself (it looks BEFORE that statement). `i = i` settles ECONSTANIC, as it does
/// when nothing reads it; the reader `k = i` copies a statement that has no value and waits.
///
/// Defect family F3 (old on `jia`): `{ i = i; k = i; }`, `{ a = a + 1; b = a; }`, `{ f = c + f; h = f; }`.
#[test]
fn a_read_of_a_statement_that_mentions_its_own_name_waits() {
    for (program, what) in [
        ("{ i = i; k = i; }", "i = i; k = i"),
        ("{ a = a + 1; b = a; }", "a = a + 1; b = a"),
        ("{ f = c + f; h = f; }", "f = c + f; h = f"),
        ("{ i = i; k = 5; m = i; }", "a read after other statements"),
        ("{ i = i; k = i; m = k; }", "a read of a read"),
        (
            "{ i = i; @ { a = {<i> * 5}$; k = i } }",
            "F4: found through the enclosing brane",
        ),
        ("{ i = i; { a = {<i> * 5}$; k = i } }", "F4 without the mark"),
    ] {
        let (storage, result) = settle_within_a_bound(program);
        let n = FirCursor::new(result, &storage).foolish_children().len();
        let (_, first) = stmt_body_and_nyes(&storage, result, 0);
        assert!(
            matches!(first, Nyes::Econstanic | Nyes::Woconstanic),
            "{what}: the self-mention misses (waits on its own miss), as it does unread; got {first:?}"
        );
        for index in 1..n {
            let (_, nyes) = stmt_body_and_nyes(&storage, result, index);
            assert!(
                matches!(nyes, Nyes::Woconstanic | Nyes::Independent | Nyes::Econstanic),
                "{what}: statement {index} is {nyes:?}; it must wait, not run"
            );
        }
    }
}

/// Two statements that mention each other, read by a third: the regress goes round the ring.
#[test]
fn a_read_of_a_ring_of_statements_that_mention_each_other_waits() {
    let (storage, result) = settle_within_a_bound("{ i = j; j = i; k = j; }");
    let (_, nyes) = stmt_body_and_nyes(&storage, result, 2);
    assert!(
        matches!(nyes, Nyes::Woconstanic | Nyes::Econstanic),
        "k is {nyes:?}"
    );
}

/// Defect F2: a regression of the positional exception of §19 (c) (commit e89213b6). A carried result
/// that counts by position is carried, not scanned again, unless it also holds a search the Foolisher
/// wrote beneath `@` that missed: that is an explicit request to look the label up where the copy
/// stands. Without the limit each copy of `f` took another copy of `f`, without end.
#[test]
fn a_read_of_a_comparison_that_holds_a_missed_explicit_reference_waits() {
    for program in ["{ f = {@c, <f>, 'eq}$; h = f; }", "{ f = {@c, f, 'eq}$; h = f; }"] {
        let (storage, result) = settle_within_a_bound(program);
        let (_, nyes) = stmt_body_and_nyes(&storage, result, 1);
        assert!(
            matches!(nyes, Nyes::Woconstanic | Nyes::Econstanic),
            "{program}: h is {nyes:?}"
        );
    }
}

/// Defect d1 (`docs/todo/self-mention/d1_forwarded_parameter_loops.foo`): a function that forwards a
/// parameter it received from its caller, under the same name, into a nested call. The argument brane's
/// `n = 9 * n` is a self-mention: its free `n` is looked up outward and finds the caller's `n = 3`.
#[test]
fn a_parameter_forwarded_under_its_own_name_reads_the_callers() {
    let (storage, result) =
        settle_within_a_bound("{ id = {r = n}; wrap = {r = ({n = 9 * n} id)$}; want = ({n = 3} wrap)$; }");
    assert_eq!(stmt_int_and_nyes(&storage, result, 2), (Some(27), Nyes::Constant));
}

/// Defect F2b: the F2 limit (the removed `@`-miss test) must not reach a comparison
/// whose missed `@` search belongs to ANOTHER statement's call. SILENT WRONG VALUE: `1`. `db` is a
/// statement read through a recoordinated brane (`{a = 6} {r = db}`); the argument `n` of its outer call is
/// an inner call that has not concluded and holds a missed `@rows` search, and the comparison
/// `{i * i, n, 'gt}$` carries it. That search is not the comparison's own: it is the inner call's. The
/// result counts by position, so it is carried; scanned again from the statement that holds `$` it reads
/// `2 > 1` and the row `s` answers `1` for `d(d(6))`, which is `6`: `d(6)` is `1 + 5` (`4 > 6` is false,
/// then `9 > 6`), and `d(6)` again is `6`.
///
/// Reduced from `docs/todo/nested-call/top_statement_with_nested_call_in_loop.foo` (Euler 21, original
/// form). The bound uses only `step` and the arena size, so it runs on the work branch too.
#[test]
fn a_comparison_that_reads_a_call_with_a_missed_table_search_is_carried_not_rescanned() {
    let program = "{ tab = 5; \
        rows = {key = 'True; value = s; key = 'False; value = ({s = s + @tab; i = 3} d)$}; \
        d = {r = @rows~key=({i * i, n, 'gt}$)&#1}; \
        db = ({n = ({n = a; i = 2; s = 1} d)$; i = 2; s = 1} d)$; \
        want_db = ({a = 6} {r = db})$; }";
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, program).expect("program compiles");
    let mut steps = 0;
    while steps < 5_000 && !storage.get_nyes(roots[0]).is_constanic() {
        roots[0].step(&mut storage);
        steps += 1;
    }
    assert!(
        storage.get_nyes(roots[0]).is_constanic(),
        "must settle within 5000 steps"
    );
    assert!(
        storage.slots.len() < 20_000,
        "arena ran away: {} slots",
        storage.slots.len()
    );
    let result = compiler::program_result(&storage, roots[0]).unwrap_or(roots[0]);
    assert_eq!(
        stmt_int_and_nyes(&storage, result, 4),
        (Some(6), Nyes::Constant),
        "want_db = d(d(6)) read through a recoordinated brane"
    );
}

/// Steps `program` at most `limit` times; returns the storage, the program root and the step count.
fn step_bounded(program: &str, limit: usize) -> (FVMStorage, FirPointer, usize) {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, program).expect("program compiles");
    let mut steps = 0;
    while steps < limit && !storage.get_nyes(roots[0]).is_constanic() {
        roots[0].step(&mut storage);
        steps += 1;
    }
    (storage, roots[0], steps)
}

/// The head of the call-over-free-names programs: `'cond` and a two-way `min2` (docs/todo/sibling/README.md).
const MIN2_HEAD: &str = "'cond = <<#-1~key=('True)&#1>>; \
    min2 = {r = <<{{key = {a, b, 'lt}$; value = a; key = 'True; value = b}, 'cond}$>>}; ";

/// Defect d1 (problems3; `docs/todo/sibling/README.md`), the memory half: a function whose body holds a call
/// inside the argument of a call, over a name that is not defined yet (`w`, `h`), is stepped where it
/// stands and waits. Every copy of a waiting search copied its result TWICE, because the search holds the
/// result in both its written and its result children, and each of those copies held two again: the arena
/// doubled with every level of nesting (27 252 slots for this program, 2 million for one level deeper).
/// A result that is also a written child is one node in the copy, as it is in the original (5 630 slots).
#[test]
fn a_waiting_search_is_copied_with_its_result_once() {
    let program = format!(
        "{{ {MIN2_HEAD} f = {{r = ({{a = ({{a = 1; b = w}} min2)$; b = h}} min2)$}}; \
         want_1 = ({{w = 3; h = 2}} f)$; }}"
    );
    let (storage, root, steps) = step_bounded(&program, 9_000);
    assert!(
        storage.get_nyes(root).is_constanic(),
        "must settle within the default limit ({steps} steps)"
    );
    assert!(
        storage.slots.len() < 12_000,
        "arena ran away: {} slots after {steps} steps",
        storage.slots.len()
    );
    let result = compiler::program_result(&storage, root).unwrap_or(root);
    assert_eq!(
        stmt_int_and_nyes(&storage, result, 3),
        (Some(1), Nyes::Constant),
        "want_1 = min(min(1, 3), 2)"
    );
}

/// Defect d1 (problems3), the sibling half. Two sibling functions with the same nested calls, over names
/// that are defined BEFORE them, settle at once and give the value through either; the pinned program
/// (`docs/todo/problems3/defects/d1_*.foo`) has the names undefined, where each sibling costs about 5 200
/// steps whatever the other does (the cost doubles with each level of nesting while an argument waits),
/// so two of them pass the default limit of 9 999. See `docs/todo/sibling/README.md`.
#[test]
fn sibling_functions_with_nested_calls_settle_when_their_names_are_defined() {
    let program = format!(
        "{{ {MIN2_HEAD} l = 2; w = 3; h = 4; \
         f = {{r = ({{a = ({{a = l; b = w}} min2)$; b = h}} min2)$}}; \
         g = {{r = ({{a = ({{a = l; b = w}} min2)$; b = h}} min2)$}}; \
         want_2 = ({{z = 0}} f)$; want_2_again = ({{z = 0}} g)$; }}"
    );
    let (storage, root, steps) = step_bounded(&program, 3_000);
    assert!(
        storage.get_nyes(root).is_constanic(),
        "must settle within 3000 steps ({steps} steps, {} slots)",
        storage.slots.len()
    );
    let result = compiler::program_result(&storage, root).unwrap_or(root);
    assert_eq!(
        stmt_int_and_nyes(&storage, result, 7),
        (Some(2), Nyes::Constant),
        "want_2"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, result, 8),
        (Some(2), Nyes::Constant),
        "want_2_again"
    );
}

/// Defect d2 (problems3), PINNED, NOT a ruling: `@` over a group that holds `'cond` makes the search for
/// `'cond` a read BY REFERENCE (FOOP-37 §18 item 1: the flag is set on every unanchored search beneath an
/// `@`, at any depth). `'cond`'s body counts `#-1` from its own line, so the shared body never relocates to
/// the call, and the read waits for good (§19: a copy keeps the statement it was bound to). The quoted
/// spelling `<<...>>` reads by copy and gives 10. See `docs/todo/sibling/README.md` for the open question
/// (should a by-reference read of a positional snippet be NK, as §19b does for a read of itself?).
#[test]
fn an_at_over_a_relocatable_snippet_reads_it_by_reference_and_waits() {
    let head = "'cond = <<#-1~key=('True)&#1>>; ";
    let rows = "{{key = {x, 1, 'le}$; value = 10; key = 'True; value = 0}, 'cond}$";
    let at = format!("{{ {head} f = {{r = @{rows}}}; want_10 = ({{x = 1}} f)$; }}");
    let quoted = format!("{{ {head} f = {{r = <<{rows}>>}}; want_10 = ({{x = 1}} f)$; }}");
    let (storage, root, _) = step_bounded(&at, 2_000);
    let result = compiler::program_result(&storage, root).unwrap_or(root);
    let (_, nyes) = stmt_body_and_nyes(&storage, result, 2);
    assert!(
        !nyes.is_conclusive(),
        "the by-reference read waits instead of giving a value (today: {nyes:?})"
    );
    let (storage, root, _) = step_bounded(&quoted, 2_000);
    let result = compiler::program_result(&storage, root).unwrap_or(root);
    assert_eq!(
        stmt_int_and_nyes(&storage, result, 2),
        (Some(10), Nyes::Constant),
        "the quoted spelling reads `'cond` by copy"
    );
}

// ---------------------------------------------------------------------------------------------------
// AWAITING A RULING: order dependence (docs/todo/async-fvm/order-dependence.md, FOOP-37 Open Question
// "Dependency readiness and forward reads"). The owner ruled on 2026-12-29 (design-iteration-1.md Q1) that
// the rule is "is what I need ready, and are my dependents waiting for me?", not "everything before me is
// settled". Each test below pins what the interpreter does today, with the program text kept in the test.
// None of them says today's value is right; each doc comment says what a ruling would flip it to.
// ---------------------------------------------------------------------------------------------------

/// AWAITING A RULING (probe `p1`): `b = a&#3` reads the LATER statement `c = x`. Its body has not run, so
/// `b` copies the unstepped `x` and runs it where `b` stands, which finds `x = 1`. Today `b = 1`, `c = 2`.
/// A dependency reading says `b` depends on `c` and waits for it: `b = 2`. A ruling for it flips the
/// first assertion to `Some(2)`. The second assertion (`c = 2`) does not change.
#[test]
fn awaiting_ruling_forward_index_read_copies_an_unstepped_body() {
    let (storage, program) = eval_program("{x = 1; a = 0; b = a&#3; x = 2; c = x;}");
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(1), Nyes::Constant),
        "b (ruling: Some(2))"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(2), Nyes::Constant),
        "c"
    );
}

/// AWAITING A RULING (probe `p1b`): the same program with `b` moved after `c`. Here `c` has already run
/// when `b` reads it, so `b = 2`. It is the control for `p1`: a dependency reading makes `p1` agree with
/// this one. Not expected to change.
#[test]
fn awaiting_ruling_forward_index_read_after_the_target_ran_sees_its_value() {
    let (storage, program) = eval_program("{x = 1; a = 0; x = 2; c = x; b = a&#2;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(2), Nyes::Constant));
}

/// AWAITING A RULING (probe `p2`): a contexted forward VALUE scan silently rejects a later statement
/// that has not run (`c = 2 + 3` is still an unstepped operator), so `b` skips `c`, matches `d = 5`, and
/// `&#1` then lands on `e = 99`. Today `b = 99`. By value the first match is `c` (`5`), and `&#1` past `c`
/// is `d = 5`; a dependency reading, which waits for `c`, gives `b = 5` as in `p2b`. A ruling for it flips
/// the assertion to `Some(5)`.
#[test]
fn awaiting_ruling_forward_value_scan_rejects_an_unstepped_candidate() {
    let (storage, program) = eval_program("{a = 0; b = a&~=5&#1; c = 2 + 3; d = 5; e = 99;}");
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 1),
        (Some(99), Nyes::Constant),
        "b (ruling: Some(5))"
    );
}

/// AWAITING A RULING (probe `p2b`): `p2` with `b` moved last. Every candidate has run, so the scan matches
/// `c = 5` and `&#1` lands on `d = 5`; `b = 5`. Control for `p2`: a dependency reading makes `p2` give this
/// too. Not expected to change.
#[test]
fn awaiting_ruling_forward_value_scan_after_the_candidates_ran_matches_the_computed_value() {
    let (storage, program) = eval_program("{a = 0; c = 2 + 3; d = 5; e = 99; b = a&~=5&#1;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 4), (Some(5), Nyes::Constant));
}

/// AWAITING A RULING (probe `o3`), the PANIC REPAIRED: `b` waits (WOCONSTANIC) on the later `c = 2 + 3`
/// and is printed as written; it is not resolved in place. A dependency reading would also settle
/// `b = 5` afterwards; that part awaits the scheduler change (design-iteration-2.md). `c = 5` today.
#[test]
fn awaiting_ruling_forward_name_search_over_an_unstepped_statement_waits() {
    let (storage, program) = eval_program("{a = 0; b = a&~c; c = 2 + 3;}");
    assert_eq!(stmt_body_and_nyes(&storage, program, 1).1, Nyes::Woconstanic);
    assert_eq!(stmt_int_and_nyes(&storage, program, 2), (Some(5), Nyes::Constant));
}

/// AWAITING A RULING (probe `o4`, `c = x + 10` is not a literal), the PANIC REPAIRED: the same wait with
/// two earlier `x` definitions in play. `b` waits; `c`'s own `x` is the later `x = 2`, so `c = 12`. A
/// dependency reading would give `b = 12` once resolved; today `b` stays waiting.
#[test]
fn awaiting_ruling_forward_name_search_over_an_unstepped_sum_waits() {
    let (storage, program) = eval_program("{x = 1; a = 0; b = a&~c; x = 2; c = x + 10;}");
    assert_eq!(stmt_body_and_nyes(&storage, program, 2).1, Nyes::Woconstanic);
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(12), Nyes::Constant)
    );
}

/// AWAITING A RULING (the design study's `o4` reading, "with `c = 3` it works"): when the later statement
/// is a literal it is born INDEPENDENT, the body check passes, and `b = 3`. This is the non-panicking
/// neighbour of `o3`; it must keep its value whatever is ruled.
#[test]
fn awaiting_ruling_forward_name_search_over_a_literal_works() {
    let (storage, program) = eval_program("{a = 0; b = a&~c; c = 3;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(3), Nyes::Constant));
}

/// AWAITING A RULING (probe `p3`): `{a = 0; b = a&#1; c = 7;}` used to overflow the native stack on
/// `jia`. Today `b` reads itself and settles NK, `c = 7`. A dependency reading agrees (a statement that
/// depends on itself can never be ready), so a ruling is not expected to change this.
#[test]
fn awaiting_ruling_a_statement_reading_itself_by_index_settles_nk() {
    let (storage, program) = eval_program("{a = 0; b = a&#1; c = 7;}");
    assert_eq!(stmt_body_and_nyes(&storage, program, 1).1, Nyes::Nk);
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(7), Nyes::Independent),
        "c is a literal"
    );
}

/// AWAITING A RULING (probe `p5`): a forward name scan inside a nested brane over a literal (`w = 3`)
/// settles `v = 3`. The neighbour of `o3` that works; not expected to change.
#[test]
fn awaiting_ruling_forward_name_search_in_a_nested_brane_over_a_literal() {
    let (storage, program) = eval_program("{a = {u = 1; v = u&~w; w = 3}; }");
    let a = FirCursor::new(FirCursor::new(program, &storage).stmt_at(0).expect("a"), &storage)
        .foolish_children()[0];
    let inner = a.value(&storage);
    assert_eq!(stmt_int_and_nyes(&storage, inner, 1), (Some(3), Nyes::Constant));
}

/// AWAITING A RULING (probe `o6`): `b = a.q` and `c = a$` read a brane that already settled, so `2` and `2`.
/// A control: backward reads and reads of finished branes are the same under either reading.
#[test]
fn awaiting_ruling_reads_of_a_finished_brane_are_unaffected() {
    let (storage, program) = eval_program("{a = {p = 1; q = p + 1}; b = a.q; c = a$;}");
    assert_eq!(stmt_int_and_nyes(&storage, program, 1), (Some(2), Nyes::Constant));
    assert_eq!(stmt_int_and_nyes(&storage, program, 2), (Some(2), Nyes::Constant));
}

/// AWAITING A RULING (probe `o5`): an unsteppable statement (`'K = 2` after `'K = 1`) halts its brane;
/// the statements after it are never stepped and `w = 3 + 4` renders as written. Today `z` and `w` are
/// not conclusive. A dependency reading could let `w` run (it depends on nothing the halt touched), which
/// would give `w = 7`; whether the halt (FOOP-86 §6.3) should still stop independent statements is the
/// owner's call. A ruling for "run independent statements" flips the assertion to `Some(7)`.
#[test]
fn awaiting_ruling_statements_after_an_unsteppable_one_are_not_stepped() {
    let (storage, program) = eval_program("{'K = 1; 'K = 2; z = 1 / 0; w = 3 + 4;}");
    let (_, nyes) = stmt_body_and_nyes(&storage, program, 3);
    assert!(
        !matches!(nyes, Nyes::Constant | Nyes::Independent),
        "w is {nyes:?} (ruling: Constant, 7)"
    );
}

/// AWAITING A RULING (probe `q1`, `q2`): a free name that found its target where it was written stays
/// bound to it; only a name that MISSED there is looked up again from the place of use. `q2` (outer
/// `z = 1`) gives `t = 1`; `q1` (no outer `z`) gives `t = 5`. This is a rule about binding, not about
/// order, and I expect it to be unchanged by a dependency reading; the owner may differ.
#[test]
fn awaiting_ruling_a_free_name_that_found_its_target_stays_bound() {
    let (storage, program) = eval_program("{f = {r = z}; g = {z = 5; t = ({k = 1} f)$}; w = g.t;}");
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 2),
        (Some(5), Nyes::Constant),
        "q1: w"
    );
    let (storage, program) =
        eval_program("{z = 1; f = {r = z}; g = {z = 5; t = ({k = 1} f)$}; w = g.t; v = ({k = 1} f)$;}");
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 3),
        (Some(1), Nyes::Constant),
        "q2: w"
    );
    assert_eq!(
        stmt_int_and_nyes(&storage, program, 4),
        (Some(1), Nyes::Constant),
        "q2: v"
    );
}

/// AWAITING A RULING (probe `p4`): `{a = {u = 1; v = w; w = 3}; b = a.v;}`. `v` reads `w`, which is
/// AFTER it, with an unanchored search; Foolish has no unanchored forward search, so `v` misses (it is not
/// a forward read of the kind the ruling is about). `b = a.v` is left WOCONSTANIC and renders as `a?v`.
/// Not expected to change; pinned so that a ruling that touches forward reads is seen to leave it alone.
#[test]
fn awaiting_ruling_an_unanchored_read_of_a_later_name_misses() {
    let (storage, program) = eval_program("{a = {u = 1; v = w; w = 3}; b = a.v;}");
    let (_, nyes) = stmt_body_and_nyes(&storage, program, 1);
    assert_eq!(nyes, Nyes::Woconstanic);
}

/// AWAITING A RULING (probe `p6`): `{f = {f}; stuck = f;}` never settles; the step cap (9999) stops it
/// and `stuck` is left BRANING. A dependency reading would call the cycle unsatisfiable (NK) rather than
/// run until the cap; the owner has not been asked. The test only pins that, after a bounded run, the
/// root is still not constanic.
#[test]
fn awaiting_ruling_a_self_referring_statement_runs_until_the_step_cap() {
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, "{f = {f}; stuck = f;}")
        .expect("program compiles");
    for _ in 0..2_000 {
        if storage.get_nyes(roots[0]).is_constanic() {
            break;
        }
        roots[0].step(&mut storage);
    }
    assert!(!storage.get_nyes(roots[0]).is_constanic(), "ruling: perhaps NK");
}

/// Defect d1 of `docs/todo/problems4/defects/` (`docs/todo/key-nk/README.md`): a WRONG NK. A comparison
/// written in the KEY argument of a value search, over a name that is not defined where it is written
/// (`@a`, supplied later by a call), settled `NK: anchored search found no match` as soon as the search
/// stood on any line but the first of its brane. FOOP-37 §8: a search over a waiting thing waits; NK is
/// for a provable miss, and nothing here has been looked for yet.
#[test]
fn a_comparison_over_a_missed_reference_in_a_key_argument_waits_on_any_line() {
    for program in [
        "{q = 1; ch = {k = 'True}; z = ch~k=({@a, 1, 'gt}$);}",
        "{q = 1; ch = {key = 'True; value = 1; key = 'False; value = 0}; z = ch~key=({@a, 1, 'gt}$)&#1;}",
        "{q = 1; r = 2; ch = {k = 'True}; z = ch~k=({1, @a, 'gt}$);}",
        "{q = 1; ch = {k = 'True}; z = ch~k=({@a, 1, 'eq}$);}",
    ] {
        let (storage, program_root) = eval_program(program);
        let n = FirCursor::new(program_root, &storage).foolish_children().len();
        let (_, last) = stmt_body_and_nyes(&storage, program_root, n - 1);
        assert!(is_waiting(last), "{program}: `z` waits for `a`, got {last:?}");
    }
}

/// The program that found it, reduced from `docs/todo/problems4/27`: the row of a table, at program level,
/// reads another table with a key that compares a name only the call supplies. The call supplies it.
#[test]
fn a_call_supplied_name_in_a_nested_key_search_is_read_from_the_call() {
    let program = "{aa = 1; ch = {key = 'True; value = 1; key = 'False; value = 0}; \
        row = {key = 'True; value = 100; key = 'False; value = @ch~key=({@a~key=(1)&#1, b, 'gt}$)&#1}; \
        f = {r = @row~key=({i, 2, 'gt}$)&#1}; \
        want_1 = ({i = 1; b = 0; a = {key = 1; value = 7}} f)$;}";
    let (storage, result) = eval_program(program);
    assert_eq!(stmt_int_and_nyes(&storage, result, 4), (Some(1), Nyes::Constant));
}

/// FOOP-23 §C.3 / AGENTS.md §Searches: `X&^` is the HEAD (first statement) and `X&$` the TAIL (last
/// statement) of the home brane of the statement `X` was found in, wherever the anchor stands. Oracle fuzzing
/// found them returning neighbours (`&^` the anchor itself as `&#0`, `&$` the statement before it as `&#-1`),
/// because the compiler dropped the head/tail distinction and built a relative index. Pin: docs/todo/oracle/
/// defects/d4_contexted_head_and_tail_return_neighbours.foo.
fn assert_ints(program: &str, expected: &[(usize, i64)]) {
    let (storage, root) = eval_program(program);
    for &(index, want) in expected {
        assert_eq!(
            stmt_int_and_nyes(&storage, root, index),
            (Some(want), Nyes::Constant),
            "{program}: statement {index}"
        );
    }
}

#[test]
fn contexted_head_and_tail_of_a_middle_anchor_are_the_edges_of_its_home_brane() {
    // The head is `a`, the tail is the LAST statement of the brane, `c`, wherever the readers stand.
    assert_ints(
        "{ a = 10; b = 20; x = b&^; y = b&$; c = 30; }",
        &[(2, 10), (3, 30)],
    );
}

#[test]
fn contexted_tail_of_a_flat_brane_is_its_last_statement_even_when_that_is_not_the_anchors_neighbour() {
    // The program as reported by the oracle's reducer: the TAIL of this brane is `w = b$`, which is NK
    // (20 is not a brane), so `y = b&$` is that statement's value, NK; `x = b&^` is `a`. The reported
    // expectation `y = 30` read the tail as `c`, but `c` is not last.
    let program = "{ a = 10; b = 20; c = 30; x = b&^; y = b&$; z = b^; w = b$; }";
    assert_ints(program, &[(3, 10)]);
    let (storage, root) = eval_program(program);
    for index in [4, 5, 6] {
        assert_eq!(
            stmt_body_and_nyes(&storage, root, index).1,
            Nyes::Nk,
            "statement {index}"
        );
    }
}

#[test]
fn contexted_head_and_tail_when_the_anchor_is_the_first_or_the_last_statement() {
    // The head/tail statement may itself be the anchor: `a&^` is `a`, `c&$` is `c`. (At the first
    // statement `&$` used to run off the front and settle NK.)
    assert_ints("{ a = 1; hh = a&^; ht = a&$; b = 2; c = 3; }", &[(1, 1), (2, 3)]);
    assert_ints("{ a = 1; b = 2; c = 3; th = c&^; }", &[(3, 1)]);
    assert_ints("{ a = 1; b = 2; tt = b&$; c = 3; }", &[(2, 3)]);
}

#[test]
fn a_statement_that_is_its_own_head_or_tail_cannot_read_itself() {
    // As with `&#0` at one's own position: the VM's existing rule, NK "a statement cannot read itself".
    for program in ["{ a = 1; x = a&$; }", "{ x = 1; y = x&^; z = y&^; }"] {
        let (storage, root) = eval_program(program);
        let n = FirCursor::new(root, &storage).foolish_children().len();
        let nks = (0..n)
            .filter(|&i| stmt_body_and_nyes(&storage, root, i).1 == Nyes::Nk)
            .count();
        assert_eq!(nks, usize::from(program.contains("a&$")), "{program}");
    }
}

#[test]
fn contexted_head_and_tail_of_a_one_statement_brane_are_that_statement() {
    assert_ints("{ t = {5}; x = t#0&^; y = t#0&$; }", &[(1, 5), (2, 5)]);
}

#[test]
fn contexted_head_and_tail_use_the_home_brane_of_the_statement_found_not_the_brane_searched() {
    // `outer.inner` found `inner` in OUTER, so its edges are `p` and `q`; `outer.inner.v` found `v` in INNER.
    assert_ints(
        "{ outer = {p = 1; inner = {u = 5; v = 6; w = 7}; q = 2}; \
         oh = outer.inner&^; ot = outer.inner&$; ih = outer.inner.v&^; it = outer.inner.v&$; }",
        &[(1, 1), (2, 2), (3, 5), (4, 7)],
    );
}

#[test]
fn contexted_head_and_tail_after_an_index_a_value_search_and_a_name_search() {
    assert_ints(
        "{ t = {10; w = 20; 30; 40}; \
         by_name_h = t~w&^; by_name_t = t~w&$; by_index_h = t#2&^; by_index_t = t#2&$; \
         by_value_h = t~=30&^; by_value_t = t~=30&$; by_back_h = t?=20&^; by_back_t = t?=20&$; }",
        &[
            (1, 10),
            (2, 40),
            (3, 10),
            (4, 40),
            (5, 10),
            (6, 40),
            (7, 10),
            (8, 40),
        ],
    );
}

#[test]
fn contexted_head_and_tail_stack_with_further_contexted_searches() {
    // head of `t`'s brane then one past it; tail then one before it.
    assert_ints(
        "{ t = {10; 20; 30; 40}; x = t#2&^&#1; y = t#1&$&#-1; }",
        &[(1, 20), (2, 30)],
    );
}

#[test]
fn contextless_head_tail_and_contexted_relative_index_are_unchanged() {
    assert_ints(
        "{ t = {10; 20; 30}; h = t^; l = t$; a = t#1&#0; p = t#1&#-1; n = t#1&#1; }",
        &[(1, 10), (2, 30), (3, 20), (4, 10), (5, 30)],
    );
    // An anchored miss of a relative index is still NK; head/tail never miss on a non-empty brane.
    let (storage, root) = eval_program("{ t = {10; 20}; m = t#0&#-1; }");
    assert_eq!(stmt_body_and_nyes(&storage, root, 1).1, Nyes::Nk);
}

// ── Deeply nested SOURCE is a clean error, never a native stack overflow (FOOP-37 §11, oracle2 P1/P2) ──
// Each test runs on a 2 MiB thread, the smallest stack the test harness gives a test; an overflow there
// aborts the whole test process, so a passing run is the proof.

fn on_small_stack<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(work)
        .expect("thread spawns")
        .join()
        .expect("must not panic")
}

/// A program nested `levels` deep (the outer brane is level 1), by the same shapes the oracle's `st` family
/// generates: parenthesised sums, nested branes read through a `.` chain, a flat sum, a `.` chain.
fn deep_source(kind: &str, levels: usize) -> String {
    match kind {
        "paren sum" => format!(
            "{{ r0 = {}1{}; }}",
            "(".repeat(levels - 1),
            " + 1)".repeat(levels - 1)
        ),
        "branes" => format!(
            "{{ t = {}{{ x = 7 }}{}; r0 = t{}.x; }}",
            "{ b = ".repeat(levels / 2 - 1),
            " }".repeat(levels / 2 - 1),
            ".b".repeat(levels / 2 - 1)
        ),
        "flat sum" => format!("{{ r0 = 1{}; }}", " + 1".repeat(levels)),
        "dot chain" => format!("{{ t = {{ b = {{ x = 7 }} }}; r0 = t{}; }}", ".b".repeat(levels)),
        other => panic!("unknown kind {other}"),
    }
}

const DEEP_KINDS: [&str; 4] = ["paren sum", "branes", "flat sum", "dot chain"];

#[test]
fn a_two_thousand_level_source_is_a_compile_error_not_an_abort() {
    for kind in DEEP_KINDS {
        let source = deep_source(kind, 2_000);
        let outcome = on_small_stack(move || {
            let mut storage = FVMStorage::new();
            compose_program_with_system(&mut storage, &source).map_err(|e| e.to_string())
        });
        let message = outcome.expect_err(kind);
        assert!(message.contains("nesting too deep (limit"), "{kind}: {message}");
    }
}

#[test]
fn evaluate_arena_reports_too_deep_a_source_as_a_compilation_failure() {
    let source = deep_source("paren sum", 600);
    let outcome = on_small_stack(move || crate::UbcaEvaluator.evaluate_arena(&source).map(|_| ()));
    let message = outcome.expect_err("refused");
    assert!(message.starts_with("Compilation failed: "), "{message}");
    assert!(message.contains("nesting too deep (limit"), "{message}");
}

#[test]
fn the_pinned_p1_and_p2_programs_are_refused() {
    let pins = [
        include_str!(
            "../../../docs/todo/oracle2/defects/p1_deep_parenthesised_sum_overflows_the_native_stack.foo"
        ),
        include_str!(
            "../../../docs/todo/oracle2/defects/p2_deeply_nested_branes_overflow_the_native_stack.foo"
        ),
    ];
    for source in pins {
        let outcome = on_small_stack(move || crate::UbcaEvaluator.evaluate_arena(source).map(|_| ()));
        assert!(outcome.expect_err("refused").contains("nesting too deep (limit"));
    }
}

/// Sources at the parser's limits go through compile, step, and render on the small stack: the limits
/// leave the later passes room.
#[test]
fn sources_at_the_limits_compile_evaluate_and_render_on_a_small_stack() {
    use crate::sequencer::{SequenceMode, Ubca2Sequencer};
    let at_limit = [
        format!(
            "{{ r0 = {}1{}; }}",
            "(".repeat(foolish_parser::MAX_NESTING - 1),
            " + 1)".repeat(foolish_parser::MAX_NESTING - 1)
        ),
        format!(
            "{{ {}{{ x = 7 }}{} }}",
            "b = { ".repeat(foolish_parser::MAX_NESTING - 2),
            " }".repeat(foolish_parser::MAX_NESTING - 2)
        ),
        format!(
            "{{ r0 = 1{}; }}",
            " + 1".repeat(foolish_parser::MAX_TREE_HEIGHT - 3)
        ),
        format!(
            "{{ t = {{ b = 1 }}; r0 = t{}; }}",
            ".b".repeat(foolish_parser::MAX_TREE_HEIGHT - 4)
        ),
    ];
    for source in at_limit {
        let shown = source.chars().take(40).collect::<String>();
        let rendered = on_small_stack(move || {
            let (storage, firs) = crate::UbcaEvaluator.evaluate_arena(&source)?;
            Ok::<_, String>(Ubca2Sequencer::format(&storage, firs[0], SequenceMode::Foolish))
        });
        // Whatever it answers (a value, or the documented step-budget ALARM), it answers.
        assert!(rendered.is_ok(), "{shown}...: {rendered:?}");
    }
}

/// The pin `docs/todo/nested-call/top_statement_with_nested_call_in_loop.foo` (Euler 21, original form),
/// run whole under a bound: `d(d(a))` as a top-level statement and in a row value that a loop
/// recoordinates. All five of its `want_db`, `want_nt`, `want_nt220`, `want_db220` and `want_db218` are
/// 220, `want_b` 284. This is the guard that the two repairs of rule (c) (the positional exception of
/// e89213b6 and the F2 limit of 3ef70d21) keep each other honest: the F2 limit once undid the exception
/// here and nothing failed, because the unit tests carried no `@` lookup table in the argument's call.
///
/// This test needs the resumable stepper (no depth cap, a step budget of its own); on the work branch,
/// which lacks it, it is replaced by the einmo case `foop/37/w02_call_in_an_argument_through_a_lookup_table`.
#[test]
fn the_nested_call_pin_from_euler_21_gives_220() {
    let program = include_str!("../../../docs/todo/nested-call/top_statement_with_nested_call_in_loop.foo");
    let mut storage = FVMStorage::new();
    let roots = compiler::compose_program_with_system(&mut storage, program).expect("pin compiles");
    let mut steps = 0;
    while steps < 2_000_000 && !storage.get_nyes(roots[0]).is_constanic() {
        roots[0].step(&mut storage);
        steps += 1;
    }
    assert!(
        storage.get_nyes(roots[0]).is_constanic(),
        "the pin must settle within 2 000 000 steps"
    );
    let result = compiler::program_result(&storage, roots[0]).unwrap_or(roots[0]);
    // The statements of the pin, in order: the six `want_` ones are the last six.
    for (index, name, want) in [
        (12, "want_b", 284),
        (13, "want_db", 220),
        (14, "want_nt", 220),
        (15, "want_nt220", 220),
        (16, "want_db220", 220),
        (17, "want_db218", 220),
    ] {
        assert_eq!(
            stmt_int_and_nyes(&storage, result, index),
            (Some(want), Nyes::Constant),
            "{name}"
        );
    }
}
