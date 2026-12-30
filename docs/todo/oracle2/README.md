# Differential fuzzing against an independent oracle, round 2

Branch `claude/foop-37-oracle2-1346c51b`, from the FOOP-37 work-branch head `8f4dd687`. Nothing in Rust, `README.md`,
`AGENTS.md`, `verified/` or `.claude/` was touched; nothing was fixed. Round 1 is `docs/todo/oracle/README.md`
(generator conventions, the earlier four defects). This directory holds the extended generator (`gen.py`), runner,
reducer and the pinned defects.

## Defects, first

Three distinct causes disagree with the oracle or crash. **None is new on the work branch**: each behaves the same on
the earlier commit `c77b213b` (built in a temporary clone, deleted). Pins are in `defects/`.

| # | Pin | What is wrong | Class | OLD `c77b213b` | NEW `8f4dd687` |
|---|---|---|---|---|---|
| D5 | `d5_value_search_stops_at_an_nk_statement.foo` | A value search (`?=v`, `~=v`, `&?=v`, `&~=v`) over a brane that holds an NK-valued statement (`b = 1 / 0`) does not pass it: it settles NK "found no match" for a value beyond it in the scan direction. A name search passes it. FOOP-23: the search matches a value EQUAL to the pattern; NK equals nothing. 1 842 of 2 100 `nv` programs, one cause. | WRONG (NK for a value; the NK is printed) | same | same |
| P1 | `p1_deep_parenthesised_sum_overflows_the_native_stack.foo` | A parenthesised or flat sum of about 530 / 1 100 terms aborts with a native stack overflow (exit -6). Below that the depth limit answers ALARM (from 100 levels), so the compile/parse recursion is not guarded by it. 254 of 2 100 `st` programs. | PANIC | same | same |
| P2 | `p2_deeply_nested_branes_overflow_the_native_stack.foo` | The same for branes nested about 390 deep (ALARM from 50). | PANIC | same | same |
| D6 | `d6_nested_call_in_a_function_joins_again_at_the_call.foo` | Documented by FOOP-37 §7 but silent, same family as round 1's D3. A name missing where `f` is written, then defined before `g`, whose body calls `f` with a waiting argument, is looked up AT THE CALL of `g` (arguments in the inner call included), not where `g` was written. Concluding where `g` is written fixes it. For the owner. | by design | same | same |

**OLD against NEW over a whole seed** (seed 5001, 10 309 programs, new families, before `fb` was added): 8 468 same class. Every
difference is an improvement on NEW: `cx`/`cs` forward contexted searches PANIC on OLD (`a&~x` panics, repaired), `i64`
455 PANIC on OLD (integer overflow panics) where NEW settles NK, `ix` 240 PANIC and 84 WRONG on OLD, `cm`/`nx`/`ix`
WRONG on OLD (the head/tail repair). No program is worse on NEW.

D5 reduced: `t = {a = 9; b = 1 / 0; c = 2}`, `t?=9` and `t~=2` print NK; `t?a` prints 9.

## Model corrections made while building (not defects)

* `f = {k = <<a>>; r = k}` concludes where it is written, because the sibling `r = k` is a reader that removes the quote
  there. Marks that change a value must be in the statement the call returns (`r = <<...>>`). (Family `mk`, `fn`.)
* `a?b.c`, `a~b#1`, `a?s$` : `?` and `~` take the rest of the text as a regexp pattern, so they may only be the LAST search.
* A forward contexted read that lands on an unstepped statement waits (PENDING); some resolve later to the value the
  target ends with (RESOLVED column). Both are accepted; a different value would be WRONG (none seen). A contexted
  index out of range after a name read prints the reason "9 is not a brane" (cosmetic).
* A ring of forward readers (`r0` reads `r1` which reads `r0`) settles NK, as FOOP-37 §19b says; the generator avoids
  rings except in family `cs`, where a read landing on its own statement is expected NK (all matched).

## Families (round 2)

| Fam | Ask | What it covers |
|---|---|---|
| `pp` | (1) | positional partial application `{1} add`, `({2} part)$`, `p_i = #-n` plain and `@`; oversupply; alias `al = pt`, `<pt>`; a call as an argument. Model: joined brane [args, partial args, params]; p_i reads n back from its line |
| `rd` | (2) | a name redefined between definition and call: bound names stay bound, missed names resolve (arguments, call site, nested call-site brane), self-update redefinitions, an argument named like a global |
| `rd2` | (2) | the same across two functions (g calls f), with the §7 rule "concluded at definition stays; waiting joins again at the call" (D6) |
| `mk` | (3) | marks that change a value: quote read after redefinition (m2), nested quote through copy (m3), UFM (`ufm`), table row quote (`tbl`), quote as the returned statement of a call (`fn`), quoted statement passed as an argument (`fnarg`) |
| `cx` | (4) | contexted `&~name`, `&?name`, `&#N`, `&?=v` over later statements; literal later statements are values, later expressions wait |
| `cs` | (4) | as `cx`, a read that lands on its own statement is expected NK |
| `cm` | (4) | contexted misses (rule not explicit: expected NK by analogy; all matched) |
| `i64` | (5) | arithmetic at i64 edges in statements, calls and tables; overflow, `MIN / -1`, division by zero, an over-large literal are NK and NK propagates |
| `ix` | (5) | index literals at +-2^31: in range NK/value, out of range is the compile error "index literal out of range" (not a panic) |
| `nx` | (6) | nested branes up to 3 deep: `a.b.c`, `a?b`, `a~b`, `a#N`, `a^`, `a$`, `?=`, `~=`, then `&#k &^ &$ &~y &?y &~=v &?=v`; unanchored `?x` and `x` reads in leaves |
| `nv` | (6) | value searches over branes that hold an NK-valued statement (D5) |
| `sb`, `sbl` | (7) | sibling and nested calls 2-3 deep; names defined before the functions (`sb`) or after (`sbl`) |
| `fb` | (7) | a function returning a brane, read by `.` |
| `tb` | (8) | duplicate keys (first wins), missing keys (NK), default rows (`'True` last, `'cond`), keys computed by comparisons, by reference in a function |
| `st` | size | long chains, deep sums, deep nesting, wide branes, call chains, products: PANIC or HANG is a defect, ALARM is the documented limit |

Round 1 families are still in `gen.py` and run if no family list is given; the table below is round 2 only.

## Counts (3 seeds: 5001, 7001, 9001; 700 programs per family per seed; 33 002 programs, about 11 000 per seed)

| fam | MATCH | RESOLVED | WRONG | NK | ALARM | PANIC | HANG | PENDING | WAITVAL | total |
|---|---|---|---|---|---|---|---|---|---|---|
| cm | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| cs | 1983 | 117 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| cx | 1952 | 148 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| fb | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| i64 | 1502 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1502 |
| ix | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| mk | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| nv | 258 | 0 | 0 | 1842 | 0 | 0 | 0 | 0 | 0 | 2100 |
| nx | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| pp | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| rd | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| rd2 | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| sb | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| sbl | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| st | 1280 | 0 | 0 | 0 | 566 | 254 | 0 | 0 | 0 | 2100 |
| tb | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| **all** | 30075 | 265 | 0 | 1842 | 566 | 254 | 0 | 0 | 0 | 33002 |

Classes as in round 1, plus RESOLVED (an expected wait that finally shows the value its target ends with; accepted,
reported apart) and WAITVAL (a different value than either; none). In `nv` the 1 842 NK are D5. In `st` the 254 PANIC
are P1/P2 and the 566 ALARM are the depth limit (100) and step budget; spot-checked by size: sums and nests ALARM
from 100 / 50 levels, chains from about 1 000 statements, call chains deep; all agree with the README "Limits today".
`i64` has 1 502 of 2 100 attempted programs per three seeds because programs whose results are all NK are thinned.
Every `timeout 20` run finished: no HANG.

## Left out, and why

* **Value-search forward from a reader in the same brane** (`x&~=5` over later statements): candidates include the reader
  and unstepped statements; unclear.
* **Function names redefined between definition and call**: that is D3 (round 1); kept as a pin.
* **Siblings that read a quoted sibling inside a nested brane** and names in a quote that the nested brane itself defines:
  the quote runs at the reader, where those names are not visible: ambiguous.
* **`&^`/`&$` after an unanchored name read** (home brane is the outer one, may contain the reader): only anchored forms
  are generated.
* **A table with waiting row keys by reference** (`@rows~key=('True)` with `key = {n,3,'lt}$`): the known skipped-row
  trap (round 1 D1, async-fvm Q1); only the quoted `'cond` form is generated.
* **Positional arguments fewer than parameters**: the front parameters wait (R7); not generated.
* **Contexted `&~` misses** are in `cm` only, with expected NK by analogy.
* No chained `?`/`~` searches (`a?b~c` parses as one pattern), no computed index (`t#(1 + 1)`), no strings or IO.

## How to re-run

```sh
export FOOLISH_CLI=/yolo/target/foolish/<worktree>/debug/foolish-cli
python3 gen.py 5001 700 /yolo/tmp/oracle2/fin5001 pp,rd,rd2,mk,cx,cs,i64,ix,nx,sb,sbl,fb,tb,cm,nv,st
python3 run.py /yolo/tmp/oracle2/fin5001            # timeout 20 per program, results.jsonl, six at a time
python3 summ.py /yolo/tmp/oracle2/fin5001 WRONG     # counts by family; list one class
python3 summall.py DIR1 DIR2 DIR3                   # markdown table
python3 reduce.py nv-5001-3                         # delta-debug one id (ORACLE_TMP for scratch)
```

OLD against NEW: build `c77b213b` in a clone outside any worktree, copy a seed directory without `results.jsonl`, run
`run.py` with `FOOLISH_CLI` pointing at the old binary, compare classes per id. Scratch is under `/yolo/tmp/oracle2`
and is deleted when done.

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Round 2 of the oracle: extended generator, three seeds, defects D5, P1, P2, D6 pinned.
