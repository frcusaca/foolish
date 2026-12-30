//! Tests for the value chain (`FirPointer::value`, `FirCursor::as_i64`) and for the path-depth cap alarm.
//!
//! The strongest check is not here: in a debug build every `value` and `as_i64` call in the whole suite is
//! compared with an uncached iterative walk (`value_walk`). These tests pin what that check cannot see:
//! chains too long for the native stack, equality with the old recursive definition on random chains,
//! shortcuts that must not outlive a write, and the nesting alarm. The argument is
//! `docs/todo/async-fvm/value-chain-proof.md`.

use super::*;
use crate::sequencer::{SequenceMode, Ubca2Sequencer};

/// A brane node under `root` that is constanic (`Constant`).
fn settled(storage: &mut FVMStorage, root: FirPointer) -> FirPointer {
    let node = storage.make_my_child(
        root,
        FirSpec::Brane {
            characterizations: Characterizations::default(),
        },
    );
    storage.with_mut(node, |fir| fir.set_nyes(Nyes::Constant));
    node
}

/// Makes `from` offer `to` as its settled result.
fn link(storage: &mut FVMStorage, from: FirPointer, to: FirPointer) {
    storage.with_mut(from, |fir| fir.push_ubc_child(to, Nyes::Constant));
}

fn fresh() -> (FVMStorage, FirPointer) {
    let mut storage = FVMStorage::new();
    let root = storage.make_root(FirSpec::Brane {
        characterizations: Characterizations::default(),
    });
    (storage, root)
}

/// (i) A 200 000-link chain, on a 2 MB thread (the old recursion needed about 190 bytes a link: it
/// overflowed at about 10 000 here). `value` returns the final node, and `as_i64` reads its integer.
#[test]
fn a_200_000_long_chain_does_not_overflow_a_2_mb_stack() {
    let outcome = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(|| {
            let (mut storage, root) = fresh();
            let end = storage.make_my_child(root, FirSpec::IndepInt { value: 42 });
            let mut head = end;
            for _ in 0..200_000 {
                let node = settled(&mut storage, root);
                link(&mut storage, node, head);
                head = node;
            }
            assert_eq!(head.value(&storage), end);
            assert_eq!(FirCursor::new(head, &storage).as_i64(), Some(42));
            // A second call from the same head and one from the middle are fast and equal.
            assert_eq!(head.value(&storage), end);
            let middle = storage.foolish_children(root)[100_000];
            assert_eq!(middle.value(&storage), end);
        })
        .expect("spawn")
        .join();
    assert!(outcome.is_ok(), "the chain walk must not overflow or panic");
}

/// A chain that grows at the head, one link per call as in a state-carrying loop, costs O(1) a call
/// after the first: the cache holds, so no write has retired it.
#[test]
fn a_chain_grown_at_the_head_is_walked_once() {
    let (mut storage, root) = fresh();
    let end = storage.make_my_child(root, FirSpec::IndepInt { value: 7 });
    let mut head = end;
    for _ in 0..5_000 {
        let node = settled(&mut storage, root);
        link(&mut storage, node, head);
        head = node;
        assert_eq!(head.value(&storage), end);
    }
    assert_eq!(
        storage.step_stats().chain_bumps,
        0,
        "building the chain wrote no frozen slot"
    );
}

/// (ii) Random forests of chains: `value` equals the old recursive definition on every node, before and
/// after the chains are extended and a link is cut (writes between reads).
#[test]
fn value_equals_the_recursive_reference_on_random_chains() {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = move |bound: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % bound as u64) as usize
    };
    for round in 0..40 {
        let (mut storage, root) = fresh();
        let mut nodes: Vec<FirPointer> = Vec::new();
        for _ in 0..(20 + next(200)) {
            let node = settled(&mut storage, root);
            // Link to an older node, or leave it an end; a few nodes are pre-constanic.
            if !nodes.is_empty() && next(4) != 0 {
                let target = nodes[next(nodes.len())];
                link(&mut storage, node, target);
            }
            if next(8) == 0 {
                storage.with_mut(node, |fir| fir.set_nyes(Nyes::Braning));
            }
            nodes.push(node);
        }
        for _phase in 0..3 {
            for &node in &nodes {
                assert_eq!(
                    node.value(&storage),
                    node.value_reference(&storage),
                    "round {round}"
                );
            }
            // Writes: settle a pre-constanic node, give an end a result, cut a middle link by resetting.
            for _ in 0..10 {
                let at = nodes[next(nodes.len())];
                match next(3) {
                    0 => storage.with_mut(at, |fir| fir.set_nyes(Nyes::Constant)),
                    1 if storage.get_nyes(at).is_constanic()
                        && FirCursor::new(at, &storage).ubc_children().is_empty() =>
                    {
                        let target = nodes[next(nodes.len())];
                        if target != at && target.value_reference(&storage) != at {
                            link(&mut storage, at, target);
                        }
                    }
                    _ => storage.with_mut(at, |fir| fir.set_nyes(Nyes::Braning)),
                }
            }
        }
    }
}

/// (iii) A cached link must not be used after the end of the chain gains a result, nor after a middle node
/// stops being constanic.
#[test]
fn a_cached_chain_is_not_used_after_its_end_or_a_middle_node_changes() {
    let (mut storage, root) = fresh();
    let [a, b, c, t] = [(); 4].map(|()| settled(&mut storage, root));
    link(&mut storage, a, b);
    link(&mut storage, b, c);
    link(&mut storage, c, t);
    assert_eq!(a.value(&storage), t, "walked and recorded");
    assert_eq!(a.value(&storage), t, "served from the shortcut");

    // The END gains a result: it was never frozen, so the epoch did not move, and the walk must go on.
    let epoch = storage.chain_epoch();
    let u = settled(&mut storage, root);
    link(&mut storage, t, u);
    assert_eq!(storage.chain_epoch(), epoch, "the end of a chain is not frozen");
    assert_eq!(a.value(&storage), u, "the end gained a result: not final");
    assert_eq!(b.value(&storage), u);
    assert_eq!(a.value_reference(&storage), u);

    // A MIDDLE node (frozen by the walks) stops being constanic: every shortcut is retired.
    storage.with_mut(b, |fir| fir.set_nyes(Nyes::Braning));
    assert!(
        storage.chain_epoch() > epoch,
        "writing a frozen slot moves the epoch"
    );
    assert_eq!(
        a.value(&storage),
        b,
        "the walk now stops at the pre-constanic node"
    );
    // It settles again, with a different result: the old target is not remembered.
    let v = settled(&mut storage, root);
    storage.with_mut(b, |fir| fir.set_nyes(Nyes::Constant));
    assert_eq!(a.value(&storage), u);
    storage.with_mut(c, |fir| fir.set_nyes(Nyes::Nk));
    let vend = v.value(&storage);
    link(&mut storage, v, vend);
    assert_eq!(a.value(&storage), a.value_reference(&storage));
}

/// `as_i64` on a chain ending in an integer, in one that ends elsewhere, and on a pre-constanic head.
#[test]
fn as_i64_follows_the_chain_to_its_integer() {
    let (mut storage, root) = fresh();
    let int = storage.make_my_child(root, FirSpec::IndepInt { value: -5 });
    let a = settled(&mut storage, root);
    let b = settled(&mut storage, root);
    link(&mut storage, a, b);
    assert_eq!(
        FirCursor::new(a, &storage).as_i64(),
        None,
        "the chain ends in a brane"
    );
    link(&mut storage, b, int);
    assert_eq!(FirCursor::new(a, &storage).as_i64(), Some(-5));
    storage.with_mut(a, |fir| fir.set_nyes(Nyes::Braning));
    assert_eq!(
        FirCursor::new(a, &storage).as_i64(),
        None,
        "a pre-constanic head offers no result"
    );
    assert_eq!(FirCursor::new(int, &storage).as_i64(), Some(-5));
}

fn count_down(n: u32) -> String {
    format!(
        "{{ rows = {{key = 'True; value = 0; key = 'False; value = ({{n = n - 1}} down)$}}; \
         down = {{r = @rows~key=({{n, 0, 'eq}}$)&#1}}; got = ({{n = {n}}} down)$; }}"
    )
}

/// (iv) A program that reaches the path cap ends with the nesting alarm after few steps, from
/// `step_to_constanic_with_budget`, and not with the step-budget alarm after the whole budget.
#[test]
fn reaching_the_path_cap_ends_the_run_with_the_nesting_alarm() {
    let (storage, root) = stepper::with_test_path_cap(150, || {
        let mut storage = FVMStorage::new();
        let roots = compose_program_with_system(&mut storage, &count_down(200)).expect("compiles");
        (storage, roots[0])
    });
    let mut storage = storage;
    let err = stepping::step_to_constanic_with_budget(&mut storage, root, 1_000_000_000)
        .expect_err("a path of 150 levels cannot hold 200 nested calls");
    assert_eq!(err, stepping::NESTING_ALARM);
    assert!(
        storage.step_stats().steps < 100_000,
        "the run must end at once, not spin to the budget: {} steps",
        storage.step_stats().steps
    );
    assert!(
        !err.chars().any(|c| c.is_ascii_digit()),
        "no numbers in the alarm"
    );
}

/// The same program with room enough (default cap) is untouched by the cap.
#[test]
fn a_program_under_the_cap_is_not_reported() {
    let mut storage = FVMStorage::new();
    let roots = compose_program_with_system(&mut storage, &count_down(20)).expect("compiles");
    stepping::step_to_constanic_with_budget(&mut storage, roots[0], 1_000_000).expect("settles");
    assert!(!storage.path_cap_hit());
}

/// Through the evaluator: the alarm lands on the root, the banner is its own line above the program, and
/// the rendering parses again.
#[test]
fn the_nesting_alarm_is_a_banner_and_the_rendering_reparses() {
    let (storage, roots) = stepper::with_test_path_cap(150, || {
        crate::UbcaEvaluator
            .evaluate_arena_with_budget(&count_down(200), 1_000_000_000)
            .expect("evaluation returns an alarm-bearing FIR")
    });
    assert_eq!(storage.alarm_reason(roots[0]), Some(stepping::NESTING_ALARM));
    let rendered = Ubca2Sequencer::format(&storage, roots[0], SequenceMode::Foolish);
    assert!(
        rendered.starts_with("!! This Foolish program did not complete stepping: it nests too deeply !!\n"),
        "{rendered}"
    );
    assert!(
        compose_program_with_system(&mut FVMStorage::new(), &rendered).is_ok(),
        "the rendering must parse again:\n{rendered}"
    );
}
