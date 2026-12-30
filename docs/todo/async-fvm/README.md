# Async FVM with garbage collection — study material

Not a specification and not in force. Opened by the human on 2026-12-18: "Asynchronous parallel FIR tree
evaluation with garbage collection discarding memories we don't need … needs many iterations before
coding."

| File | What it is |
|---|---|
| [stepper-brief.md](stepper-brief.md) | The measured starting point and the first sketch (one of its rules is corrected by the design study, F3) |
| [measurements-2026-12-18.md](measurements-2026-12-18.md) | Steps, arena slots, depth, time and memory against problem size, on an instrumented build |
| [s2-results.md](s2-results.md) | Stage S2: the search costs removed (pattern compilation, shared-node sift, climb allocation, `is_at_or_beneath`), before and after |
| [integration-report.md](integration-report.md) | The stepper and search-cost branch merged onto the work branch: conflicts, tests, a 47 192-program differential in six configurations, the real-bound Euler re-run, the recommendation |
| [../climb/README.md](../climb/README.md) | The ancestral name climb: shares by name class, why a null-characterized name need not resolve to the system statement, the direct path and its proof, the miss-memo condition (results in `../climb/results.md`) |
| [design-iteration-1.md](design-iteration-1.md) | The first design iteration: how evaluation proceeds today, what may be discarded, three scheduling architectures, concurrency, a staged path, prior art, nine questions for the human (Q1–Q9) |
| [s1-results.md](s1-results.md) | Stages S0 (counters) and S1 (resumable path, shadow-checked against the old descent over the whole suite) built and measured on the experiment branch `claude/foop-37-stepper-1346c51b`; where the acceptance programs spend their time next |
| [design-iteration-2.md](design-iteration-2.md) | The second iteration, under the owner's rulings: dependency readiness (the read-wait rule), garbage collection with a compact frame record and its reachability rule, memory arithmetic for Euler 7 to 21, a memo of the ancestral climb, a parallelism census, a staged plan G0 to G9, ten questions for the owner |
| [order-dependence.md](order-dependence.md) | Today's output of the order-dependent probes, what a dependency reading says, and the tests that pin them |
| [probes/](probes/) | The programs those documents cite (`o*`, `p*`, `q*`, `e6_*`, and the `*.tpl` templates) |

Two crashes found by the study and present on `jia` as well: `{a = 0; b = a&~c; c = 2 + 3;}` panics
("pre-constanic body in search candidate", `probes/o3.foo`; still unrepaired, pinned) and
`{a = 0; b = a&#1; c = 7;}` overflowed the native stack (`probes/p3.foo`; repaired on the work branch).
Both, and the other order-dependent programs, are in [order-dependence.md](order-dependence.md).

The value chain (`FirPointer::value`, `as_i64`) is iterative with an epoch-guarded shortcut cache:
[value-chain-proof.md](value-chain-proof.md), measurements in [value-chain-results.md](value-chain-results.md).

## Last Updated

**Date**: 2026-12-31
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Added the value-chain proof and results (iterative `value`, shortcut cache, nesting alarm).
