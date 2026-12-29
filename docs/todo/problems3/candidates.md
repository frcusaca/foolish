# Third-tier problem sources for Foolish: candidates and ranking (2026-12-29)

Ladders 1 and 2 (`docs/todo/euler/`, `problems/`, `problems2/`) are exhausted for integer-only problems that fit
the default budget (`MAX_STEPS` 10 000 cumulative over a program, `MAX_DEPTH` 100, about 15 to 16 iterations per
flat loop). This is the third tier: new graded sources, found by searching the web, ranked by what a program
needs. "Fits" means a program was written, run, checked against an independent Python version and promoted
(`progress.md`). "ONE addition" names the single small thing missing. "Big power" is listed, not attempted.

## Sources (every URL was opened on 2026-12-29; what was actually read is stated)

| # | Source | URL | What was read |
|---|---|---|---|
| S1 | Advent of Code 2019 day 1, "The Tyranny of the Rocket Equation" | https://adventofcode.com/2019/day/1 | statement and examples (masses 12, 14, 1969, 100756); the puzzle input is a list of integers |
| S2 | Advent of Code 2015 day 1 "Not Quite Lisp", day 2 | https://adventofcode.com/2015/day/1 , /day/2 | day 1 statement read (input is a string of parentheses: strings); day 2 answered HTTP 200, the wrapping-paper rule used is the well-known one and its two examples (58 and 43 paper, 34 and 14 ribbon) were recomputed in Python |
| S3 | Advent of Code 2020 day 1, "Report Repair" | https://adventofcode.com/2020/day/1 | statement and example report (1721 979 366 299 675 1456); input is a list of integers |
| S4 | Advent of Code 2017 day 1, "Inverse Captcha" | https://adventofcode.com/2017/day/1 | statement and four examples; input is a string of digits, usable as one integer if it does not begin with 0 |
| S5 | Advent of Code 2016 day 1, 2018 day 1, 2019 days 2 and 4, 2020 day 2, 2017 day 2 | https://adventofcode.com/2016/day/1 and the same pattern | HTTP 200 only; titles from memory: 2018 d1 (frequency drift) is a list of integers and a running sum, 2019 d2 and 2017 d2 need lists and a computed index, 2019 d4 (password digits) is an integer range, 2016 d1 and 2020 d2 need strings |
| S6 | CSES Problem Set, Introductory Problems | https://cses.fi/problemset/ | the page's list of 24 problem names (Weird Algorithm ... Grid Path Description). The statements of the four used (Trailing Zeros, Coin Piles, Two Knights, Number Spiral) were not opened: the rules in the programs are the standard ones, and each is checked by brute force in Python |
| S7 | Kattis "Hailstone" | https://open.kattis.com/problems/hailstone | statement and both samples read: the sum of the hailstone sequence, n = 5 gives 36, n = 7 gives 288 |
| S8 | Exercism, Python track (the same exercises exist in every track) | https://exercism.org/tracks/python/exercises/triangle , /darts , /sum-of-multiples , /perfect-numbers , /collatz-conjecture , /grains , /difference-of-squares , /nth-prime , /say , /luhn (guessed, not opened) | pages answered HTTP 200; the page text was not read (the exercise rules are from memory, and each is rechecked in Python) |
| S9 | Rosetta Code task pages | https://rosettacode.org/wiki/Digital_root , /Harshad_or_Niven_series , /Smith_numbers , /Sylvester%27s_sequence , /Padovan_sequence , /Jacobsthal_numbers , /Pell%27s_equation , /Motzkin_numbers , /Bell_numbers , /Lucas_numbers , /Sierpinski_triangle , /Farey_sequence , /Primality_by_Wilson%27s_theorem , /Abundant,_deficient_and_perfect_number_classifications , /Amicable_pairs , /Aliquot_sequence_classifications , /Ulam_numbers , /Hailstone_sequence , /Fibonacci_word , /Sum_of_divisors , /Lychrel_numbers , /Stern-Brocot_sequence , /Ludic_numbers , /Lucky_and_even_lucky_numbers , /Munchausen_numbers , /Practical_numbers , /Brazilian_numbers , /Super-d_numbers and about 60 more | all answered HTTP 200. Not found (404, a wrong title guessed, not an absent task): Multiplicative_digital_root (it is a section of `Digital_root`), Evil_numbers, Golomb_sequence, Recamán's_sequence, Refactorable_numbers, Leyland_numbers, Abc_problem. Rosetta Category:Recursion (30 tasks) was read in full |
| S10 | Project Euler archive, problems 61 to 100 | https://projecteuler.net/archives;page=2 | titles 61 to 100 read from the page; problem pages 62, 63, 69 and 92 answered HTTP 200 |
| S11 | Codeforces problemset | https://codeforces.com/problemset/problem/4/A | HTTP 403 (blocks automated readers); not used |

## Ranking

### Fits today (written, 32 programs in `foolish-ubca2/einmo_suite/input/problems3/`, easiest first)

| File | Problem | Source |
|---|---|---|
| 01 | rocket fuel for a module (m / 3 - 2) | S1 |
| 02 | darts score from the squared distance | S8 |
| 03 | triangle kind (equilateral, isosceles, scalene, none) | S8 |
| 04 | coin piles: can both be emptied | S6 |
| 05 | two knights: non-attacking placements on a k by k board | S6 |
| 06 | trailing zeros of n! | S6 |
| 07 | number spiral: value at row y, column x | S6 |
| 08 | wrapping paper and ribbon | S2 |
| 09 | triangular number test | S9 (triangular numbers) |
| 10 | Lucas numbers | S9 |
| 11 | digital root and additive persistence | S9 |
| 12 | Harshad (Niven) numbers | S9 |
| 13 | Sylvester's sequence (to the 64-bit edge) | S9 |
| 14 | Padovan numbers | S9 |
| 15 | Pell and Jacobsthal numbers | S9 |
| 16 | rocket fuel including the fuel's fuel | S1 |
| 17 | abundant, deficient and perfect classification | S9, S8 |
| 18 | odd entries of a Pascal row (Sierpinski triangle) | S9 |
| 19 | primality by Wilson's theorem | S9 |
| 20 | Euler 100 arranged probability, **the real bound** (more than 10 ** 12 discs) | S10 |
| 21 | Euler 71 ordered fractions at small bounds | S10 |
| 22 | Euler 73 counting fractions in a range, by a Farey walk | S10, S9 |
| 23 | Euler 92 square digit chains, single starts | S10 |
| 24 | Euler 63 powerful digit counts, single (n, k) | S10 |
| 25 | Euler 64 odd period square roots (up to sqrt 61, period 11) | S10 |
| 26 | Smith numbers | S9 |
| 27 | sum of multiples | S8 |
| 28 | hailstone sum | S7 |
| 29 | Luhn check | S8 |
| 30 | report repair: partner by value search | S3 |
| 31 | Motzkin numbers | S9 |
| 32 | inverse captcha (circular digit pairs) | S4 |

### Needs ONE small addition

| Problem | Source | The one addition |
|---|---|---|
| AoC 2020 day 1 fully (try every entry), 2018 day 1 (running sum of a list), 2019 day 1 over the whole input | S1, S3, S5 | a fold over a brane, or a value search that reports a miss without being NK (30 had to try the entries by hand: `report~=(2020 - 979)` settles `NK: anchored search found no match`, and a table cannot select on NK) |
| Bell numbers, Stirling-style triangles (Bell triangle), Euler 18-style tables | S9 | a row as a value built in a loop, or a computed index `#(i)` |
| Ulam numbers, Ludic and lucky numbers, Mian-Chowla, Stern-Brocot, Yellowstone | S9 | a growing list as a value (each term depends on all earlier terms) |
| Amicable pairs, aliquot sequences, Euler 21 and 95 in full | S9, S10 | speed (the divisor-sum loop inside the chain loop) and, for chains, a seen-set |
| Euler 69, 70, 72 at small n | S10 | nothing in the language: a totient for every n inside a loop over n; 72 fits as a Farey walk (the length of F(n) minus 2) and was not written, 69 and 70 need the nested loop that costs more than the budget |
| Euler 74 (digit factorial chains), 85 (counting rectangles over all grids), 91 | S10 | a seen-set, or a two-dimensional search that fits only at tiny size |
| Euler 66 (Pell's equation) beyond D = 7 | S10 | speed (not tried: by the continued fraction, D = 13 needs about 10 convergents; 64 shows five steps cost a third of the budget) |

### Needs a big power (listed, not attempted)

| Problem | Source | The power |
|---|---|---|
| AoC 2015 day 1, 2016 day 1, 2020 day 2, Exercism `say`, `raindrops`, `pangram`, Rosetta Fibonacci word, look-and-say strings | S2, S5, S8, S9 | strings |
| AoC 2015 day 1 to 25 with the real puzzle input, 2019 day 2 (Intcode) | S2, S5 | reading the input (IO), lists with a computed index |
| Euler 65 (convergents of e at 100), 80, 97, 99, Rosetta Lychrel numbers, factorials above 20! | S10, S9 | bignums, or floats for 99 |
| Euler 54, 59, 79, 89 (Roman numerals), 96 (Su Doku), 98 | S10 | strings, files, permutation search |
| Rosetta Arithmetic-geometric mean, Newton's roots | S9 | floats (classified only) |
| CSES Weird Algorithm and every task that prints a list | S6 | output of a sequence |

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: First version: sources opened on 2026-12-29 (AoC 2015 to 2020, CSES list, Kattis hailstone, Exercism,
about 85 Rosetta pages by HTTP status, Project Euler 61 to 100), 32 programs ranked under "fits today".
