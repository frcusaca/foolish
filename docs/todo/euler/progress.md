# Project Euler in Foolish: progress (2026-12-24)

Programs are in `foolish-ubca2/einmo_suite/input/euler/` (28 einmo cases, `p<NN>_` for Euler problems,
`c<NN>_` for classics). All run with the default stepper limits (`MAX_DEPTH = 100`, `MAX_STEPS = 10_000`;
the alarm the engine prints at either is `ALARM: step budget exhausted`). Measured with the debug CLI on
the FOOP-37 branch head 603d80f2. "Largest" is the largest value tried that finished with the right answer
(checked against Python); "first fails" is the first tried above it. Nothing was tried between the two
unless noted, so the true edge can lie anywhere in between. Every failure below is the step alarm unless
stated. A program shares ONE step budget among all its `want_` statements, so a case with several
statements has a smaller bound than the same call alone.

## Problems

| # | Problem | Case bound | Answer | Largest that works | First that fails (why) |
|---|---|---|---|---|---|
| 1 | multiples of 3 or 5 | below 10 | 23 | n = 13 (below 14): 45 | n = 14 (step alarm, about 14 iterations) |
| 2 | even Fibonacci | up to 100 | 44 | up to 2000: 798 | up to 3000 (step alarm, 17 terms) |
| 3 | largest prime factor | 2639 | 29 | 5005 (13), 2639 (29); 143, 1001 | 13195, 667 = 23 * 29, 1763 = 41 * 43 (trial divisor runs up to 23: step alarm) |
| 4 | largest palindrome product | factors 10..12 | 121 | 10..12 | 10..13 (step alarm, 10 pairs of about 600 steps) |
| 5 | smallest multiple | 1..10 | 2520 | 1..12: 27720 | 1..13: step alarm after 95 s (debug build; the Euclid loop nests) |
| 6 | sum square difference | 1..10 | 2640 | 1..16: 17000 | 1..17 (step alarm) |
| 7 | n-th prime | 6th | 13 | 8th: 19 | 9th (23): step alarm |
| 8 | largest product in a series | 3 digits of 7316717653 | 210 | 15-digit number | 16-digit number (step alarm) |
| 9 | Pythagorean triplet | sum 40 | 2040 | sum 80 (a = 16): 16320 | sum 72 (a = 18): step alarm |
| 10 | summation of primes | up to 20 | 77 | up to 20 | up to 22 (step alarm) |
| 11 | largest product in a grid | not written | | | needs a 2-D grid and four directions: nothing shorter than 20 lines at 16 iterations |
| 12 | triangle number, many divisors | more than 3 | 6 | k = 3: 6 | k = 4 or 5 (28): step alarm (Euler's own k = 5 fails) |
| 13 | large sum | not written | | | needs 50-digit numbers; 64-bit integers only |
| 14 | Collatz chain length | start 13 | 10 terms | start 11: 15 terms | starts 7, 9, 14, 15 (17 to 20 terms: step alarm) |
| 15 | lattice paths | 2 by 2 | 6 | 16 by 16: 601080390 | 17 by 17 (step alarm); 20 by 20 would fit 64 bits (137846528820) |
| 16 | power digit sum | 2 ** 15 | 26 | 2 ** 16: 25 | 2 ** 17 (step alarm) |
| 17 | number letter counts | 1..5 | 19 | 1..9: 36 (table has only 1..9) | not reached; teens, tens, hundreds need more rows |
| 18 | maximum path sum | Euler's 4-row triangle | 23 | 4 rows | 5 rows (31 calls, no memoisation: step alarm) |
| 19 | counting Sundays | the 12 months of 1901 | 2 | one year (12 months); other start days 3, 4 checked: 1, 3 | full century untried: 1200 iterations |
| 20 | factorial digit sum | 10! | 27 | 16!: 63 | 17! (step alarm) |
| 21 | amicable (one step: d(n)) | d(220) | 284 | d(220), d(28) | d(284) (16 trial divisors: step alarm, two iterations past the edge) |
| 22 | names scores | not written | | | needs strings and sorting |
| 23 | non-abundant sums (its test only) | 12, 28, 8 | True, False, False | those three together | the full problem needs 28123 values of d(n) |
| 24 | lexicographic permutations | not written | | | needs removing the i-th element of a list; see ergonomics E7 |
| 25 | first Fibonacci with k digits | 3 digits | index 12 | 4 digits (b < 1000): 17; also b < 2000: 18 | b < 5000 (step alarm) |
| c01 | gcd | gcd(48, 18), (17, 5), (1071, 462) | 6, 1, 21 | those three together | gcd of consecutive Fibonacci numbers 4181, 2584 (17 iterations): no answer within 60 s |
| c02 | factorial (non-tail) | 5!, 0! | 120, 1 | 14! = 87178291200 | 15! (step alarm) |
| c03 | power by squaring | 2 ** 10, 3 ** 10, 7 ** 0 | 1024, 59049, 1 | 2 ** 30 | 2 ** 40: the last squaring overflows i64: formerly a VM panic, now NK `integer overflow` (docs/todo/arithmetic/README.md), see ergonomics E9 |
| c04 | binary digits | 13, 42 | 1101, 101010 | 65535 (16 bits) | 1048575 (20 bits, step alarm) |
| c05 | perfect numbers (linear divisor loop) | 6, 12 | True, False | 6 and 12 together | 28 alone (14 iterations of a costlier loop: step alarm); p21's square-root loop handles 28 |
| c06 | digit sum | 12345, 0, 999999999 | 15, 0, 81 | 16-digit number | 18-digit number (step alarm) |
| c07 | is_prime | 97, 91 | True, False | 211 | 241 (d up to 15: step alarm) |

The recursion limit is about 15 iterations of a loop in every program; it is the step count, not the
nesting depth, that every one of these reports. A loop iteration costs about 600 steps here.

## Review of the promoted cases (one or two sentences each, per the Promotion Review Gate)

Every output is a plain `want_<value> = <integer or 'True/'False>` line, no NK and no alarm, and each value
was computed independently in Python. No pre-existing `checked/` baseline was touched: the existing 234
`checked/` files that `einmo promote` re-stamped were reverted with `git checkout --`, and
`einmo_gate_checked` passes.

- `euler/p01_multiples_of_3_or_5`: sum of the multiples of 3 or 5 below 10 is 3 + 5 + 6 + 9 = 23.
- `euler/p02_even_fibonacci`: even Fibonacci numbers up to 100 are 2, 8, 34, sum 44.
- `euler/p03_largest_prime_factor`: 2639 = 7 * 13 * 29, so 29; the `leftover` row covers the m = 1 end (checked: 8 gives 2, 100 gives 5).
- `euler/p04_largest_palindrome_product`: of the products of two numbers in 10..12 (100, 110, 120, 121, 132, 144) only 121 is a palindrome.
- `euler/p05_smallest_multiple`: lcm(1..10) = 2520, the value Euler states.
- `euler/p06_sum_square_difference`: 55 * 55 - 385 = 2640, the value Euler states.
- `euler/p07_nth_prime`: the 6th prime is 13, the value Euler states.
- `euler/p08_largest_product_in_a_series`: the best 3-digit window of 7316717653 is 7 * 6 * 5 = 210 (Python: same).
- `euler/p09_special_pythagorean_triplet`: 8 + 15 + 17 = 40 and 64 + 225 = 289, product 2040.
- `euler/p10_summation_of_primes`: 2 + 3 + 5 + 7 + 11 + 13 + 17 + 19 = 77.
- `euler/p12_triangle_with_many_divisors`: first triangle number with more than 3 divisors: 6 (1, 2, 3, 6); the perfect-square branch was checked on k = 1 (3) and k = 2 (6).
- `euler/p14_collatz_chain_length`: 13 40 20 10 5 16 8 4 2 1 is 10 terms, Euler's own example.
- `euler/p15_lattice_paths`: C(4, 2) = 6, Euler's own example.
- `euler/p16_power_digit_sum`: 2 ** 15 = 32768 has digit sum 26, Euler's own example.
- `euler/p17_number_letter_counts`: 3 + 3 + 5 + 4 + 4 = 19, Euler's own example.
- `euler/p18_maximum_path_sum`: 3 + 7 + 4 + 9 = 23, Euler's own example (and a bottom-up Python DP agrees).
- `euler/p19_counting_sundays`: 1 Sep 1901 and 1 Dec 1901 are Sundays: 2; the same program started on other weekdays gives 1 and 3 as Python's calendar does.
- `euler/p20_factorial_digit_sum`: 10! = 3628800, digit sum 27, Euler's own example.
- `euler/p21_sum_of_proper_divisors`: d(220) = 284, one half of Euler's amicable pair.
- `euler/p23_abundant_numbers`: 12 is abundant (16 > 12), 28 perfect (28 = 28), 8 deficient (7 < 8): True, False, False.
- `euler/p25_first_fibonacci_with_digits`: F(12) = 144 is the first 3-digit Fibonacci number, Euler's own example.
- `euler/c01_gcd`: gcd(48, 18) = 6, gcd(17, 5) = 1, gcd(1071, 462) = 21.
- `euler/c02_factorial`: 5! = 120 and 0! = 1.
- `euler/c03_power`: 2 ** 10 = 1024, 3 ** 10 = 59049, 7 ** 0 = 1.
- `euler/c04_binary_digits`: 13 is 1101 and 42 is 101010.
- `euler/c05_perfect_numbers`: 6 = 1 + 2 + 3 is perfect (True), 12 has proper-divisor sum 16 (False).
- `euler/c06_digit_sum`: 1 + 2 + 3 + 4 + 5 = 15, 0 gives 0, nine 9s give 81.
- `euler/c07_is_prime`: 97 is prime (True), 91 = 7 * 13 (False).

Doubts: none blocking. A caution on the statement names: `want_true_for_97` and its kin hold 'True or
'False, matching the name; every `want_<number>` equals its number.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Quotes of the step-cap banner and alarm now read the texts without the step number (FOOP-37 §11, the owner's ruling of 2026-12-29). See `git log` for earlier entries.
