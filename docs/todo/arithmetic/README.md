# Integer arithmetic range

## Open question for the owner

Foolish integers are `i64`. Overflow now settles the operator NK (reason `integer overflow`), the same way
division by zero does. Should Foolish instead have arbitrary-precision integers (a bignum)? That would be a new
superpower, so it is not decided here. Without it, `2^40 * 2^40` and any factorial past 20 are NK, which limits
the Euler programs (docs/todo/euler/progress.md, "c03").

## Behaviour before and after

| Program | Before | After |
|---|---|---|
| `{a = 1099511627776; b = a * a;}` | debug build: VM panic "attempt to multiply with overflow" (`combine`, `fvm_storage.rs`); release build: wraps silently | `b = ...;  !! NK: integer overflow`, rest of the brane keeps stepping |
| `9223372036854775807 + 1` | panic / wrap | NK, `integer overflow` |
| `0 - 9223372036854775807 - 2` | panic / wrap | NK, `integer overflow` |
| `-(0 - 9223372036854775807 - 1)` (negating `i64::MIN`) | panic / wrap | NK, `integer overflow` |
| `i64::MIN / -1`, `i64::MIN % -1` | Rust panic (always, any build) | NK, `integer overflow` (unit test; `i64::MIN` has no literal) |
| literal `9223372036854775808` (derived from code, not run) | `n as i64` wrapped it to `i64::MIN` | NK, `integer literal out of range` |
| literal above `u64::MAX` (derived from code, not run) | lexer saturated to `u64::MAX`, then `as i64` gave `-1` | NK, `integer literal out of range` |

There is no `abs` operator in the VM, so `abs(i64::MIN)` does not arise. Because `-9223372036854775808` is
written as a negation of the literal `9223372036854775808`, `i64::MIN` cannot be written as a literal.

## Programs

- Unit tests: `foolish-ubca2/src/fvm_storage/tests.rs` (`operator_integer_overflow_settles_nk`,
  `operator_arithmetic_at_the_i64_edge_still_settles_constant`, `integer_literal_beyond_i64_is_nk_not_wrapped`,
  `overflowing_statement_is_nk_and_brane_keeps_stepping`).
- Einmo case: `foolish-ubca2/einmo_suite/input/arith/overflow.foo`.

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Created: overflow behaviour, before/after table, and the bignum question.
