# Lookup-table ergonomics — study material

Not a specification and not in force. Opened by the human on 2026-12-18: "should be easier to construct
a table, then `value table 'lookup$` to trigger."

[proposal.md](proposal.md) is a read-only design study: how lookup tables are written today, six
failure modes (F1–F6), four candidate designs (A: `{value, table, 'lookup}$` as one line of ordinary
Foolish; B: `'cond`; C: the literal concatenation, which does not work; D: construction aids), a
recommendation and seven decisions for the human (Q-a to Q-g). [programs/](programs/) holds every
program it ran, including `pin_tests.foo`.

[system-branes.md](system-branes.md) (2026-12-24) records the DRAFT additions to `system/system.foo` that
followed (`'lookup`, `'cond`, `'mod`, function branes `abs`, `min`, `max`, `even`, `odd`, `divides`, `gcd`,
`pow`), their einmo cases, the measured proposals not built, and the decisions H1-H7 for the owner.

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Added a pointer to `system-branes.md`.
