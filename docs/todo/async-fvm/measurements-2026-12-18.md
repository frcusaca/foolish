# Growth measurements (2026-12-18)

Instrumented release build of work-branch head c77b213b (worktree `foop-37-profile`, branch
`claude/foop-37-profile-1346c51b`, never to be merged): counters in `step_inner` and
`step_to_constanic`, limits lifted by `FOOLISH_MAX_DEPTH` / `FOOLISH_MAX_STEPS`, unlimited native stack.
Programs are the mark-free forms (lookup table outside, read as `@rows`); templates in `prof/`.

- **steps**: iterations of `step_to_constanic` (one action each).
- **slots**: arena slots at the end (nothing is ever freed).
- **depth**: deepest `step_inner` recursion reached.
- **visits**: total `step_inner` invocations = nodes walked by the root descent over the whole run.

## Count-down (`({n = N} down)$`, one call per level)

| N | steps | slots | depth | visits | time | peak RSS |
|---|---|---|---|---|---|---|
| 1 | 392 | 261 | 21 | 3 564 | 0.00 s | 6.2 MB |
| 16 | 1 772 | 1 581 | 96 | 79 359 | 0.02 s | 6.2 MB |
| 64 | 6 188 | 5 805 | 336 | 1 017 423 | 0.12 s | 6.3 MB |
| 128 | 12 076 | 11 437 | 656 | 3 916 815 | 0.50 s | 7.8 MB |
| 256 | 23 852 | 22 701 | 1 296 | 15 368 079 | 2.09 s | 12.4 MB |

Per extra level: **92 steps, 88 slots, 5 levels of depth** (corrected 2026-12-29: this said 46 and 44, half of what the table above gives, e.g. (6188 − 1772) / 48 = 92 steps; found by `design-iteration-2.md`). Fixed cost about 350 steps / 220 slots
(the system brane and the program). Visits quadruple when N doubles.

## Sum (`n + ({n = n - 1} sum)$`)

| N | steps | slots | depth | visits | time |
|---|---|---|---|---|---|
| 16 | 1 875 | 1 647 | 112 | 97 247 | 0.02 s |
| 64 | 6 579 | 6 063 | 400 | 1 285 343 | 0.14 s |
| 128 | 12 851 | 11 951 | 784 | 4 976 863 | 0.58 s |

Per level: 49 steps, 46 slots, 6 levels of depth.

## Fibonacci (two calls per level)

| N | value | steps | slots | depth | visits | time | peak RSS |
|---|---|---|---|---|---|---|---|
| 8 | 21 | 6 608 | 6 126 | 58 | 232 351 | 0.04 s | 6.3 MB |
| 12 | 144 | 44 418 | 41 946 | 82 | 2 350 327 | 0.30 s | 20 MB |
| 14 | 377 | 116 048 | 109 806 | 94 | 7 156 615 | 0.86 s | 46 MB |
| 16 | 987 | 303 578 | 287 466 | 106 | 21 368 023 | 2.52 s | 117 MB |

About 95 steps and 90 slots per call of `fib`; depth grows 6 per level, so it stays small.

## What the numbers say

1. **Steps and slots are linear in the number of calls.** Nothing in evaluation itself is superlinear.
2. **Depth is linear in the recursion depth**, 5 to 6 levels per call. The default `MAX_DEPTH = 100`
   is reached at about 16 nested calls; that is the whole reason programs stop near 15 iterations.
3. **The only superlinear cost is the root descent.** Each step walks from the root to the active node.
   Time tracks visits at about 120–135 ns per visit in every run (15.4 M visits -> 2.09 s; 21.4 M -> 2.52 s),
   so the descent IS the running time: quadratic in depth for a deep recursion, and steps x depth in general.
4. **Memory is about 385 bytes per slot, never reclaimed** (fib 16: 111 MB above baseline for 287 k
   slots). A loop of one million iterations at about 90 slots each would need about 34 GB (corrected 2026-12-29; this said 45 slots and 17 GB).
5. Not measured here: the native-stack depth of the copy (`revive_at`), `value()` and the renderer,
   which also grow with nesting; no sampling profiler is installed on this machine (`perf`, `valgrind`
   absent), so the hot spot is established by the counter/time correlation above, not by samples.

## Consequences for staging

- Removing the root descent (resume at the active node) turns time from quadratic to linear and
  removes the depth cap. It changes no result.
- Garbage collection is independent of that and of parallelism, and is what bounds memory. What it can
  free in a NON-tail recursion (`n + (call)$`) is only the finished callee frames; the pending callers
  must stay. In a tail-shaped loop (`value = (… go)$`) the caller's frame is only waiting to pass the
  callee's value up — freeing it needs a forwarding rule, which is a design question, not a mechanism
  already present.
- Slot size (385 bytes) is a separate, purely mechanical saving.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Corrected the per-level step and slot counts and the one-million-iteration estimate (they were
half of what the table gives). Everything else as written 2026-12-18.
