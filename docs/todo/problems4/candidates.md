# Fourth-tier problem sources for Foolish: candidates and ranking (2026-12-29)

Ladders 1 to 3 (`docs/todo/euler/`, `problems/`, `problems2/`, `problems3/`) are exhausted for the programs that fit
the default budget (`MAX_STEPS` 10 000 over a program, `MAX_DEPTH` 100: about 15 to 16 iterations of a loop). This tier
mines `problems3/candidates.md`'s "needs ONE small addition" list and new graded sources. The finding that opens it:
**most of that list needed no addition**. Two workarounds, both ordinary Foolish, carry about half the programs:

* **W1, a list that grows or is mutated is a table extended by concatenation.** `mem = (mem {key = a; value = v})` appends a
  row; a read `@mem?key=(a)&#1` searches BACKWARD, so the newest row for `a` wins. A write is an append, an old value is shadowed.
* **W2, a miss that is not NK is a default row in front.** `@({key = x; value = 0} table)?key=(x)&#1` is the row for `x`,
  or 0 when there is none (the default row matches every `x`, and the backward search reaches it only when no later row did).
  This is what the "needs a found-or-not test" items (Ulam, Van Eck, AoC 2020 day 1 in full) were missing.

Classification: **fits** = written, run, checked against an independent Python version, promoted (`progress.md`).
**one addition** = the single small thing missing. **big power** = listed, not attempted.

## Sources (every URL was opened with an HTTP request on 2026-12-29; what was actually read is stated)

| # | Source | URL | Status and what was read |
|---|---|---|---|
| S1 | Rosetta Code, "Perfect totient numbers" | https://rosettacode.org/wiki/Perfect_totient_numbers | 200; task and the first 20 terms read (3 9 15 27 39 81 111 183 243 255 ...), each term recomputed in Python (up to 99) |
| S2 | Rosetta Code, "Stern-Brocot sequence" | https://rosettacode.org/wiki/Stern-Brocot_sequence | 200; task, first 15 terms and first indices read (100 first appears at 1179); reproduced in Python |
| S3 | Rosetta Code, "Van Eck sequence", "Kolakoski sequence", "Hofstadter Q sequence", "Ulam numbers", "Ludic numbers", "Practical numbers", "Weird numbers", "Abundant odd numbers", "Aliquot sequence classifications", "Fibonacci word", "Sum of a series", "N-queens problem", "Subset sum problem", "Longest increasing subsequence", "Levenshtein distance", "Egyptian fractions", "Gray code", "Josephus problem", "Towers of Hanoi", "Bell numbers", "Hofstadter Figure-Figure sequences", "Tau number" | https://rosettacode.org/wiki/Van_Eck_sequence , /Kolakoski_sequence , /Hofstadter_Q_sequence , /Ulam_numbers , /Ludic_numbers , /Practical_numbers , /Weird_numbers , /Abundant_odd_numbers , /Aliquot_sequence_classifications , /Fibonacci_word , /Sum_of_a_series , /N-queens_problem , /Subset_sum_problem , /Longest_increasing_subsequence , /Levenshtein_distance , /Egyptian_fractions , /Gray_code , /Josephus_problem , /Towers_of_Hanoi , /Bell_numbers , /Hofstadter_Figure-Figure_sequences , /Tau_number | all 200 (HTTP status only, the task definitions are from memory and every number was recomputed in Python). 404 (a wrong title, not an absent task): Gijswijt%27s_sequence and Gijswijt_sequence, Refactorable_numbers (the task is "Tau_number"), Sociable_numbers |
| S4 | Advent of Code 2020 day 15, "Rambunctious Recitation" | https://adventofcode.com/2020/day/15 | 200; rule and the table of 2020th numbers (0,3,6 gives 436; 1,3,2 gives 1) read |
| S5 | Advent of Code 2019 day 1, day 2, day 4; 2018 day 1, day 2; 2017 day 5; 2020 day 1, day 9, day 10 | https://adventofcode.com/2019/day/2 , /2019/day/4 , /2018/day/1 , /2017/day/5 , /2020/day/10 , /2020/day/9 and the same pattern | all 200; titles and the small examples are from memory (checked by running the rule in Python); the real puzzle inputs are per-user and are NOT used |
| S6 | OEIS A033950 (refactorable numbers) | https://oeis.org/A033950 | 200; the list 1 2 8 9 12 18 24 36 40 56 ... reproduced in Python |
| S7 | Project Euler problems 69, 72, 74, 77, 81 (and 85, 87, 93, 97) | https://projecteuler.net/problem=81 and the same pattern; https://projecteuler.net/archives | **403** to an automated reader, this session. The statements and examples used are from memory (the same five are in the ladder-3 archive page read on the same day) and every example value was recomputed in Python |

## Ranking

### Fits today (written: 33 programs in `foolish-ubca2/einmo_suite/input/problems4/`, easiest first)

| File | Problem | Source | Notes |
|---|---|---|---|
| 01 | sum of a series (integer: sum of cubes) | S3 | |
| 02 | Fibonacci word, lengths and zero counts | S3 | no strings, counts only |
| 03 | Stern-Brocot sequence by index (fusc), index 1179 | S2 | closed loop on bits, no list |
| 04 | Towers of Hanoi: which disk moves at move k | S3 | |
| 05 | Josephus with every second removed | S3 | |
| 06 | Gray code rank (inverse) | S3 | |
| 07 | perfect totient numbers | S1 | phi nested inside a chain loop |
| 08 | AoC 2020 day 15, the memory game | S4 | **W1 + W2** |
| 09 | Van Eck sequence | S3 | **W1 + W2**, ~17 terms |
| 10 | Hofstadter Q sequence | S3 | **W1**, exact hits only |
| 11 | Ulam numbers: representation count of a candidate | S3 | **W2** |
| 12 | practical numbers by Stewart's theorem | S3 | reaches 5040 |
| 13 | refactorable (tau) numbers | S3, S6 | |
| 14 | aliquot sequences: steps to 0, or back to the start | S3 | two statements |
| 15 | AoC 2019 day 1 over the WHOLE input | S5 | list = table keyed by place |
| 16 | AoC 2020 day 1 report repair, trying every entry | S5 | **W2** (problems3/30 had to be told the partner) |
| 17 | AoC 2020 day 10 part 1, jolt differences | S5 | |
| 18 | AoC 2020 day 10 part 2, arrangements | S5 | window of three (joltage, ways) pairs |
| 19 | AoC 2018 day 1 part 2, first frequency reached twice | S5 | **W1 + W2** |
| 20 | AoC 2019 day 2, Intcode add/multiply | S5 | **W1**, 14 instructions |
| 21 | AoC 2019 day 4, secure container check | S5 | |
| 22 | Euler 74, digit factorial chains | S7 | a WINDOW of 3 instead of a seen-set |
| 23 | Euler 81, minimal path sum | S7 | 2 by 3 only |
| 24 | Euler 77, prime summations | S7 | n up to 8 |
| 25 | N-queens: is this placement a solution | S3 | 8 queens checked; **W1 + W2** |
| 26 | subset-sum count | S3 | six items |
| 27 | longest increasing subsequence, length | S3 | six items, depends on the data |
| 28 | edit distance on integer lists | S3 | prefixes of length 2 only |
| 29 | Kolakoski sequence term | S3 | **W1**, ~20 terms |
| 30 | Euler 72, counting fractions | S7 | N up to 10 |
| 31 | Euler 69, totient maximum | S7 | N up to 9 |
| 32 | AoC 2017 day 5, twisty trampolines, both parts | S5 | **W1**, a MUTATED list |
| 33 | Egyptian fractions, greedy | S3 | denominators past 10 ** 12 |

### Needs ONE small addition (tried; the probe programs are in `docs/todo/problems4/limits/`)

| Problem | Source | The one addition |
|---|---|---|
| N-queens COUNT (n = 4: 2, 5: 10, 6: 4) | S3 | speed: the backtracking search alarms at n = 3 (`limits/n_queens_count.foo`: n = 1 and 2 answer 1 and 0) |
| Weird numbers (70 is the first) | S3 | speed: the subset search over 7 divisors alarms (`limits/weird_70_subset_sum.foo`); the same search over 6 items is 26 |
| Amicable pairs (220, 284), aliquot cycles | S3 | speed: d(284) takes 16 trial divisors (euler/p21); 14 shows a perfect number and a terminating chain only |
| Abundant odd numbers (945 first) | S3 | speed: sigma(945) is a 31-step loop |
| Euler 81 at 3 by 3 and above, Euler 77 at n = 10, Euler 69/70 at N = 10 | S7 | speed, or a memo (recursion without memo revisits cells) |
| Van Eck / memory game past about 19 turns | S3, S4 | the depth wall: 19 iterations; the AoC answer is turn 2020 |
| Ludic numbers, lucky numbers | S3 | a sieve that REMOVES items from a list in a loop: the table of survivors would be rebuilt every pass (not tried: too large for the budget) |

### Needs a big power (listed, not attempted)

| Problem | Source | The power |
|---|---|---|
| Gijswijt's sequence | S3 (title not found on Rosetta) | the longest repeated block at the end of a growing list (a nested loop over the list) |
| Fibonacci word as a string, look-and-say strings, AoC 2018 day 2, 2020 day 5 | S3, S5 | strings |
| Bell numbers with the Bell triangle, Hofstadter Figure-Figure | S3 | rows built in a loop (W1 gives the table but the nested loops exceed the budget) |
| AoC 2020 day 15 and day 9 at the real input size | S4, S5 | the 2020th turn is 2020 iterations: the depth wall, not a missing feature |
| Project Euler 97 / 99 (powers, bignums), 87, 93 | S7 | bignums, or sets of sums |

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: First version: sources opened on 2026-12-29, 33 programs ranked "fits today", two workarounds (W1 table
extended by concatenation, W2 default row in front) that answer most of ladder 3's "needs one addition" list.
