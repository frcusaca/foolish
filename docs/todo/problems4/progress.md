# Fourth-tier problems in Foolish: progress (2026-12-29)

33 programs in `foolish-ubca2/einmo_suite/input/problems4/`, one einmo case each (`problems4/NN_what.foo`), easiest
first, promoted to `checked/` by the agent (`verified/` untouched; the human's signature is still to come). Every
`want_` value was recomputed by an independent Python re-implementation at the same bound (a brute force wherever one
exists: a Hanoi simulation for 04, a Josephus simulation for 05, permutation enumeration for 25 (92 solutions at n = 8
as a sanity check of the checker), subset enumeration for 26, `Fraction` greedy for 33). A script (`check.py`, kept in
the session scratch, not the repo) ran every case, compared each `want_` line with the Python value, and compared each
statement NAME with its value. Sources: `candidates.md`. Default limits; debug CLI.

## The finds that matter first

* **Two defects, both OLD** (the same behaviour on the earlier work-branch commit `c77b213b`, built in a temporary clone
  and deleted): `defects/d1_call_supplied_name_in_nested_key_search_is_nk.foo` is a **wrong value**: a search on a name
  supplied by the CALL, written inside the KEY argument of another search in a table row at program level, settles
  `NK: anchored index found no match` instead of waiting for the call (the same search in the function body works).
  `defects/d2_outer_name_beats_call_supplied_name_in_nested_key_search.foo` is the same shape when the program ALSO
  defines the name: the outer one is read and the call's argument is ignored, **silently** (0 where a reader expects 1).
  **d1 was repaired 2026-12-30** (`docs/todo/key-nk/README.md`; case `foop/37/z01_...`); d2 stands, for the owner to rule.
  d2 follows the rule that free names bind where the statement is written, so it is for the owner to rule; d1 is not
  explained by that rule (nothing is defined outside). Found writing 27; the workaround is to read the name once in the
  function body (`cur = @a~key=(i)&#1`).
* **A trap, not a defect**: a recursive function written as an inline brane statement (`inner = {del = ({...} ed)$ ...}`)
  is expanded eagerly at its definition and exhausts the budget with every statement PREMBRIONIC, even a statement that
  never reaches it. Quote it: `inner = <<{...}>>` (28). Same family as problems3 E10.
* **Two workarounds turned "needs one addition" into "fits"** (candidates.md W1, W2): a mutated or growing list is a table
  extended by concatenation and read backward; a miss that is not NK is a default row in front. They carry 08 09 10 11 16
  19 20 25 29 32 (ten programs) and remove, for these sizes, ergonomics items E6 of problems2 and problems3.
* **The wall is depth, again**: about 15 to 19 iterations of any loop, whatever its body; recursion without memo (23, 24,
  26, 27, 28) stops sooner. Nothing was raised.
* **A loud, correct limit with a hidden cause**: 33 for 5 / 121 passes 64 bits and the statement settles `NK: anchored index
  found no match`, not `integer overflow` (the overflow is inside the key of the loop's table).

## Table: bound, answers, edge

"Largest" is the largest instance tried ALONE that gave the right answer; "first fails" the first tried above it
(`ALARM: step budget exhausted`). Nothing was tried between the two, so the true edge lies between. The promoted cases
use smaller sizes, several statements per file, because the budget is shared by the whole program.

| # | Problem | Case bounds | Answers | Largest that works | First that fails |
|---|---|---|---|---|---|
| 01 | sum of cubes | n = 10, 12, 1 | 3025, 6084, 1 | n = 16 (18496) | n = 18 |
| 02 | Fibonacci word | S6, S15 | length 8, 610; zeros 5, 377 | S18 (2584) | S20 |
| 03 | Stern-Brocot (fusc) | 1, 7, 11, 15, 1179 | 1, 3, 5, 4, 100 | n = 8191, 13 bits (13) | n = 16383, 14 bits |
| 04 | Hanoi disk at move k | 1, 6, 8, 12, 1000, 1024 | 1, 2, 4, 3, 4, 11 | k = 16384 (15) | k = 65536 |
| 05 | Josephus, every second | 1, 5, 41, 1024, 2047 | 1, 3, 19, 1, 2047 | n = 100000 (68929) | n = 10 ** 6 |
| 06 | Gray code rank | 11, 7, 12, 0 | 13, 5, 8, 0 | g = 33000, place 32768 (65359) | place 65536 |
| 07 | perfect totient | 15, 10, 9 | sums 15, 7, 9 | 81 alone (81) | 111 alone |
| 08 | memory game, start 0 3 6 | turns 4, 6, 7, 9 | 0, 3, 1, 4 | turn 19 (0) | turn 20 |
| 09 | Van Eck | terms 3, 5, 10 | 1, 2, 6 | term 17 (4) | term 18 |
| 10 | Hofstadter Q | 6, 10, 12 | 4, 6, 8 | Q(18) = 11 alone | Q(19) |
| 11 | Ulam step | k = 26, 12, 5 | 1, 2, 2 representations | k = 32 (0) | k = 36 |
| 12 | practical numbers | 12, 10, 20, 15, 28 | 1, 0, 1, 0, 1 | 5040 (1); 840, 94, 142, 254 too | 65536 and 720720 |
| 13 | refactorable | 12, 10, 18, 36 | T, F, T, T | 96 alone (T), 120 alone (F) | 180 |
| 14 | aliquot steps | 12, 6 | 7, -1 | 12 and 6 together; 28 alone (-1), 8 alone (3) | 25 (never returns to its start) |
| 15 | AoC 2019 d1, whole input | 4 masses, 2, third | 34241, 4, 654 | 16 masses | 18 masses |
| 16 | AoC 2020 d1, every entry | from places 1, 2, 5 | 514579, 514579, 0 | 6 entries (all tried) | not probed |
| 17 | AoC 2020 d10 part 1 | 11 adapters, first 4 | 35, 6 | 16 adapters | 17 |
| 18 | AoC 2020 d10 part 2 | 11 adapters, first 3 | 8, 1 | 14 adapters (3136) | 15 |
| 19 | AoC 2018 d1 part 2 | three example lists | 2, 14, 10 | 15 steps to the repeat | 18 steps |
| 20 | AoC 2019 d2 Intcode | three examples | 3500, 2, 30 | 14 instructions | 16 |
| 21 | AoC 2019 d4 check | 111111, 223450, 123789 | 1, 0, 0 | 12 digits (123456789012) | not probed |
| 22 | Euler 74 chains | 145, 169, 871 | 1, 3, 2 terms | 69 (5 terms) alone | three statements incl. 69 |
| 23 | Euler 81 minimal path | 2 by 3, 1 by 2 | 770, 804 | 2 by 3 (one statement) | 3 by 3 (1516) |
| 24 | Euler 77 prime sums | 5, 7 | 2, 3 | n = 8 (3) | n = 9; n = 10 (Euler's 5) |
| 25 | n-queens placement check | 8 queens, 4 on a diagonal | 1, 0 | 8 queens | not probed (9 rows tried with an invalid sample) |
| 26 | subset-sum count | 3 34 4 12 5 2 | t = 7: 2; t = 2 with one item: 0 | t = 7 over 6 items alone; t = 9 over 5 items (1) | t = 9 over 6 items (Rosetta's own 2) |
| 27 | LIS length | 10 9 2 5 3 7 | 3 | that list alone | 1 2 3 4 5 6 (the data decides) |
| 28 | edit distance | 1 vs 2, 1 2 vs 2, 1 vs 2 3 | 1, 1, 2 | prefixes of length 1 and 2 | 1 2 vs 2 3 (2 by 2) |
| 29 | Kolakoski | places 5, 8, 14 | 1, 2, 1 | place 24 (2) | place 26 |
| 30 | Euler 72 | N = 8, 5 | 21, 9 | N = 10 (31) | N = 12 |
| 31 | Euler 69 | N = 8, 3 | 6, 2 | N = 9 alone (6) | N = 10 (Euler's own) |
| 32 | AoC 2017 d5, both parts | 0 3 0 1 -3 | 5, 10 | 12 jumps | 14 |
| 33 | Egyptian fractions | 4/13, 6/7, 7/15, 3/7, 2/19 | 468, 42, 120, 231, 190 | 2/19 | 5/121 (NK, past 64 bits) |

### Cut to fit the shared budget

07 (27, 39, a phi-only statement removed), 13 (30 removed), 14 (8 and 3 removed), 21 (a fourth number removed), 23 (3 by 3
removed: only 2 by 3 and a one-step case), 24 (10 removed), 26 (9 over five items removed), 27 (only one statement), 28
(2 by 2 removed), 31 (10 replaced by 8).

## Review of the promoted cases (one or two sentences each, per the Promotion Review Gate)

Every output was read statement by statement (a script printed each `want_` name with its value from the OUTPUT section of
`output/problems4/*.einmo`; none contains NK, ALARM, PREMBRIONIC, BRANING or ECONSTANIC; names agree with values) and
compared with the independent Python value. No pre-existing `checked/` baseline was touched: the 354 files `einmo promote`
re-stamped outside `problems4/` were restored with `git checkout --`, `git status` outside `problems4/` is empty,
`einmo_gate_checked` passes (run twice: once after the first promotion, once after re-promoting 13 whose comment changed).
`verified/` untouched.

* `problems4/01_sum_of_cubes`: 1 + 8 + ... + 1000 = 55 squared = 3025 and 78 squared = 6084 (closed form), 1 for n = 1.
* `problems4/02_fibonacci_word`: S6 = 01001010 has length 8 and five zeros; S15 has length 610 and 377 zeros (strings built in Python).
* `problems4/03_stern_brocot`: fusc(7) = 3, fusc(11) = 5, fusc(15) = 4 are Rosetta's terms 7, 11, 15; the first 100 is at 1179 (Rosetta's table).
* `problems4/04_hanoi_disk`: the ruler sequence; a recursive Hanoi in Python names disk 2 at move 6, 4 at 8, 3 at 12, 4 at 1000, 11 at 1024.
* `problems4/05_josephus_two`: a Josephus simulation gives 19 for n = 41 (Wikipedia's example) and 2n + 1 - 2 ** (m + 1) elsewhere, 1 at powers of two.
* `problems4/06_gray_code_rank`: gray(13) = 11, gray(5) = 7, gray(8) = 12 (the forward case of problems2/06), 0 for 0; found by inverting `n ^ (n >> 1)` over all n.
* `problems4/07_perfect_totient`: 15 -> 8 + 4 + 2 + 1 = 15 (perfect), 10 -> 4 + 2 + 1 = 7 (not), 9 -> 6 + 2 + 1 = 9 (perfect); Python lists 3 9 15 27 39 81 below 100.
* `problems4/08_memory_game`: spoken 0 3 6 0 3 3 1 0 4 0: turns 4, 6, 7, 9 are 0, 3, 1, 4; Python reproduces AoC's 436 and 1 for turn 2020.
* `problems4/09_van_eck`: 0 0 1 0 2 0 2 2 1 6: terms 3, 5, 10 are 1, 2, 6 (Rosetta's list).
* `problems4/10_hofstadter_q`: 1 1 2 3 3 4 5 5 6 6 6 8 8: Q(6) = 4, Q(10) = 6, Q(12) = 8.
* `problems4/11_ulam_step`: with the first ten Ulam terms, 26 = 8 + 18 only, 12 = 1 + 11 = 4 + 8, 5 = 1 + 4 = 2 + 3; Python's Ulam list gives 26 as the eleventh term.
* `problems4/12_practical_numbers`: 12, 20, 28 practical, 10 and 15 not; Python's brute-force subset test lists 1 2 4 6 8 12 16 18 20 24 28 30 32 36 40 42 (the Rosetta prefix).
* `problems4/13_refactorable_numbers`: 12 has 6 divisors (6 | 12), 10 has 4 (no), 18 has 6 (yes), 36 has 9 (yes); Python's list starts 1 2 8 9 12 18 24 36 40 56.
* `problems4/14_aliquot_sequence`: 12 -> 16 -> 15 -> 9 -> 4 -> 3 -> 1 -> 0 is 7 steps; 6 returns to itself in 1 (perfect), reported as -1.
* `problems4/15_rocket_equation_whole_input`: 2 + 2 + 654 + 33583 = 34241 (AoC's own list); 12 and 14 give 4; 1969 gives 654.
* `problems4/16_report_repair_search`: 1721 * 299 = 514579 from the first place and from the second (the second place is 979, no partner, then 299); from place 5 neither 675 nor 1456 has a partner: 0, a real miss answered without NK.
* `problems4/17_adapter_array`: differences 1,3,1,1,1,3,1,1,3,1,3 and the final 3 give 7 ones and 5 threes, 35; the first four adapters give 3 ones and 1 three plus the device: 3 * 2 = 6.
* `problems4/18_adapter_arrangements`: 8 arrangements for AoC's first example; 1 4 5 gives 1 (4 comes only from 1, 5 only from 4).
* `problems4/19_chronal_calibration`: +1 -2 +3 +1 reaches 2 twice, +3 +3 +4 -2 -4 reaches 10, +7 +7 -2 -7 -4 reaches 14 (AoC's examples; a Python simulation agrees).
* `problems4/20_intcode_add_multiply`: AoC's three examples end with 3500, 2 and 30 at address 0.
* `problems4/21_secure_container`: 111111 valid (pairs, no decrease), 223450 not (50 decreases), 123789 not (no pair): AoC's three examples.
* `problems4/22_digit_factorial_chains`: 145 is its own digit-factorial sum (1 term), 169 -> 363601 -> 1454 -> 169 (3), 871 -> 45361 -> 871 (2): Euler's three examples.
* `problems4/23_minimal_path_sum`: 131 + 201 + 96 + 342 = 770 and 131 + 673 = 804 (Python DP agrees; the full 3 by 3 is 1516 there).
* `problems4/24_prime_summations`: 5 = 5 = 3 + 2 (2 ways), 7 = 7 = 5 + 2 = 3 + 2 + 2 (3).
* `problems4/25_n_queens_placement`: 1 5 8 6 3 7 2 4 has no shared column or diagonal (Python: valid, and 92 solutions exist at n = 8); 1 2 3 4 shares diagonals (0).
* `problems4/26_subset_sum_count`: of 3 34 4 12 5 2 the subsets summing to 7 are 5 + 2 and 3 + 4 (2); the first item 3 cannot make 2 (0).
* `problems4/27_longest_increasing_subsequence`: 10 9 2 5 3 7 has 2 5 7 and 2 3 7: 3.
* `problems4/28_edit_distance`: 1 against 2 is one replacement; 1 2 against 2 is one deletion; 1 against 2 3 is one replacement and one insertion (2).
* `problems4/29_kolakoski`: 1 2 2 1 1 2 1 2 2 1 2 2 1 1: places 5, 8, 14 are 1, 2, 1 (Python's run-length build agrees to place 80).
* `problems4/30_counting_fractions`: phi(2..8) = 1 2 2 4 2 6 4 sum to 21 (Euler's own count) and phi(2..5) sum to 9 (reduced fractions below 1 with d <= 5: a brute-force count agrees).
* `problems4/31_totient_maximum`: n / phi(n) is largest at n = 6 for N up to 8 (and 10, Euler's table); at N = 3, 2 (ratio 2 against 1.5).
* `problems4/32_twisty_trampolines`: AoC's example takes 5 jumps, and 10 under the part-two rule.
* `problems4/33_egyptian_fractions`: 4/13 = 1/4 + 1/18 + 1/468, 6/7 = 1/2 + 1/3 + 1/42, 7/15 = 1/3 + 1/8 + 1/120, 3/7 = 1/3 + 1/11 + 1/231, 2/19 = 1/10 + 1/190; `Fraction` greedy in Python agrees.

Doubts: none blocking. (1) 14's `-1` encodes "returned to start after 1 step" as a negative count, a convention of the program,
documented in its comment. (2) The Euler statements are from memory (the Euler site answered 403 to the reader), but every
example value was recomputed. (3) Edges come from one run each. (4) d2 is reported, not repaired (not the program's to rule).

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: d1 recorded as repaired (`docs/todo/key-nk/README.md`). Earlier: first version, 33 fourth-tier programs, two old defects pinned.
