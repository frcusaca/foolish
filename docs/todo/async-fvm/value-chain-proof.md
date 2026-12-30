# The value chain: why a cached shortcut is sound

`FirPointer::value` follows `settled_constanic_result` (a node's `ubc_children[0]`, offered only when the node
is constanic) until a node offers none. It used to do so by native recursion, once per call, so a loop that
grows the chain by one link per iteration paid O(chain) per call (O(n squared) overall) and overflowed the
native stack at about 52 000 links (`docs/todo/deep/README.md` d2; `FirCursor::as_i64` the same, about 25 000).

## What is read, and what can change it

A LINK is the pair (A, B) with `B = A.ubc_children[0]` read while A is constanic. Whether the link exists
depends on exactly two facts about A: A's `nyes` is constanic, and A's first `ubc_children` entry.

Every write to either fact goes through one of two doors of `FVMStorage`: `with_mut` and `get_mut` (both
call `touch`). `ProtoBrane::set_nyes`, `push_ubc_child`, `push_search_result` and `clear_ubc_children` are
reachable only through them (checked: no other code writes a `payload`; `set_unsteppable_cause` touches
neither fact; the one other direct slot write, `foolish_children.push` in `revive_at`, is not read by the chain).
The writers, by site:

* `push_search_result` / `push_ubc_child` in `fir_op_step` arms and `search_dispatch` (searches, `Index`,
  `Comparison`, `Statement` adopting its body, `Mark` nodes): called on the node being stepped, which is
  pre-constanic at that time, and on nodes `revive_at` has just allocated (`new_ptr`), which no earlier
  `value` call can have walked, since the pointer did not exist.
* `set_nyes`: stepping moves a node forward to a constanic state; `halt_if_unsteppable` and the evaluator's
  alarm set `Nk` on nodes that may already be constanic (constanic to constanic: the gate is unchanged, the
  link unchanged); `revive_at` resets a COPY's state (`transform_for_clone`) on the copy only.
* `clear_ubc_children`: no caller.

So the claim "a constanic node's link never changes" holds for every writer I could find, but it rests on
reading about 100 call sites. The cache therefore does not rely on that claim alone.

## The cache, and the guard that makes it sound by construction

Each slot gets three plain cells (interior mutability, because `value` takes `&FVMStorage`):

* `frozen`: set when a `value` walk FOLLOWED this slot's link (so the slot was constanic and had a child);
* `shortcut`: a target slot index and the `chain_epoch` it was recorded in;
* `FVMStorage::chain_epoch`: bumped whenever `with_mut` or `get_mut` is called on a FROZEN slot (the flag is
  then cleared on that slot).

A shortcut `head -> T` is recorded after a walk from `head` that followed at least one link, and every node on
the walk that was left through its link is frozen. A shortcut is USED only when its epoch equals the current
`chain_epoch`. Any write to a frozen slot, whatever it writes, changes the epoch, so no shortcut recorded
before it can be read after it. A shortcut therefore survives exactly while no frozen slot was written, and in
that interval every link it jumps over is the one it was recorded with. This is the whole argument; the claim
about the writers above only says the epoch should rarely change, which is a cost matter, not a soundness one.
`stats` counts the bumps (`chain_bumps` in the `STATS` line), and the measurement section of the report says how
often they occurred.

## Which links are cached, and the end of a chain

* Cached: links of slots that were constanic and had a first child when walked, recorded as a jump to the node
  where the walk stopped.
* NOT cached past: the target T itself. T is where no result was offered: pre-constanic, or constanic with no
  child. T CAN later gain a result (a pre-constanic node settling and pushing a result), and T is not frozen
  when it ends a walk, so its writes do not bump the epoch. The shortcut is therefore only ever a jump TO T,
  never a claim about T: after jumping, the walk continues from T with the ordinary test, and extends (and
  re-records the head's shortcut) if T now offers a result. Case (iii) of the unit tests builds exactly this.
* A non-constanic node in the middle of a chain does not exist by construction: the walk stops at the first one.
  If a frozen node later became pre-constanic it was written, hence the epoch moved.

## as_i64

`as_i64` returned `Some` at the first `IndepInt` along the chain. It now takes the end of `value()` and reads it.
The two differ only if an `IndepInt` node had a settled child; none does (an `IndepInt` has no children and
`fir_op_step` pushes none), and in debug builds `as_i64` is checked against the old walk on every call.

## Checks

Debug builds compare `value` with an uncached iterative walk on every call (the shadow check; it is off with
`FOOLISH_SHADOW=0`); `value_reference` (the old recursive function) is kept under `cfg(test)` and compared on
random chains.

## Last Updated

**Date**: 2026-12-31
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: soundness argument for the value-chain shortcut cache, written before the code.
