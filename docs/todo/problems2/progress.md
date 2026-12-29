# Next-tier problems in Foolish: progress (2026-12-24)

31 programs in `foolish-ubca2/einmo_suite/input/problems2/`, one einmo case each (`problems2/NN_what.foo`), in
increasing difficulty, all promoted to `checked/` by the agent (`verified/` untouched; the human's signature
is still to come). Every `want_` value was computed again in Python (independent re-implementation, same
bound) and agrees; each statement name `want_<value>_...` begins with the value the program produced.
Sources: candidates.md. Built with `cargo build -p foolish-cli`, run with the debug CLI, default limits.

**Measurement note, new.** `MAX_STEPS` 10 000 is **cumulative over the whole program**, not per statement:
six statements of a 10-iteration loop pass and the seventh alarms. A case that passes alone can therefore fail once a third `want_` is
added: 24, 25, 27, 28 and 30 had to be cut to 2 or 3 statements (or to cheaper inputs). `MAX_DEPTH` 100 is the other wall:
every flat loop stops at 16 iterations whatever its body costs (0, 1 or 4 `'mod` uses per iteration:
16 each). So "largest" below is for ONE statement alone; the cases promoted use 2-5 statements each.

"Largest" is the largest instance tried alone that gave the right answer; "first that fails" the first tried
above it (always `ALARM: step budget exhausted`, shown by the CLI on stderr, the statement left unresolved).
Nothing was tried between the two, so the true edge lies between them. "none" means no failing size was found.

| # | Problem | Case bounds | Answers | Largest that works | First that fails |
|---|---|---|---|---|---|
| 01 | bit count | 29, 0, 255 | 4, 0, 8 | 65535 (16 bits) | 131071 (17 bits) |
| 02 | divisor count | 12, 15, 1 | 6, 4, 1 | 15 | 16 |
| 03 | Fibonacci | F(12), F(0), F(1) | 144, 0, 1 | F(16) = 987 | F(17) |
| 04 | perfect square | 49, 50, 0 | True, False, True | 196 (14 odd steps) | 225 |
| 05 | base conversion | 13 b2, 100 b7, 8 b8 | 1101, 202, 10 | 65535 in base 2 (16 digits) | 131071 |
| 06 | Gray code | 13, 0, 5, 8 | 11, 0, 7, 12 | 32767 (15 bits) | 65535 |
| 07 | digit fifth powers | 4150, 4152, 194979 | True, False, True | 15 digits | 17 digits (16 not tried) |
| 08 | digit factorials | 145, 144, 40585 | True, False, True | 14 digits | 16 digits |
| 09 | derangements | D(6), D(4) | 265, 9 | D(17) | D(18) |
| 10 | Collatz steps | 6, 1, 10 | 8, 0, 6 | 7 (16 steps) | 9 (19 steps), 15 (17 steps) |
| 11 | Zeckendorf | 100, 1, 12 | 1000010100, 1, 10101 | any n to 232 (fixed 10 iterations) | none |
| 12 | digit-cancelling fraction | 49/98, 16/64, 12/24, 13/52 | True, True, False, False | no loop | none |
| 13 | pentagonal test | 92, 48, 1 | True, False, True | P(16) = 376 | P(20) = 590 |
| 14 | Moebius | 30, 12, 1, 6, 7 | -1, 0, 1, 1, -1 | 510510 (7 primes, d to 17) | 9699690 (d to 19) |
| 15 | modular power (mod 10^9+7) | 3^13 mod 7, 5^0, 3^40, 2^100 | 3, 1, 953271190, 976371285 | exponent 10000 (14 bits) | 100000 (17 bits) |
| 16 | modular inverse | 3 mod 7, 17 mod 3120, 1 mod 5 | 5, 2753, 1 | (1597, 987): 15 Euclid steps | (4181, 2584) |
| 17 | right triangles | p = 30, 12, 20 | 1, 1, 0 | p = 40 | p = 48 |
| 18 | combinatoric selections | n = 10 > 100, 6 > 100, 9 > 50 | 5, 0, 4 | n = 14 | none found (n >= 15 not tried) |
| 19 | permuted multiples | 125874, 125875 | True, False | 13 digits | none found |
| 20 | pandigital multiples | 192 x(1,2,3), 9327 x(1,2), 246 x(1,2,3) | True, True, False | 14-digit joined number | 16 digits |
| 21 | Kaprekar numbers | 45, 297, 46 | True, True, False | n = 9999999 (14-digit square) | none found |
| 22 | square root convergents | 8 expansions | 1 | 10 | 12 |
| 23 | look-and-say, one step | 1211, 111221, 1 | 111221, 312211, 11 | 10-digit input | 14-digit input |
| 24 | double-base palindrome | 585, 11, 9 | True, False, True | 32223 (15 bits) | 39993 (16 bits) |
| 25 | circular prime (2 digits) | 13, 19, 17 | True, False, True | every 2-digit prime up to 97 | none |
| 26 | distinct prime factors | 60, 210, 16 | 3, 4, 1 | 2310 | 30030 |
| 27 | partitions | p(4), q(3,3), q(0,3) | 5, 3, 1 | p(5) = 7 alone | p(6) |
| 28 | Stirling numbers (2nd kind) | S(4,2), S(4,3), S(0,0) | 7, 6, 1 | S(5,3) = 25 | S(6,3) |
| 29 | Goldbach's other conjecture | 35, 21, 9 | 2, 3, 1 | 77 | 105 |
| 30 | Kaprekar's routine | 352, 495 | 4, 0 | 352 (4 steps), 102 (5 steps) | 100 (6 steps) |
| 31 | Euler 47, tiny | (want, len) = (2, 1) from 2, (1, 2) from 2, (2, 1) from 7 | 6, 2, 10 | those | (3, 1) = 30 and (2, 2) = 14 |

At 16 flat iterations the wall is depth, not steps; the exponential recursions (27, 28) and the nested loops
(16, 26, 29, 31) fail at smaller sizes.

## Review of the promoted cases (one or two sentences each, per the Promotion Review Gate)

Every output was read statement by statement. All `want_` lines are plain integers or `'True`/`'False`; no NK, no
alarm, in any of the 31; every statement name agrees with its value (checked by a script against the
statement text and again by eye); every value was recomputed in Python. The unselected table rows that the
printer shows as written (`value =$ {...} go`) are rows not taken, not results. No pre-existing `checked/`
baseline was touched (318 files re-stamped by `einmo promote` were restored with `git checkout --`;
`git status` outside `problems2/` was empty), and `einmo_gate_checked` passes. `verified/` untouched.

- `problems2/01_bit_count`: 29 = 11101 has four 1 bits, 0 has none, 255 has eight.
- `problems2/02_divisor_count`: 12 has 1, 2, 3, 4, 6, 12 (six), 15 has 1, 3, 5, 15 (four), 1 has one.
- `problems2/03_fibonacci`: F(12) = 144, F(0) = 0, F(1) = 1 from the pair (0, 1).
- `problems2/04_perfect_square`: 49 = 1+3+...+13 lands on 0 (True), 50 goes below 0 (False), 0 is a square (True).
- `problems2/05_binary_digits`: 13 is 1101, 100 is 2*49 + 0*7 + 2 = 202, 8 in base 8 is 10 (Python: same).
- `problems2/06_gray_code`: n xor n/2 for 13, 0, 5, 8 is 11, 0, 7, 12 (Python `n ^ (n >> 1)`: same).
- `problems2/07_digit_fifth_powers`: 4150 = 4^5+1+5^5+0 is a fifth-power number and 4152 is not (4151 is one: it is on Euler's list, so the false case is 4152); 194979 is the largest, as Euler states.
- `problems2/08_digit_factorials`: 145 = 1!+4!+5! and 40585 = 4!+0!+5!+8!+5! (the two known, True); 144 is not.
- `problems2/09_derangements`: 1, 0, 1, 2, 9, 44, 265: D(4) = 9, D(6) = 265 (the first draft multiplied by i instead of i-1 and gave 1332; caught by Python).
- `problems2/10_collatz_steps`: 6 takes eight steps (the sequence in the comment), 1 takes none, 10 takes six (10 5 16 8 4 2 1).
- `problems2/11_zeckendorf`: 100 = 89+8+3 is 1000010100 over 89 .. 1; 1 is 1; 12 = 8+3+1 is 010101 over 13 .. 1, printed 10101.
- `problems2/12_digit_cancelling`: 49/98 and 16/64 cancel to 4/8 and 1/4 correctly; 12/24 and 13/52 do not (13/52: the digit 3 is not shared).
- `problems2/13_pentagonal_pair`: 92 = P(8) is pentagonal (True), 48 is not (P(6) = 51 passes it), 1 = P(1); this is Euler 44's own example (22 + 70 = 92 but 70 - 22 = 48).
- `problems2/14_mobius`: mu(30) = -1 (three primes), mu(12) = 0 (4 divides it), mu(1) = 1, mu(6) = 1 (two primes), mu(7) = -1.
- `problems2/15_modular_power`: 3^13 mod 7 = 3, anything^0 = 1, and 3^40 and 2^100 mod 10^9+7 equal Python's `pow(b, e, m)`; the unreduced 3^40 is NK (integer overflow), so the answer exists only because of the reduction.
- `problems2/16_modular_inverse`: 3*5 = 15 = 1 mod 7; 17*2753 = 46801 = 15*3120 + 1; 1 is its own inverse (Python `pow(a, -1, m)`: same).
- `problems2/17_right_triangles`: p = 30 has (5, 12, 13) only, p = 12 has (3, 4, 5) only, p = 20 has none (Python brute force: 1, 1, 0).
- `problems2/18_binomial_selections`: C(10, r) exceeds 100 for r = 3 .. 7 (five), C(6, r) never exceeds 100 (max 20), C(9, r) exceeds 50 for r = 3 .. 6 (four).
- `problems2/19_permuted_multiples`: 125874 and 251748 use the same digits (True, Euler's own observation), 125875 and 251750 do not.
- `problems2/20_pandigital_multiples`: 192384576 and 932718654 are pandigital 1..9, 246492738 repeats digits (False); the mask 1022 test is explained in the program.
- `problems2/21_kaprekar_number`: 45 (20 + 25), 297 (88 + 209) are Kaprekar, 46 is not (Python list of Kaprekar numbers below 1000: 9, 45, 55, 99, 297, 703, 999).
- `problems2/22_square_root_convergents`: among the first eight convergents only 1393/985 has a longer numerator: 1 (Python: same; Euler's first example also says the eighth).
- `problems2/23_look_and_say`: 1211 reads 111221, 111221 reads 312211, 1 reads 11 (the standard sequence).
- `problems2/24_double_base_palindrome`: 585 is 1001001001 in binary and 585 (True), 9 is 1001 (True), 11 is 1011 (False).
- `problems2/25_circular_prime`: 13 -> 31 and 17 -> 71 are prime (True), 19 -> 91 = 7 * 13 (False).
- `problems2/26_distinct_prime_factors`: 60 has 2, 3, 5; 210 has 2, 3, 5, 7; 16 has only 2 (the first draft gave 2 for 16: the leftover 2 was counted twice, fixed and kept as the third case).
- `problems2/27_partitions`: p(4) = 5, q(3, 3) = 3 (3, 21, 111), q(0, 3) = 1 (the empty sum).
- `problems2/28_stirling_numbers`: S(4, 2) = 7, S(4, 3) = 6, S(0, 0) = 1 (the recurrence's base).
- `problems2/29_goldbach_other`: 35 = 17 + 2*9 = 3 + 2*16 (two; 33 and 27 are not prime), 21 = 19 + 2, 13 + 8, 3 + 18 (three), 9 = 7 + 2 (one; 9 - 8 = 1 is not prime).
- `problems2/30_kaprekar_routine`: 352 -> 297 -> 693 -> 594 -> 495 is four steps, 495 is a fixed point (zero steps).
- `problems2/31_consecutive_distinct_primes`: the first number with exactly two distinct primes is 6 = 2*3, with one prime and a run of 2 it is 2 (2, 3), from 7 the first with two primes is 10 (7, 8 = 2^3, 9 = 3^2 have one).

Doubts: none blocking. (1) `want_1_for_9` in 29 and `want_1_for_0` in 27 are small instances, chosen for the
budget, not problems in their own right. (2) 12 has no loop and tests one fraction at a time: the full Euler
33 answer (four fractions, 100) is not computed. (3) 15's answers for 3^40 and 2^100 were produced by the
evaluator and checked against Python's `pow`, not derived by hand.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Quotes of the step-cap banner and alarm now read the texts without the step number (FOOP-37 §11, the owner's ruling of 2026-12-29). See `git log` for earlier entries.
