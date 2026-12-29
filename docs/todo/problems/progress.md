# Graded problems in Foolish: progress (2026-12-24)

22 programs in `foolish-ubca2/einmo_suite/input/problems/`, one einmo case each (`problems/NN_what.foo`),
in increasing difficulty. Run with the debug CLI on the FOOP-37 branch (tree of 1be14eb5 plus these files),
default limits (`MAX_STEPS` 10 000, `MAX_DEPTH` 100). Every `want_` value was computed again in Python
at the same bound. "Largest" is the largest instance tried that gave the right answer; "first that
fails" is the first tried above it (the failure is the step alarm `ALARM: step budget exhausted`
in every case below, unless noted); nothing was tried in between unless stated, so the true edge lies
between the two. Sources: docs/todo/problems/candidates.md.

| # | Problem | Case bound | Answers | Largest that works | First that fails |
|---|---|---|---|---|---|
| 01 | leap year | 2000, 1900, 2024, 2023 | True, False, True, False | no loop: any year | none |
| 02 | coprime | (35, 64), (36, 64) | True, False | (987, 610): True, 8 s | (4181, 2584): alarm after 122 s |
| 03 | Champernowne digit | positions 10, 11, 15, 100 | 1, 0, 2, 5 | no loop: positions 10 to 189 by construction | positions above 189 are wrong by design (three-digit region) |
| 04 | Hanoi moves | n = 3, 10 | 7, 1023 | n = 12: 4095 | n = 13 |
| 05 | digit runs | 1122311, 7777 | 4, 1 | 13 digits (1122334455667): 7 | 15 digits |
| 06 | palindrome number | 12321, 12345 | True, False | 10 digits (1234554321) | 17 digits |
| 07 | Pascal entry | C(5, 2), C(10, 5) | 10, 252 | C(30, 15) = 155117520 | C(34, 17) |
| 08 | Catalan | C(3), C(10) | 5, 16796 | C(16) = 35357670 | C(18) |
| 09 | integer sqrt | 150, 81 | 12, 9 | 1000 (31) | 10000 |
| 10 | largest of a list literal | 5 items | 84 | 5 items (a longer list needs more rows, not a larger bound) | not tried |
| 11 | binary search | table of 8: 34, 144, 10 | 5, 8, 0 | 8 items | not tried |
| 12 | Josephus | (7, 3), (1, 5) | 3, 0 | n = 16 (k = 3): 7 | n = 18 (and 20) |
| 13 | Armstrong (3 digit) | 153, 154 | True, False | 3 digits | not tried |
| 14 | prime factor count | 360, 13, 42 | 6, 1, 3 | 1024 (10 factors), 5040 (8) | 30030 (largest prime 13: d runs to 13), 49152, 720720 |
| 15 | spiral diagonals | 5, 9 | 101, 537 | side 31: 20381 | not tried (side 41 would be the next test) |
| 16 | totient | 36, 10, 7 | 12, 4, 6 | 1001 (720), 360 (96) | not tried |
| 17 | reciprocal cycle | 1/7, 1/3, 1/13 | 6, 1, 6 | 1/17 (16) | 1/19 (18) |
| 18 | self powers | n = 4 | 288 | n = 6: 50069 | n = 7 not tried |
| 19 | Ackermann | A(1,3), A(2,1) | 5, 5 | A(2,3) = 9 | A(3,1) = 13 |
| 20 | happy numbers | 7, 2, 10 | True, False, True | 97 (several steps) | not found |
| 21 | coin sums (1, 2, 5) | 5 | 4 | n = 6: 5 | n = 7 |
| 22 | Goldbach | 10 | 3 (10 = 3 + 7) | 100 (3 + 97) | 200 |

The limit is about 15 loop iterations for flat loops (07, 08, 09, 12 and 17 stop at 15 to 17 iterations),
and the cost grows with each nested call per iteration (02 is a loop inside a loop; 18 and 20 call a
helper per step; 21 and 19 are exponential trees). Hanoi (04), which is non-tail recursion, reaches 12
levels (euler/c02's factorial reaches 14).

## Review of the promoted cases (one or two sentences each, per the Promotion Review Gate)

Every output was read statement by statement: all `want_` lines are plain integers or `'True`/`'False`,
none is NK, no alarm; the statement name agrees with the value in each case; each was also computed in
Python. No pre-existing `checked/` baseline was touched (262 files `einmo promote` re-stamped were
reverted with `git checkout --`), and `einmo_gate_checked` passes. `verified/` untouched.

- `problems/01_leap_year`: 2000 (400 divides) and 2024 (4, not 100) are leap, 1900 (100, not 400) and 2023 are not.
- `problems/02_coprime`: gcd(35, 64) = 1 so True; gcd(36, 64) = 4 so False.
- `problems/03_champernowne_digit`: in 1234567891011121314... position 10 is the 1 of 10, 11 the 0, 15 the 2 of 12, 100 the 5 of 55 (Python: same).
- `problems/04_hanoi_moves`: 2 ** n - 1 for n = 3 and 10: 7 and 1023.
- `problems/05_digit_runs`: 1122311 is 11 22 3 11, four runs; 7777 is one run.
- `problems/06_palindrome_number`: 12321 reversed is itself (True), 12345 reversed is 54321 (False).
- `problems/07_binomial`: C(5, 2) = 10 and C(10, 5) = 252.
- `problems/08_catalan`: 1, 1, 2, 5 gives C(3) = 5, and C(10) = 16796.
- `problems/09_integer_square_root`: 12 * 12 = 144 <= 150 < 169; 9 * 9 = 81 exactly.
- `problems/10_largest_in_table`: of 31, 7, 84, 19, 56 the largest is 84.
- `problems/11_binary_search`: 34 is the 5th and 144 the 8th item of 3 8 13 21 34 55 89 144; 10 is absent so 0 (the sentinel by design, not NK). The two `value = @...` lines in the output are the unselected table rows shown as written.
- `problems/12_josephus`: J(7, 3) = 3 counting from 0 (the classic answer, the 4th person); one person alone survives at 0.
- `problems/13_armstrong_number`: 1 + 125 + 27 = 153 (True); 1 + 125 + 64 = 190 is not 154 (False).
- `problems/14_prime_factor_count`: 360 = 2^3 * 3^2 * 5 is six factors; 13 is one; 42 = 2 * 3 * 7 is three.
- `problems/15_spiral_diagonals`: 5 by 5 is Euler's stated 101; the 9 by 9 value 537 equals Python's sum of the ring corners.
- `problems/16_totient`: phi(36) = 12, phi(10) = 4, phi(7) = 6 (Python counting coprimes: same).
- `problems/17_reciprocal_cycle`: 1/7 = 0.(142857) is 6, 1/3 = 0.(3) is 1, 1/13 = 0.(076923) is 6.
- `problems/18_self_powers`: 1 + 4 + 27 + 256 = 288.
- `problems/19_ackermann`: A(1, 3) = 5 and A(2, 1) = 5.
- `problems/20_happy_number`: 7 and 10 reach 1 (True), 2 reaches 4 (False).
- `problems/21_coin_sums`: 5 as 5, 2+2+1, 2+1+1+1, 1+1+1+1+1 is four ways.
- `problems/22_goldbach`: smallest p with 10 - p prime is p = 3 (3 + 7).

Doubts: none blocking. One caution: `want_0_for_10` in 11 is a sentinel 0 for "not found", not NK; the
name states the value, as the other `want_<value>` names do.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Quotes of the step-cap banner and alarm now read the texts without the step number (FOOP-37 §11, the owner's ruling of 2026-12-29). See `git log` for earlier entries.
