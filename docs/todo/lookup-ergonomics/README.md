# Lookup-table ergonomics — study material

Not a specification and not in force. Opened by the human on 2026-12-18: "should be easier to construct
a table, then `value table 'lookup$` to trigger."

[proposal.md](proposal.md) is a read-only design study: how lookup tables are written today, six
failure modes (F1–F6), four candidate designs (A: `{value, table, 'lookup}$` as one line of ordinary
Foolish; B: `'cond`; C: the literal concatenation, which does not work; D: construction aids), a
recommendation and seven decisions for the human (Q-a to Q-g). [programs/](programs/) holds every
program it ran, including `pin_tests.foo`.

## Last Updated

**Date**: 2026-12-18
**Updated By**: Claude Code / claude-fable-5-2
**Changes**: Created, as the index of the study material copied in from session scratch space.
