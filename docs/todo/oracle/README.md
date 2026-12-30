# Differential fuzzing against an independent oracle

Branch `claude/foop-37-oracle-1346c51b`, from the FOOP-37 work-branch head `ecd2e899`. Nothing in Rust, `README.md`,
`AGENTS.md`, `verified/` or `.claude/` was touched; nothing was fixed. This directory holds the generator, the
runner, the reducer, and the pinned defects.

## Defects, first

Four distinct causes produce a value that disagrees with the oracle. Every one is a **silent wrong value** (no
alarm). **None of them is new on the work branch**: each prints the same on the earlier commit `c77b213b`
(built in a temporary clone, deleted). No panic, abort, stack overflow or hang was seen in 37 800 programs.

| # | Pin | What is wrong | Status in the docs | OLD `c77b213b` | NEW `ecd2e899` |
|---|---|---|---|---|---|
| D1 | `defects/d1_cond_row_skipped_while_key_waits.foo` | A conditional function called from another conditional function, with an argument that is still a waiting parameter, is bound at the outer function's definition with its **default row** (`~key=('True)` skips a row whose key waits). Oracle `0`, printed `1`. 13 of 37 800 generated programs (all family `cn`), one cause after reduction. | Known family (`sibling/README.md`: "a row whose key still waits is skipped"; owner ruling Q1 of `async-fvm`, not built). New: reached by two ordinary conditional functions with the README's own `<<…>>` quoting. | same value | same value |
| D2 | `defects/d2_stv_collision_natural_argument_order.foo` | `g = {r = ({u = p; p = 0} f)$}` with `f = {r = u}` and `({p = 1} g)$`: `u = p` reads the LATER argument `p = 0`, printed `0`, natural reading `1`. | **Documented trap** (README "Search to value": `{p = <<q>>; q = 99; r = p}` gives 99). Reached by an ordinary argument list, so it is counted. 3 of the first 800 `b` programs hit it; the generator now avoids it (`arg_names`), so it is absent from the final counts. | same | same |
| D3 | `defects/d3_called_name_rebinds_at_the_call_site.foo` | A function name inside a function body is looked up again at the call site: `lib.h` calling its sibling `g` calls the caller's other `g` (`407`, lexical reading `12`) while a plain name in the same body (`k`) stays bound. With no outer `g` the call is printed back unevaluated, with no alarm. | By §7 ("a copy that resets a concatenation … joins again when stepped") but not stated as a consequence anywhere; for the owner. | same | same |
| D4 | `defects/d4_contexted_head_and_tail_return_neighbours.foo` | `X&^` returns the anchor itself (as `&#0`) and `X&$` the statement BEFORE it (as `&#-1`), where FOOP-23 §C.3 says head and tail of the home brane. 1 752 of 2 100 `sh` programs wrong, 144 more NK (`&$` at the head). | Not pinned by any einmo input (`grep -rn '&\^\|&\$'` over `einmo_suite/input` is empty). | same (300 sampled, all identical) | same |

**OLD against NEW over a whole seed.** The 12 600 programs of seed 5001 were run on both builds: 166 differ and
every difference is an improvement on NEW: 165 `r2` programs (binomial, Euclid, `'mod` sum) alarm on `c77b213b`
and conclude with the model's value on `ecd2e899`, and one program (`a-5001-518`) panics on `c77b213b` with
"attempt to multiply with overflow" where NEW settles NK "integer overflow" (pin `defects/o1_integer_overflow_panics_on_old.foo`).
All 600 WRONG of that seed (D1, D4) print identically on both.

Reading each defect:

**D1.** `cf0 = {r = <<{{key = {x0, 1, 'eq}$; value = 0; key = 'True; value = 1}, 'cond}$>>}`,
`cf1 = {r = ({x0 = x1} cf0)$}`, `({x1 = 1} cf1)$`. cf1's call is stepped in place when cf1 is written, `x1` is
free, the key waits, the default row is taken and concludes; the later join finds nothing left to redo.
Rule that makes `0` right: FOOP-37 §7 (a call inside a function "runs there", in the joined brane) and §8 (a
comparison over a waiting operand waits). The same shape appears with the table by reference (`@rw~key=…`) and
with the table inside the function (`<<tbl~key=…>>`); both are in the 13.

**D2** is the README's own trap; its only news is how easily an ordinary nested call walks into it, and that the
second argument's name is enough (an earlier temporary `gt0 = q` that depends on the waiting `q` does too).

**D3.** The contrast inside one program is the evidence: `k` (a plain operand) stays at the library's `7`, `g`
(a constituent of a call) moves. A user reading "names bound before the join stay bound" will not expect the
function names to be the exception.

**D4.** Every form shows the shift (`t~w&^`, `t.x&$`, `t#3&^`, `t?=5&$`, after any search); `&#k` and the
contextless `t^`, `t$` are right. The README and AGENTS.md describe `&^`/`&$` as head/tail too.

## What the generator is

`gen.py` builds a small AST (tuples, see its docstring), then (a) **emits Foolish text** and (b) **evaluates the
same AST in Python** (`ev`), so every program carries its expected values. `build_program(family, seed, idx)` is
deterministic (`random.Random('fam/seed/idx')`); nothing but the manifest is stored. Statements named `rK` are the
results. The Python model states these rules (all from FOOP-37 §7, §18a, §19, §19a and README "Calls and Marks"):

1. A name read finds the nearest preceding statement of its brane, then of the enclosing branes. `a = a + 1`
   reads the previous `a`.
2. A call is a concatenation: arguments first, then the function's statements, in one brane; `$` is the last
   statement. **Arguments are read in order**, each seeing the arguments before it (the "natural loop update"
   trap in the README is just this rule).
3. In a function body, a name that was **found at the definition stays bound** (`a = 5; f = {r = a + 1}`,
   `({a = 1} f)$` is 6). A name that **missed** is looked up in the joined brane (arguments, nearest last), then
   at the call site. The generator keeps every function's parameters distinct and every global unique, so the
   binding rule is the only variable.
4. A table is rows `key`, `value`; `~key=(k)&#1` takes the FIRST row whose key equals `k`; only the selected
   row is evaluated; a miss is NK. `'cond` takes the first row whose key is `'True`.
5. Integers are i64; division truncates toward zero; `{a, b, 'mod}$` is `a - a / b * b` for `a >= 0`, `b > 0`.
6. Marks are transparent to the value; only programs where they cannot change it are generated (see "left out").

Rejection sampling: a program is dropped when the model raises (division by zero, overflow, an unbound name).
The Foolish text uses minimal parentheses 70% of the time and full parentheses otherwise.

### Families

| Fam | What it covers |
|---|---|
| `a` | (a) arithmetic trees over named constants: order, shadowing, self-update `a = a + …`, inner branes reading outer names |
| `dp` | nested branes three deep, `.`-paths, inner definitions shadowing outer ones |
| `b` | (b) 1–3 named parameters, sibling functions (names defined BEFORE the functions), nested calls, calls in arguments |
| `bp` | (b) positional parameters with `@pK = #-N` |
| `br` | (b)(c) calls inside table rows, table by reference or quoted inside the function |
| `lb` | functions kept in a library brane and called as `lib.f`, aliases `al = lib.f` / `<lib.f>` |
| `pa` | named partial application, `part = {p = 1} f`, then the rest |
| `ct` | (c) numeric-key tables, computed keys, first duplicate wins, a miss is NK |
| `cc` | (c) conditional functions: `'True`/`'False` table (by reference, quoted inside), `'cond`, comparisons `'eq 'lt 'gt` |
| `cn` | (c) chains of conditional functions calling one another, `'mod` keys |
| `cr` | (c) recursion: count-down, sum, fib, `n*m ± …`, factorial, power, accumulator with both argument orders; depth <= 8 |
| `r2` | (c) mutual recursion (even/odd), binomial (`'cond`), Euclid gcd, `'mod` sum |
| `d` | (d) loop state: ordered temporary, `old` snapshot, positional, one temporary per name, and the **natural form as negative control** |
| `e` | (e) marks `<<x>>`, `<x>`, `@x`, `@name = e`, `name =@ e`, quoted parameters in function bodies |
| `f` | (f) free name supplied by the caller / by the call site / bound before (stays bound) / argument beats a later global / through two joins |
| `f2` | (f) a bound name stays bound when the call stands in a brane that shadows it |
| `sx` | anchored searches `.x ?x ~x #N ^ $ ?=v ~=v` on a brane of named and anonymous ints, with `&#k` after |
| `sh` | the same with `&^` / `&$` after (kept apart: D4 makes it fail by construction) |

Counts inside families (3 seeds x 700): `d` natural 710, ordered 333, old 367, positional 345, temporaries 345;
`f` arg 320, site 336, site_nested 372, bound 356, argwins 369, through 347; `cr` by reference 1 069, quoted 831
(count-down 307, sum 276, fib 306, `lin` 326, fact 284, power 294, accumulator 307).

**Negative control (d).** The natural form `{a = b; b = a + b; k = k - 1} go` is modelled as sequential update,
which is what the README says it does (`2048`, not `144`). All 710 natural-form programs, over three seeds,
matched the sequential model: the language has not changed. The other four idioms matched too.

## Counts (3 seeds: 5001, 7001, 9001; 700 programs per family per seed; 37 800 programs)

| fam | MATCH | WRONG | NK | ALARM | PANIC | HANG | PENDING | total |
|---|---|---|---|---|---|---|---|---|
| a | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| b | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| bp | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| br | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| cc | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| cn | 2084 | 13 | 0 | 3 | 0 | 0 | 0 | 2100 |
| cr | 2063 | 0 | 0 | 37 | 0 | 0 | 0 | 2100 |
| ct | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| d | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| dp | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| e | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| f | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| f2 | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| lb | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| pa | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| r2 | 2093 | 0 | 0 | 7 | 0 | 0 | 0 | 2100 |
| sh | 204 | 1752 | 144 | 0 | 0 | 0 | 0 | 2100 |
| sx | 2100 | 0 | 0 | 0 | 0 | 0 | 0 | 2100 |
| **all** | 35844 | 1765 | 144 | 47 | 0 | 0 | 0 | 37800 |

Classes: MATCH every result equals the model (an expected NK counts as a match); WRONG a result prints a concrete
value that differs; NK a result settles NK where a value was expected; ALARM step budget; PANIC non-zero exit or
`panicked`/stack overflow; HANG `timeout 20` fired; PENDING a result printed back unevaluated. The 1 765 WRONG
are 13 `cn` programs (D1) and 1 752 `sh` programs (D4); the 144 NK are all `sh`. Every `timeout 20` run
finished (no HANG), none exited non-zero.

## Spot checks of the classes that are not defects

* **ALARM (47).** Every one examined is the step limit, not a wrong value. Method (`spot_alarm.py`): lower the
  integer literals of the result calls one step at a time until the program concludes (the 10 000-step budget is
  shared by all results of one program, so a program with several calls alarms earlier than the README's single
  `fib(8)`). 32 ALARM programs of `cr`/`r2` (two seeds) were checked: quoted fib alarms at `n = 7` and
  concludes at 6, by-reference fib likewise, binomial alarms at `n = 5` and concludes at 4 (a row that calls
  itself twice per level); all concluded with the model's value after shrinking. Not examined: the 3 `cn`
  ALARMs (chains of up to three conditional functions).
* **NK (144).** All in `sh`: `X&$` at the first statement has no statement before it, so it settles NK where the
  oracle expects the last statement. Same cause as D4. Expected NKs (a miss in `ct`, `sx`) are MATCH.
* **PENDING (0 in the final runs).** Earlier runs, before the generator was taught, showed PENDING in two
  families, each reduced by `reduce.py`: (1) `e`, 15 to 42 per 400 to 700: a mark that waits for ever when it
  reads a **quoted** statement: `e = <<c>>; x =@ e; r0 = x` and `b = <<a>>; d = <b * 0>; r = d` print `r0 = x` and
  `r = d` back (a by-reference read does not copy, so the quote is never removed; an SF carries the quote
  verbatim). Documented-looking waits (README "A read by reference of a statement that has not concluded
  waits"), never a wrong value, but silent; the generator no longer reads a marked name under another mark.
  (2) `lb`, 11 per 200: a library function that calls its sibling and is called from outside, which is D3's
  second form (printed back, no alarm). `lb` no longer generates sibling calls.
* **Contexted search over a missed anchor** (`t~zz&#1`) settles NK; an early PENDING there was my result regex
  failing on the printer's `=$`/`=^` forms, since fixed in `run.py`.

## Left out, and why

* **Marks that change a value** (README: `<<…>>` evaluated at the reader, SF suspension over a join, UFM
  `<<<…>>>`, `=@` / `@` in the nested-reader case, positional partial application, which binds the last
  parameter first): the model would need the full §6 copy rules; skipped as instructed. The marks that are
  generated are the ones that only defer.
* **Names that wait at a call site together with a later argument of the same name** (D2) and **a library
  function that calls a sibling** (D3): excluded from the families once found, kept as pins.
* **A name redefined between a function's definition and its call** and **a free name redefined by a nested call
  site while also bound at the definition**: §7 and §19 give both "stays bound" and "reset copy rescans"; only
  the cases settled by an experiment I could cite (`f2`, `f`, `argwins`) are generated.
* **Forward searches** (`~x` contexted with `&~`, `&?`): FOOP-23 says "inclusive of the anchor" and the
  forward-read ruling (Q1/Q6) is not built; contexted `&?` and `&~` are not generated.
* **Contexted search over a missed anchor** is generated only without its context.
* **Positional-index with computed index** (`t#(1 + 1)`) is a parse error today.
* **Larger arguments to recursion, nesting deeper than 3**, values near the i64 edge (a product of two ten-digit
  numbers settles NK "integer overflow", checked once by hand), strings, IO: out of scope.

## How to re-run

From this directory, with a built CLI (`cargo build -p foolish-cli` in the worktree):

```sh
export FOOLISH_CLI=/yolo/target/foolish/<worktree>/debug/foolish-cli      # default is the oracle worktree's
python3 gen.py 5001 700 /yolo/tmp/oracle/fin5001            # seed, programs per family, output dir [families]
python3 run.py /yolo/tmp/oracle/fin5001                      # timeout 20 per program; writes results.jsonl
python3 summ.py /yolo/tmp/oracle/fin5001 WRONG               # counts by family; list one class
python3 summall.py /yolo/tmp/oracle/fin5001 /yolo/tmp/oracle/fin7001 /yolo/tmp/oracle/fin9001
python3 reduce.py cn-5001-100                                # delta-debug one id (regenerated from its seed)
python3 spot_alarm.py /yolo/tmp/oracle/fin5001 cr,r2 100     # ALARM spot check
python3 anal_sx.py /yolo/tmp/oracle/t2                       # signature of wrong search programs
```

`run.py` is idempotent (it skips ids already in `results.jsonl`), runs six programs at a time, and a debug build
does about 250 programs a second. `reduce.py` never removes a mark (that would change the program's meaning)
and never toggles by-reference. Scratch lives under `ORACLE_TMP` (default `/yolo/tmp/oracle`); `/yolo` is a
shared tmpfs, so delete it when done.

## D4 repaired: contexted head and tail

**Repaired** D4 (`&^` / `&$`). Cause: the compiler built `X&^` and `X&$` from `Astn::HeadTail`, which
carried only `offset` 0 / -1, and for a contexted index the offset is RELATIVE to the anchor's position, so
`&^` was `&#0` (the anchor) and `&$` was `&#-1` (its predecessor). `FirSpec::Index` now has an `edge` flag
(set for `^`/`$`); a contexted edge index addresses the home brane of the statement the anchor found by
absolute position (`0` head, `-1` tail), in `fvm_storage.rs` (`Index`, `Braning` arm). The renderer keeps
a contexted `&#0` / `&#-1` apart from `&^` / `&$` (it used to print both as the edge forms), and no longer
prints a contexted edge index in the attached `name =^ anchor` spelling, which dropped the `&`.

Decisions for the edges: head and tail are positions in the WHOLE home brane, so the tail of a flat brane is
its LAST statement, including statements written after the reader (`{ a = 10; b = 20; c = 30; x = b&^;
y = b&$; w = b$ }` has tail `w`, which is NK, so `y` is NK; the tail is `c` only if `c` is last). A statement
that is its own head or tail reads itself and is NK, "a statement cannot read itself", as `&#0` already was.
An empty home brane cannot hold an anchor, so it cannot arise. A head that is still waiting is carried like
any found statement (it is cloned, and the result settles with it).

Oracle, 150 `sh` and 150 `sx` programs of seed 5001: before (`HEAD~2`) `sh` 14 MATCH, 126 WRONG, 10 NK;
after `sh` 150 MATCH. `sx` 150 MATCH before and after. The pin `defects/d4_*.foo` now prints `r0` 10, `r1` 40,
`r2` 10, `r3` 40 (oracle values). Pre-existing, found on the way: `{ a = 1; x = a&~x; }` panicked
("pre-constanic body in search candidate", `search_engine.rs`), a forward contexted search that reaches its
own statement; since 2026-12-30 it settles NK ("a statement cannot read itself"), and a forward search
over a not-yet-stepped statement waits (WOCONSTANIC). No generator family emits `&~`, so no rerun applies.

## Last Updated

**Date**: 2026-12-30
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: The `a&~x` panic note now records its repair (NK for a read of itself; a wait for an unstepped candidate). Earlier entries: see `git log docs/todo/oracle/README.md`.
