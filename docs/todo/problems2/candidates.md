# Next-tier problems for Foolish: candidates and ranking (2026-12-24)

Tier 1 (docs/todo/euler/, docs/todo/problems/) is done. This is the next tier: harder problems that still
need only 64-bit integers, branes, tables, calls and the marks, in the default budget (`MAX_STEPS` 10 000,
cumulative over the whole program; `MAX_DEPTH` 100, which stops a flat loop after 16 iterations). "Fits"
means a program was written, run, checked against Python and promoted (progress.md). "One addition" names
the single small thing missing. "Big power" is listed, not attempted.

## Sources (fetched or confirmed on 2026-12-24)

| # | Source | URL | What was confirmed |
|---|---|---|---|
| S1 | Project Euler archive, problems 26-50 | https://projecteuler.net/archives;page=1 | titles of 26-50 (26 Reciprocal Cycles ... 50 Consecutive Prime Sum), read from the page |
| S2 | Project Euler archive, problems 51-100 | https://projecteuler.net/archives;page=2 | 51 Prime Digit Replacements, 52 Permuted Multiples, 53 Combinatoric Selections, 54 Poker Hands, 55 Lychrel Numbers, 56 Powerful Digit Sum, 57 Square Root Convergents, 58 Spiral Primes, 59 XOR Decryption, 60 Prime Pair Sets |
| S3 | Rosetta Code task pages (each answered HTTP 200) | https://rosettacode.org/wiki/Zeckendorf_number_representation , /wiki/Gray_code , /wiki/Kaprekar_numbers , /wiki/Modular_exponentiation , /wiki/Partition_function_P , /wiki/N-queens_problem , /wiki/M%C3%B6bius_function , /wiki/Look-and-say_sequence , /wiki/Stirling_numbers_of_the_first_kind , /wiki/Collatz_conjecture | the task exists. Not found (HTTP 404 on the guessed title): `Extended_Euclidean_algorithm`, `Derangements` (both are standard algorithms; the programs follow the textbook recurrences instead) |
| S4 | Textbook recurrences, no URL | n/a | derangements D(n) = (n-1)(D(n-1)+D(n-2)), Stirling numbers of the second kind S(n,k) = k S(n-1,k) + S(n-1,k-1), partitions q(n,m) = q(n,m-1) + q(n-m,m), extended Euclid |

The Rosetta category listing page was truncated at "C", so the 404s above say only that my guessed titles do
not exist, not that the tasks are absent under another name.

## Ranking

### Fits today (written, 31 programs in `foolish-ubca2/einmo_suite/input/problems2/`)

In increasing difficulty (the file order). Source column: Euler number, or the classic exercise.

| File | Problem | Source |
|---|---|---|
| 01 | bit count of n | classic (S3 Gray/bit tasks) |
| 02 | number of divisors | classic, Euler 12's building block |
| 03 | Fibonacci by an iterated pair | classic |
| 04 | perfect square by subtracting odd numbers | classic |
| 05 | base conversion (digits as a decimal number) | classic |
| 06 | reflected Gray code of n | S3 |
| 07 | digit fifth powers (the test of Euler 30) | S1 Euler 30 |
| 08 | digit factorials (the test of Euler 34) | S1 Euler 34 |
| 09 | derangements D(n) | S4 |
| 10 | Collatz steps | S3 |
| 11 | Zeckendorf representation | S3 |
| 12 | digit-cancelling fraction test | S1 Euler 33 |
| 13 | pentagonal numbers, the sum/difference pair test | S1 Euler 44 |
| 14 | Moebius function | S3 |
| 15 | modular exponentiation with reduction at every step (64-bit care) | S3 |
| 16 | modular inverse by extended Euclid | S4 |
| 17 | integer right triangles with a given perimeter | S1 Euler 39 |
| 18 | combinatoric selections over a bound (running binomial) | S1 Euler 53 |
| 19 | permuted multiples: digit fingerprint of x and 2x | S1 Euler 52 |
| 20 | pandigital multiples (the check, with a bit mask) | S1 Euler 38 |
| 21 | Kaprekar numbers | S3 |
| 22 | square root convergents, digit lengths | S2 Euler 57 |
| 23 | look-and-say, one step | S3 |
| 24 | double-base palindromes | S1 Euler 36 |
| 25 | circular primes (two digits) | S1 Euler 35 |
| 26 | distinct prime factors | S1 Euler 47's building block |
| 27 | integer partitions | S3, S4 |
| 28 | Stirling numbers of the second kind | S3, S4 |
| 29 | Goldbach's other conjecture: count the ways | S1 Euler 46 |
| 30 | Kaprekar's routine on three digits | S3 |
| 31 | Euler 47 with tiny parameters (run of `len` numbers with `want` primes) | S1 Euler 47 |

Not every problem is solved at its stated size: only the property test or a toy instance fits. Each file says
which; progress.md gives the measured edge.

### Needs ONE small addition

| Problem | Source | The one addition |
|---|---|---|
| Euler 33 in full (all four fractions), 47 with run 4, 35 with 3-6 digit rotations, 46 in full (5777), 52 in full (142857), 49 | S1 | nothing in the language: speed. The tests are written (12, 26/31, 25, 29, 19); the search over 10^3 to 10^6 candidates is not reachable (see "Big power: speed") |
| n-queens at n = 4 (2 solutions) and 5 (10), Gray-code inverse, bit-set puzzles | S3 | bitwise and/or/xor/shift, or a computed index into a brane for the board. Without them the board is a nest of tables |
| Euler 29 (distinct powers), 32 (pandigital products), 49 | S1 | a set or a sort. Counting distinct values needs an idiom per problem |
| Collatz record below N, longest chain | S3 | not a missing feature: a loop over starts with a loop inside it; the depth limit allows 16 outer x inner steps, so only N below 8 |
| Knapsack, longest common subsequence at tiny sizes | S3 | computed index `#(i)` (tables as lists); as fixed tables they fit and read badly |
| Boolean `and`/`or` in a table key | all conjunctions | a library brane `'and`/`'or` (ergonomics.md E2). `{'True, 'True, 'eq}$` is NK (`comparison: non-integer operand`), pinned in program 21's first draft |

### Needs a big power (listed, not attempted)

| Problem | Source | The power |
|---|---|---|
| Euler 48 at full size, 55 Lychrel, 56 powerful digit sum, 57 in full (1000 expansions), 53 in full (C(100,50) overflows) | S1, S2 | bignums (64-bit integers overflow to NK: checked `3 * ... * 3` (40 factors) is `NK: integer overflow`) |
| Euler 54 poker hands, 59 XOR decryption, 42 | S2, S1 | strings and reading a file |
| Euler 27, 35 full, 37, 41, 50, 51, 58, 60 | S1, S2 | speed: prime tests for thousands of numbers; nothing in the language is missing |
| Euler 26 beyond one denominator, 31 at full size | S1 | speed (depth limit 16 per flat loop) |
| Euler 38, 43, 49 as searches | S1 | permutations or digit lists as values |
| Rosetta: N-queens at 8, sudoku, sort tasks | S3 | lists as values |

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: First version: Project Euler archive pages for 26-60 fetched; Rosetta task pages checked by
HTTP status; 31 programs ranked in "fits today".
