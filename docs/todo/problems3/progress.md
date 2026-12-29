# Third-tier problems in Foolish: progress (2026-12-29)

32 programs in `foolish-ubca2/einmo_suite/input/problems3/`, one einmo case each (`problems3/NN_what.foo`), easiest
first, all promoted to `checked/` by the agent (`verified/` untouched; the human's signature is still to come).
Every `want_` value was recomputed by an independent Python re-implementation at the same bound (brute force
where one exists: brute-force reachability for 04, pair enumeration for 05, a simulated spiral for 07, divisor
sums for 17, binomials for 18, `Fraction` enumeration for 21 and 22, the digit-string method for 23 and 24,
state-repeat detection for 25, path counting for 31). Statement names begin with the value, and a script checked
name against value. Sources: candidates.md. Default limits; debug CLI.

## The finds that matter first

- **Defect d1** (`defects/d1_sibling_function_with_nested_calls.foo`): two sibling functions that each use a
  `'cond`-based `min2` twice on the same free names stop the program (`ALARM: Iteration exceeded 9999`) when
  EITHER is called, although only one is called. Wrong behaviour, new, found writing 08. Not comparable with the
  `jia` binary (`/yolo/target/foolish/main/debug/foolish-cli`): it has no calls and gives NK on every program here.
- **Defect d2** (`defects/d2_unquoted_cond_in_function_is_silent.foo`): a function body `r = @{{...}, 'cond}$`
  (inline table, `@` instead of `<<...>>`) never settles and prints no alarm and no NK reason.
- **Euler 100 is solved at its real bound**: `20_arranged_probability` gives 756872327473 blue discs for more
  than 10 ** 12 (the published answer) in 15 iterations. The first full-size Euler problem here.
- **The budget is shared, again**: cases had to be cut to fit: 18 (5 to 3 statements), 25 (5 to 3), 26 (5 to 3),
  27 (5 to 2), 28, 29 (one of four swapped for a cheaper input). See "cut" below.

## Table: bound, answers, edge

"Largest" is the largest instance tried ALONE that gave the right answer; "first fails" the first tried above it
(`ALARM: Iteration exceeded 9999` unless stated). Nothing was tried between the two, so the true edge lies between.
The promoted cases use the smaller sizes, several statements per file.

| # | Problem | Case bounds | Answers | Largest that works | First that fails |
|---|---|---|---|---|---|
| 01 | rocket fuel | m = 12, 14, 1969, 100756 | 2, 2, 654, 33583; sum 34241 | no loop | none |
| 02 | darts | (0,0) (1,0) (3,4) (6,8) (9,9) | 10, 10, 5, 1, 0 | no loop | none |
| 03 | triangle kind | (2,2,2) (3,4,4) (3,4,5) (1,1,3) (1,2,3) | 1, 2, 3, 0, 3 | no loop | none |
| 04 | coin piles | (2,1) (2,2) (3,3) (1,5) (0,0) | True, False, True, False, True | no loop | none |
| 05 | two knights | k = 1 .. 8, 10000 | 0 6 28 96 252 550 1056 1848, 4999999550119992 | k = 10000 | k = 1000000: NK integer overflow (correct) |
| 06 | trailing zeros | 4, 20, 100, 1000, 10 ** 9 | 0, 4, 24, 249, 249999998 | 10 ** 11 (24999999997) | 10 ** 12 (17 divisions by 5: depth) |
| 07 | number spiral | (1,1) (2,3) (4,2) (1,5) (4,5) | 1, 8, 15, 25, 22 | (10 ** 9, 10 ** 9 - 1): 999999999000000002 | none |
| 08 | wrapping paper | 2x3x4, 1x1x10 | 58, 43; 34, 14 | no loop | none (but see d1) |
| 09 | triangular number | 0, 21, 22, 55 | True, True, False, True | 105 (14 subtractions) | 120 (15) |
| 10 | Lucas | k = 0, 1, 7, 10 | 2, 1, 29, 123 | L(16) = 2207 | L(18) |
| 11 | digital root, persistence | 39, 627615 | 3 and 2, 9 and 2 | 15-digit number (root 9) | 18-digit number |
| 12 | Harshad | 18, 19, 21, 1729, 1730 | T, F, T, T, F | 14-digit number | 15-digit number |
| 13 | Sylvester | s(0), s(2), s(4), s(5), s(6) | 2, 7, 1807, 3263443, 10650056950807 | s(6) | s(7): NK integer overflow (correct) |
| 14 | Padovan | k = 0, 3, 8, 11 | 1, 2, 7, 16 | k = 14 (37) | k = 18 |
| 15 | Pell, Jacobsthal | k = 4, 7 and 4, 9 | 12, 169 and 5, 171 | k = 14 (Pell 80782, Jacobsthal 5461) | k = 20 |
| 16 | fuel of fuel | 14, 1969, 100756 | 2, 966, 50346 | 10 ** 8 (49999944) | 10 ** 10 |
| 17 | abundant / deficient / perfect | 6, 8, 12, 18, 28 | 1, 0, 2, 2, 1 | n = 120 | n = 196 |
| 18 | odd entries of a Pascal row | rows 0, 5, 10 | 1, 4, 4 | row 12 alone | row 15 |
| 19 | Wilson primality | 5, 6, 7, 9, 11 | T, F, T, F, T | 16 | 17 |
| 20 | Euler 100 | limit 20, 100, 1000, 10000, 10 ** 12 | 15, 85, 2871, 16731, 756872327473 blue | 10 ** 12, the real bound | none found |
| 21 | Euler 71 | limit 3, 8, 12 | 1, 2, 5 (numerator) | limit 17 | limit 20 |
| 22 | Euler 73 | limit 3, 5, 8, 10, 12 | 0, 1, 3, 4, 7 | limit 16 (12 fractions) | limit 20 |
| 23 | Euler 92 | 44, 85, 99, 7 | 1, 89, 89, 1 | every start below 1000 tried (145, 999) | none (three digits by design) |
| 24 | Euler 63 | (7,5) (8,9) (2,5) (7,8) | T, T, F, F | (9, 15) | (9, 19) |
| 25 | Euler 64 | N = 2, 13, 23 | 1, 5, 4 | N = 61 (period 11) alone | none found |
| 26 | Smith numbers | 22, 4, 21 | T, T, F | 94 | 202 |
| 27 | sum of multiples | (4,6) below 15; (3,5) below 4 | 30, 3 | below 15 (14 steps) alone | below 17 (16 steps); 3 and 4 statements of 10 to 12 steps together |
| 28 | hailstone sum | 1, 5, 7 | 1, 36, 288 | n = 11 (15 terms), 7 (17 terms) | n = 9 (20 terms) |
| 29 | Luhn | 59, 58, 55444285 | T, F, T | 12 digits (234567891234) | 16 digits (the card-number size) |
| 30 | report repair | AoC example | 299, 1721, 514579 | no loop | a miss is NK, see ergonomics E6 |
| 31 | Motzkin | M(1), M(3), M(5), M(7) | 1, 4, 21, 127 | M(16) = 853467 | none found |
| 32 | inverse captcha | 1122, 1111, 1234, 91212129 | 3, 4, 0, 9 | 14 digits | 16 digits |

### Cut to fit the shared budget

18 (rows 7 and 8 removed), 25 (N = 3 and 7 removed: 2, 13, 23 take 10 steps of the loop between them),
26 (27 and 13 removed: three statements fit, a fourth does not), 27 (Exercism's own example, factors 3 and 5 below
20 giving 78, is 20 iterations of a costly step: not tried; the case holds Exercism's second example), 28 (6
replaced by 7 after the budget was measured), 29 (a four-statement version alarmed on the fourth; one 8-digit
check was replaced by a 2-digit one).

## Review of the promoted cases (one or two sentences each, per the Promotion Review Gate)

Every output was read statement by statement. Every `want_` line is a plain integer or `'True`/`'False`; no NK, no
alarm, no unfinished statement in any of the 32 (script check on each OUTPUT section: none of NK, ALARM,
PREMBRIONIC, BRANING, ECONSTANIC present). Names agree with values (script). No pre-existing `checked/` baseline
was touched: the 321 files `einmo promote` re-stamped outside `problems3/` were restored with `git checkout --`,
`git status` outside `problems3/` is empty, `einmo_gate_checked` passes. `verified/` untouched.

- `problems3/01_rocket_fuel`: floor(12/3) - 2 = 2, 14 -> 2, 1969 -> 656 - 2 = 654, 100756 -> 33585 - 2 = 33583 (the puzzle's own numbers); sum 34241.
- `problems3/02_darts`: squared distances 0, 1, 25, 100, 162 against 1, 25, 100 give 10, 10, 5, 1, 0 (the rings include their rim).
- `problems3/03_triangle_kind`: 2,2,2 equilateral (1); 3,4,4 isosceles (2); 3,4,5 scalene (3); 1,1,3 breaks 1 + 1 < 3 (0); 1,2,3 is allowed with equality, scalene (3).
- `problems3/04_coin_piles`: (2,1): 3 divides 3, 2 <= 2, 1 <= 4: yes; (2,2): 4 not a multiple of 3; (3,3) yes; (1,5): 5 > 2 no; (0,0) yes (Python brute force over the moves agrees).
- `problems3/05_two_knights`: 0 6 28 96 252 550 1056 1848 is the CSES sample for k = 1 to 8; k = 10000 equals Python's integer formula and a brute-force count agrees for k <= 8.
- `problems3/06_trailing_zeros`: 20! = 2432902008176640000 ends in 4 zeros, 100! in 24, 1000! in 249 (read off Python's factorial); 10 ** 9 gives 249999998 by Legendre's sum.
- `problems3/07_number_spiral`: the grid in the comment gives 1, 8, 15, 25, 22 at the five cells; a spiral simulated in Python agrees.
- `problems3/08_wrapping_paper`: 2x3x4 has surface 2 * (6 + 12 + 8) = 52 plus the smallest side 6 = 58, and ribbon 2 * (2 + 3) + 24 = 34; 1x1x10 is 42 + 1 = 43 and 4 + 10 = 14 (the puzzle's four examples).
- `problems3/09_triangular_number`: 21 = T6 (True), 22 lies between T6 and T7 (False), 0 and 55 = T10 True.
- `problems3/10_lucas_numbers`: 2 1 3 4 7 11 18 29 47 76 123: L(7) = 29, L(10) = 123.
- `problems3/11_digital_root`: 39 -> 12 -> 3 and 627615 -> 27 -> 9, two additions each (Rosetta's own examples).
- `problems3/12_harshad`: 18/9, 21/3, 1729/19 = 91 divide; 19/10 and 1730/11 do not.
- `problems3/13_sylvester`: 2 3 7 43 1807 3263443 10650056950807; Python builds each term as the product of the earlier ones plus 1, an independent route.
- `problems3/14_padovan`: 1 1 1 2 2 3 4 5 7 9 12 16: index 3 is 2, 8 is 7, 11 is 16.
- `problems3/15_pell_jacobsthal`: Pell 0 1 2 5 12 29 70 169; Jacobsthal 0 1 1 3 5 11 21 43 85 171.
- `problems3/16_rocket_fuel_of_fuel`: 1969: 654 + 216 + 70 + 21 + 5 = 966; 100756: 50346 (the puzzle's numbers); 14: 2.
- `problems3/17_abundant_deficient_perfect`: 6 and 28 are perfect (1), 8 has proper-divisor sum 7 (0), 12 has 16 (2), 18 has 21 (2).
- `problems3/18_sierpinski_row`: row 0 has one odd entry, row 5 (1 5 10 10 5 1) has four, row 10 has four (1, 45, 45, 1).
- `problems3/19_wilson_primality`: 4! = 24 = 4 mod 5, 5! = 120 = 0 mod 6, 6! = 720 = 6 mod 7, 8! mod 9 = 0, 10! mod 11 = 10: T F T F T.
- `problems3/20_arranged_probability`: 15 blue of 21 (15 * 14 / 420 = 1/2), 85 of 120, 2871 of 4060, 16731 of 23661; each also found by an integer-square-root scan, and 10 ** 12 by walking the Pell equation x * x - 2 * y * y = -1 independently; 756872327473 is Project Euler 100's published answer.
- `problems3/21_ordered_fractions`: the left neighbour of 3/7 is 1/3 up to d = 3, 2/5 up to 8, 5/12 up to 12 (Fraction enumeration agrees; the puzzle states 2/5 for 8).
- `problems3/22_farey_between`: between 1/3 and 1/2 there are 0, 1 (2/5), 3 (3/8 2/5 3/7), 4 and 7 reduced fractions for d up to 3, 5, 8, 10, 12 (puzzle: three for 8).
- `problems3/23_square_digit_chains`: 44 -> 32 -> 13 -> 10 -> 1; 85 -> 89; 99 -> 162 -> 41 -> 17 -> 50 -> 25 -> 29 -> 85 -> 89; 7 -> 49 -> 97 -> 130 -> 10 -> 1 (the puzzle's 44 and 85).
- `problems3/24_powerful_digit_counts`: 7 ** 5 = 16807 (5 digits), 8 ** 9 = 134217728 (9), 2 ** 5 = 32 (2), 7 ** 8 = 5764801 (7).
- `problems3/25_odd_period_square_roots`: sqrt 2 has period 1, sqrt 13 period 5, sqrt 23 period 4 (the puzzle's list); Python finds each period by repeat detection.
- `problems3/26_smith_number`: 22 (digits sum to 4; factors 2 and 11 give 2 + 1 + 1 = 4), 4 (4 = 2 + 2), 21 (3 against 10).
- `problems3/27_sum_of_multiples`: multiples of 4 or 6 below 15 are 4, 6, 8, 12 (30); of 3 or 5 below 4 only 3.
- `problems3/28_hailstone_sum`: 1 alone is 1, 5 gives 36 and 7 gives 288 (the Kattis samples).
- `problems3/29_luhn`: 59 totals 10, 58 totals 9, 55444285 is Exercism's valid card; Python's own Luhn agrees on all three (and calls 55444286 invalid).
- `problems3/30_report_repair`: 1721 + 299 = 2020 and 1721 * 299 = 514579 (the puzzle's answer); Python finds that one pair.
- `problems3/31_motzkin_numbers`: 1, 4, 21, 127 for n = 1, 3, 5, 7, equal to a path count of Motzkin paths in Python.
- `problems3/32_inverse_captcha`: 1122 -> 3, 1111 -> 4, 1234 -> 0, 91212129 -> 9 (the puzzle's four examples).

Doubts: none blocking. (1) 20's 10 ** 12 case is the real Euler bound, but the Python check for it is the Pell walk
(a different route from the program's recurrence, same family) plus the published answer. (2) 30 is not a search
over the report, the program writes the two entries to try; Python found that they are the only pair. (3) 27's
Exercism 3 and 5 below 20 example is not run (20 loop steps of a costly step). (4) The single-statement edges
above come from one run each; the exact edge lies between the two numbers.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: First version: 32 third-tier programs written, bounds probed, cases promoted to `checked/`.
