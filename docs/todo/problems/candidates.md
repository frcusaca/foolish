# Graded problem sources for Foolish (2026-12-24)

Foolish today: 64-bit integers, branes (named statements), searches, lookup tables (`key`/`value` rows),
recursion through calls, the marks and `@`; no IO, no strings, no floats, no bignums, no computed
brane index (`#(i)` fails), and a default budget of `MAX_STEPS` 10 000 and `MAX_DEPTH` 100 (about 15 loop
iterations; see docs/todo/euler/progress.md and docs/todo/async-fvm/measurements-2026-12-18.md).
"Fits" means: integers and a literal are enough. "One addition" names the single small thing missing.
"Big power" is listed and not attempted. Pages were fetched on 2026-12-24; where a page gave only
section titles (H-99, Exercism) the problem names below come from the page's sub-pages or are from
memory of the same collections and are marked (m).

## Sources

| # | Source | URL | What the problems need |
|---|---|---|---|
| S1 | Project Euler archive, 1-25 (done, docs/todo/euler/) and 26+ | https://projecteuler.net/archives | integers mostly; several need bignums, lists or strings; most are sized for a computer, so only the smallest instance fits |
| S2 | H-99: Ninety-Nine Haskell Problems (lists 1-28, arithmetic 31-41, logic 46-50, ...) | https://wiki.haskell.org/H-99:_Ninety-Nine_Haskell_Problems and https://wiki.haskell.org/99_questions/31_to_41 | arithmetic 31-41: integers only. Lists 1-28: need lists as values (a brane can be a literal list, but computed indexing and building a new list are missing). Logic 46-50: booleans, `'True`/`'False` rows |
| S3 | Rosetta Code, category Recursion (30 tasks) | https://rosettacode.org/wiki/Category:Recursion | Ackermann, factorial, Fibonacci, gcd, lcm, Hanoi, binary search, power set, quicksort, merge sort, Sudan function, mutual recursion: integers; several need lists |
| S4 | Exercism, Haskell and Racket tracks (110 and 84 exercises) | https://exercism.org/tracks/haskell/exercises , https://exercism.org/tracks/racket/exercises | the pages list no names without a login; known ones (m): leap, difference-of-squares, sum-of-multiples, collatz-conjecture, perfect-numbers, armstrong-numbers, nth-prime, grains, hamming (strings), pascals-triangle (lists) |
| S5 | Classic algorithms from textbooks, no URL needed (Josephus, Catalan, Pascal entry, isqrt by bisection, Hanoi counts, happy numbers) | n/a | integers only |
| S6 | Advent of Code 2015 days 1-2 style puzzles | https://adventofcode.com/2015 | a literal puzzle input would be a string; the arithmetic part (floor counting, wrapping paper) fits once the input is a list of numbers |

## Ranking: fits Foolish today (written, in `einmo_suite/input/problems/`)

In increasing difficulty (the order of the files). Bound is the instance chosen; progress.md has the
measured edge for each.

| File | Problem | Source |
|---|---|---|
| 01 | leap year | S4 Exercism |
| 02 | coprime (gcd is 1) | S2 H-99 33 |
| 03 | n-th digit of Champernowne's constant (two-digit stretch) | S1 Euler 40 |
| 04 | Hanoi move count | S3, S5 |
| 05 | runs in the digits of a number (run-length) | S2 H-99 10/13 on digits |
| 06 | palindrome number | S3 |
| 07 | Pascal's triangle entry (binomial) | S5, S4 |
| 08 | Catalan numbers | S5 |
| 09 | integer square root by bisection | S5 |
| 10 | largest item of a list literal (as a key/value table) | S2 lists |
| 11 | binary search in a table | S3 |
| 12 | Josephus survivor | S5 |
| 13 | Armstrong numbers (3 digit) | S4 |
| 14 | prime factors with multiplicity, counted | S2 H-99 36 |
| 15 | spiral diagonals | S1 Euler 28 |
| 16 | Euler's totient by prime factors | S2 H-99 34/37 |
| 17 | length of the recurring cycle of 1/d | S1 Euler 26 |
| 18 | self powers, sum of k ** k | S1 Euler 48 |
| 19 | Ackermann at tiny arguments | S3 |
| 20 | happy numbers | S4, S3 |
| 21 | coin sums (ways to pay) | S1 Euler 31 |
| 22 | Goldbach decomposition | S2 H-99 40 |

## Needs ONE small addition

| Problem | Source | The one addition |
|---|---|---|
| Euler 11 (largest product in a grid), 18 and 67 at full size (triangle), 24 (permutation by index) | S1 | a computed index, `#(i)` on a brane, or a fold over a brane (ergonomics.md P5) |
| H-99 1-8, 14-20, 22-28 (last element, k-th element, length, reverse, flatten, duplicate, slice, rotate, remove-at, ...) | S2 | the same computed index, plus a way to build a brane from a loop; tables stand in for reading but not for building |
| Euler 29 (distinct powers), 32 (pandigital products), 35, 36, 49 | S1 | a set / deduplication, or a digit-list value; with only integers they need an idiom per problem |
| Euler 33 (digit cancelling fractions): fits as a test of ONE fraction | S1 | a rational result or two integers returned; fits written as numerator/denominator pair |
| Euler 39 (integer right triangles), 44, 45, 47 | S1 | nothing in the language, only step budget; the smallest instance is done by the p09 shape; with `'mod` and `gcd` as library branes they shrink to about 15 iterations |
| Insertion/merge/quick sort, power set, permutations (S3) | S3 | lists as values built in a loop |
| AoC 2015 day 1 and 2 | S6 | the input as a literal brane of numbers plus a fold |

## Needs a big power (listed, not attempted)

| Problem | Source | The power |
|---|---|---|
| Euler 13 (large sum), 16 (2 ** 1000), 20 (100!), 25 (1000 digits), 48 at full size, 55, 56, 57 | S1 | bignums |
| Euler 22 (names scores), 42 (coded triangle numbers), 59, 17 beyond a table | S1 | strings, and reading a file |
| Euler 26 beyond one denominator: the longest cycle below 1000 | S1 | loops of 1000 x 1000 steps: needs a faster stepper |
| Euler 27 (quadratic primes), 35 (circular primes), 37, 41, 46, 50 | S1 | speed (prime tests of thousands of numbers); no extra feature |
| Euler 40 beyond a stretch (digit 1000000 across 1-digit .. 6-digit regions) | S1 | a loop over regions; fits only as a two-region version |
| Rosetta: FizzBuzz, Sort a list of strings, Y combinator (needs higher-order values), Tree traversal, Maze solving, Dragon/Fractal curves (graphics), Arithmetic evaluation, Parse EBNF | S3 | strings, IO, graphics, trees as values |
| H-99 logic 46-50 truth tables / Gray code / Huffman, trees 54-69, graphs 80+ | S2 | strings for the output; trees as values |
| Exercism: hamming, anagram, word-count, rna-transcription, isogram | S4 | strings |
| Anything with floats (Newton square root, pi digits, Monte Carlo) | S3 | floats |

## Last Updated

**Date**: 2026-12-24
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: First version: sources fetched on 2026-12-24 (Project Euler archive 26-50, Rosetta Recursion
category, H-99 31-41; Exercism lists unavailable without login), ranked by fit.
