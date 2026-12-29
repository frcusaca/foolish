# Lookup tables: an easier trigger (`'lookup`, `'cond`) and what is left of construction

Design study, 2026-12-18. Nothing in the repository was changed. Every "works" / "fails" below was run
with `foolish-cli-snapshot run`; the programs are in `x/` beside this file (file name in parentheses).
The snapshot is a prebuilt binary and may differ from the worktree's uncommitted state. I could not
rebuild, so `'lookup` and `'cond` are defined in the test programs, not in `system/system.foo`;
`m5_system_position` puts them where `compose_one` would (siblings in front of a `program = {…}`
statement) and gives the same results.

**Verdict.** The trigger works today as one line of ordinary Foolish, in the shape of the comparison
idiom: `'lookup = <<#-1~key=(#-2)&#1>>`, used as `{value, table, 'lookup}$`. It works inside
functions, with recursion, and the selected row sees the caller's names. The owner's literal spelling
`value table 'lookup$` (a concatenation) does not work: it silently parses as something else, and a
concatenation flattens the table, which removes the quotes on its rows and runs every row. This
proposal makes the TRIGGER easier; it makes CONSTRUCTION only slightly easier (no `&#1`, no `~key=`,
a default idiom). The construction mistakes F2, F4, F5 and F6 below survive it; removing them needs
parser sugar (candidate D), which I could not run.

---

## 1. Today

### 1.1 Minimal working forms (all run)

Top level (`u11`): `want_0 = 0`

```foolish
n = 0;
tbl = {key = 'True; value = 0; key = 'False; value = 7};
want_0 = tbl~key=({n, 0, 'eq}$)&#1;
```

Inside a function (`u12`): `0`, `7`

```foolish
pick = {
	tbl = {key = 'True; value = 0; key = 'False; value = 7};
	r = <<tbl~key=({n, 0, 'eq}$)&#1>>
};
want_0 = ({n = 0} pick)$;  want_7 = ({n = 3} pick)$;
```

Recursive, table inside, rows quoted (`u14` → `0, 0`; `u15` → `10`; `u16` → `5`):

```foolish
down = {
	tbl = {key = 'True; value = 0; key = 'False; value = <<({n = n - 1} down)$>>};
	r = <<tbl~key=({n, 0, 'eq}$)&#1>>
};
```

Recursive, no marks, table outside and reached by reference (`r16` → `0, 0, 10, 5, 8`):

```foolish
down_rows = {key = 'True; value = 0; key = 'False; value = ({n = n - 1} down)$};
down = {r = @down_rows~key=({n, 0, 'eq}$)&#1};
```

`u13` (`0, 1, 1`): a quoted row survives `t2 = tbl` and runs where it is read.

### 1.2 Failure modes reproduced

| # | Mistake | Program | What happens |
|---|---|---|---|
| F1 | Key not in the table | `f1_keynotfound`: `tbl~key=(3)&#1` | `!! NK: anchored index found no match`. Loud; but there is no "otherwise" |
| F2 | Rows written `value` then `key` | `f2_wrongorder` | **Silent wrong value** for every row but the last (`one = 20`); the last row: `NK: 2 is not a brane` |
| F3 | A separate `default = 99` row | `f3_default` | Not consulted: NK |
| F4 | Recursive row not quoted, table inside the function | `f4_unquoted_recursion` | `ALARM: step budget exhausted` |
| F5 | Selection not quoted, and an `n` in reach at the definition | `e5_u12_decoy_unquoted` | **Silent wrong value**: `want_0 = 7`. With no outer `n` the unquoted form works (`f5_unquoted_select`: `0, 7`), so the mistake hides until a name collides |
| F6 | Duplicate key | `f6_dupkey` | `~` takes the first (`10`), `?` the last (`11`); no diagnostic |

---

## 2. Candidates

### A — `{value, table, 'lookup}$` (a relocatable snippet, as `'eq` is)

`{a, b, 'eq}$` is not a concatenation: it is a three-statement brane whose last statement reads `'eq`,
and the copy counts lines in the brane it lands in (FOOP-37 §18a). The same device:

```foolish
'lookup = <<#-1~key=(#-2)&#1>>;
```

**Works today.** `a1_snippet_basic`: `{n, tbl, 'lookup}$` → `20`, `10`; missing key →
`!! NK: anchored index found no match`. Also under a plain name or with no quote (`a2`, `a3`), with
`=$` (`e8_sep`), with an inline table (`g4`), twice in one expression and nested (`i4`: `30`, `20`).

Count-down (`d1_snip_countdown_quoted`: `0, 0`):

```foolish
down = {
	tbl = {key = 'True; value = 0; key = 'False; value = <<({n = n - 1} down)$>>};
	r = <<{{n, 0, 'eq}$, tbl, 'lookup}$>>
};
```

Fibonacci, no marks, table outside (`h5_snip_fib_ref`: `5, 8`; count-down likewise, `d3`):

```foolish
fib_rows = {key = 'True; value = n; key = 'False; value = ({n = n - 1} fib)$ + ({n = n - 2} fib)$};
fib = {r = {{n, 2, 'lt}$, @fib_rows, 'lookup}$};
```

Three-way with a default — the default is a LAST row keyed on the scrutinee itself; `~` meets the real
rows first (`k2`: `100, 200, 999`; recursive default `n5`, `n6`: `100, 200, 200`):

```foolish
f = {
	tbl = {key = 0; value = 100; key = 1; value = 200; key = n; value = <<({n = n - 1} f)$>>};
	r = <<{n, tbl, 'lookup}$>>
};
```

Limits of that default, measured: the key must be written plain — `key = <<n>>` gives NK (`n1`); and
with the table outside reached as `@rows` the default row never matches and the call stays unconcluded
(`n2`), because `key = n` finds no `n` where the table is written.

Other measured behavior: an unselected quoted row is not run (`h3`: `0`, `1`); a waiting scrutinee
leaves the lookup waiting; a non-table or `???` gives NK (`h4`). Still failing under A: unquoted
recursive rows with the table inside (`d2`: ALARM — F4); an unquoted trigger beside a decoy `n`
(`n3`: `7` — F5); F2 and F6 are untouched since the table is written the same way.

Concatenation spellings that join to the same brane and work (`e8_sep`, `h2`):
`({n} {tbl} {'lookup})$`, `({n, tbl} {'lookup})$` — the table wrapped so that it stays ONE statement.

Engine support: none. One line in `system/system.foo`; ordinary statements there fall through
`comparison_body` to ordinary construction (`compiler.rs::compose_one`), and `m5` confirms the
position. A user program that defines its own `'lookup` would then halt, as it does for `'eq`
(`i1`: `NK: unsteppable — 'eq already defined in context`).

### B — `'cond`: keys are conditions, the first `'True` wins

```foolish
'cond = <<#-1~key=('True)&#1>>;
```

**Works today.** Three-way with a default (`g3_cond_table`: `-1, 0, 1`):

```foolish
sign = {
	r = <<{{
		key = {n, 0, 'lt}$; value = 0 - 1;
		key = {n, 0, 'eq}$; value = 0;
		key = 'True;        value = 1          !! the default
	}, 'cond}$>>
};
```

Count-down (`g6`: `0`), fibonacci (`g5`: `5`), recursive default (`n7`: `100, 200, 200`):

```foolish
fib = {
	tbl = {
		key = {n, 2, 'lt}$; value = <<n>>;
		key = 'True;        value = <<({n = n - 1} fib)$ + ({n = n - 2} fib)$>>
	};
	r = <<{tbl, 'cond}$>>
};
```

No scrutinee, a natural default, ranges as well as equality. Every key is evaluated; only the selected
value runs. The table cannot be moved outside and reached as `@rows` (`n4`: ALARM), so recursive rows
keep their quotes. F5 survives here too (`n3`: `7`).

### C — the literal concatenation `{value} table 'lookup$`

With `lookup = {r = <<?key=(on)&#1>>}` and a named scrutinee, `({on = n} tbl lookup)$` **works only
for constant rows** (`b1`: `20, 10`; positional `(tbl {n} lookup)$`, `b2`). Four problems:

1. **It does not parse as written.** Unparenthesised, `c =$ {…} {…} 'lookup;` is read as TWO
   statements, `c =$ {…}{…}` and a stray `'lookup` — silently: `m2` prints `c = 20; 'lookup`, where
   `20` is merely the last row; `x =$ {3} {3} 'eq` prints `x = 3; 'eq` (`m3`). Inside parentheses it
   is a parse error (`e7`: `expected <token>, found Apostrophe`). After a name, `tbl 'lookup` is the
   single characterized name `tbl'lookup` and never concludes (`e3`, `e4`). And a trailing `$` binds
   to the last constituent only: `a = {on = 2} tbl lookup$` stays as written (`e1`).
2. **Flattening un-quotes the rows.** `c2_concat_boom` prints the joined brane with `value = boom`,
   quote gone. Count-down does not terminate (`c1`: ALARM), nor with `@rows` as the constituent (`k1`).
3. **The search escapes the table.** Nothing in the joined brane names "the table", so the search is
   unanchored and on a miss walks outward: with an outer `key = 3; value = 666` the lookup of `3`
   returns **`666` silently** (`c4`). Without one it stays unconcluded, never NK (`b1`).
4. **The scrutinee's distance from `'lookup` depends on the table's length.** It must be named or
   written after the table. The two head-relative forms I tried, `#-1^` and `#-1&^`, did not work
   (`e2`: NK; `m4`: unconcluded); I did not find one that does.

A workaround exists — rows as one-statement branes `value = {<<…>>}` opened with `$`
(`c3`: `0, 0`; with an `otherwise = {<<…>>}` row and a function-brane helper, `g11`:
`100, 200, 200`; without the nested rows that form does not terminate, `g10`). It adds ceremony, and
the helper's names leak into rows (`j2`: a row `<<on>>` reads the helper's `on`, `1`, not the caller's
`6`). Fibonacci in form C: not run.

Making C work as written needs the parser (`foolish-parser/src/parser.rs`: `'name` as a constituent;
`$` over a whole concatenation) and a join that neither flattens nor un-quotes the table
(`fvm_storage.rs` join and `revive_constanic`; FOOP-37 §6 M2, §7) — an exception to the rule the FOOP
rests on. Not recommended.

### D — construction aids (sketch; engine parts NOT run)

- **Row builder, writable today, constant rows only.** `row = {key = <<#-2>>; value = <<#-2>>}`,
  `tbl = ({1, 10} row) ({2, 20} row)` gives a table `'lookup` reads correctly (`m1`: `20`, `10`; the
  stray unnamed `1; 10` statements do no harm). A quoted row passed through it loses its quote at the
  join (`m1`, `rec`), so it cannot build recursive tables. It is not shorter than writing the rows.
- **Positional pairs are not a substitute.** `'pick = <<#-1~=(#-2)&#1>>` over `{1, 2, 2, 30}` gives
  `2` for key `2` — a value taken for a key (`h1`).
- **Row sugar in the parser** (e.g. `k -> v` meaning `key = k; value = <<v>>`): removes F2 and the
  per-row quote (F4). Parser plus `compiler.rs` only. Not run.
- **A native `'lookup`** (`'lookup = ⬤`, a `FirSpec::Lookup` built like `build_comparison`; name
  list in `system_foo.rs`, hook `comparison_body` in `compiler.rs`, stepping in `search_dispatch.rs`):
  could give a named default row, a duplicate-key diagnostic, and fewer steps. Not run. Note `else`,
  `if`, `then`, `elif`, `fi` are reserved words today (`g8_if`: `if-then-else: not supported
  (FOOP=2)`), so a default row cannot be called `else`.

---

## 3. Deferral and the caller's names

| | Only the selected row runs | Row sees the caller's names |
|---|---|---|
| A, rows quoted, table inside | Yes: `d1`, `h3`, `n5` | Yes: `d5_snip_decoy` — decoy `n = 100` at the definition, results `1`, `5` |
| A, no marks, `@rows` outside | Yes: `d3`, `h5` | Yes (same programs) |
| A, unquoted rows, table inside | **No**: `d2` ALARM | — |
| B, rows quoted | Yes: `g5`, `g6`, `n7` | Yes |
| B, `@rows` outside | **No**: `n4` ALARM | — |
| C as written | **No**: `c1`, `k1` ALARM; `c2` | — |
| C, nested-brane rows | Yes: `c3`, `g11` | Yes, but helper names leak in (`j2`) |

The row runs at the reader, not at the table: `j1_where_row_runs` puts `zz = 7` beside the reader and
`zz = 100` beside the table and gets `7` in every form. In A and B the reader's brane holds only
unnamed statements, so the helper adds no names to the row's reach.

**Cost, measured** (one call per program, default limits). Largest count-down that concludes: today
16 (quoted and `@`); A 8 (quoted), 9 (`@rows`); B 8. Fibonacci: today quoted and A quoted reach fib(6)
and alarm at fib(7); today `@` and A `@rows` both reach fib(8) = 21. My explanation — each call sits
one brane deeper, against `MAX_DEPTH` — is a hypothesis; I did not trace it. Calls in one program
share the step budget: `d4` computes fib(5) and then alarms on fib(6).

---

## 4. Recommendation

1. Add A to `system/system.foo` — `'lookup = <<#-1~key=(#-2)&#1>>` — and document the trigger as
   `{value, table, 'lookup}$`, the shape of `{a, b, 'eq}$`. No engine change.
2. Add B — `'cond = <<#-1~key=('True)&#1>>` — beside it. It has a real default and handles ranges; it
   is what a three-way choice wants.
3. Do not pursue the flattening concatenation C. Separately, the silent two-statement parse of
   `… {…} 'name` (`m2`, `m3`) deserves a ruling of its own.
4. Treat row sugar (D) as the follow-on that actually eases construction.

### Decisions for the owner

- [ ] Q-a. Is `{value, table, 'lookup}$` acceptable in place of `value table 'lookup$`? If the
  concatenation spelling matters: is `({value} {table} {'lookup})$` enough, or should the parser accept
  a bare `'name` constituent (the table must still be wrapped, or it is flattened)?
- [ ] Q-b. Order: `{value, table, 'lookup}` or `{table, value, 'lookup}`?
- [ ] Q-c. A miss is NK in A. Keep? Is "last row `key = n`" an acceptable default, given it fails with
  `@rows` outside (`n2`) and with a quoted key (`n1`) — or is a named default row wanted (D)?
- [ ] Q-d. Names: `key`/`value`, `'lookup`, `'cond`? A program with its own `'lookup` becomes
  unsteppable once system.foo defines one.
- [ ] Q-e. Is roughly half the reachable recursion depth acceptable until the stepper's limits change?
- [ ] Q-f. Duplicate keys: first wins, silently?
- [ ] Q-g. Should `x =$ {3} {3} 'eq` remain two statements without complaint?

### What I could not determine

- Why, in the function-brane helper, a row naming `on` or `pad` is captured by the helper while a row
  naming `t` is not (`j2`: `b = 5`), and why `i2_fn_form_capture` gave `11`. Not traced.
- The cause of the depth cost (hypothesis above). Only the pass/alarm boundary was measured.
- Anything under D marked "not run"; fibonacci in form C.
- Behavior with `'lookup` truly inside the built system brane (simulated only, `m5`).

### Test cases that would pin the design

`x/pin_tests.foo` holds these ten as one program (with the two definitions in front); it was run and
every value below is what it printed.

```foolish
t1 = {  !! top level, hit and miss
	tbl = {key = 1; value = 10; key = 2; value = 20};
	want_20 = {2, tbl, 'lookup}$;
	want_nk = {3, tbl, 'lookup}$;           !! NK: anchored index found no match
};
t2 = {  !! in a function; a decoy at the definition must not bind
	n = 100;
	f = {
		tbl = {key = 'True; value = <<n + 1>>; key = 'False; value = <<n + 2>>};
		r = <<{{n, 0, 'eq}$, tbl, 'lookup}$>>
	};
	want_1 = ({n = 0} f)$;  want_5 = ({n = 3} f)$;
};
t3 = {  !! the unselected row is not run
	boom = 9;
	tbl = {key = 'True; value = 0; key = 'False; value = <<boom>>};
	boom = 1;
	want_0 = {'True, tbl, 'lookup}$;  want_1 = {'False, tbl, 'lookup}$;
};
t4 = {  !! count-down, quoted rows
	down = {
		tbl = {key = 'True; value = 0; key = 'False; value = <<({n = n - 1} down)$>>};
		r = <<{{n, 0, 'eq}$, tbl, 'lookup}$>>
	};
	want_0_from_0 = ({n = 0} down)$;  want_0_from_2 = ({n = 2} down)$;
};
t5 = {  !! fibonacci, no marks, table by reference
	fib_rows = {key = 'True; value = n; key = 'False; value = ({n = n - 1} fib)$ + ({n = n - 2} fib)$};
	fib = {r = {{n, 2, 'lt}$, @fib_rows, 'lookup}$};
	want_5 = ({n = 5} fib)$;
};
t6 = {  !! three-way, recursive default row keyed on the scrutinee
	f = {
		tbl = {key = 0; value = 100; key = 1; value = 200; key = n; value = <<({n = n - 1} f)$>>};
		r = <<{n, tbl, 'lookup}$>>
	};
	want_100 = ({n = 0} f)$;  want_200 = ({n = 1} f)$;  want_200_from_3 = ({n = 3} f)$;
};
t7 = {  !! 'cond: three-way, default last
	sign = {
		r = <<{{
			key = {n, 0, 'lt}$; value = 0 - 1;
			key = {n, 0, 'eq}$; value = 0;
			key = 'True;        value = 1
		}, 'cond}$>>
	};
	want_m1 = ({n = 0 - 5} sign)$;  want_0 = ({n = 0} sign)$;  want_1 = ({n = 9} sign)$;
};
t8 = {  !! 'cond, recursive
	down = {
		r = <<{{
			key = {n, 0, 'eq}$; value = 0;
			key = 'True;        value = <<({n = n - 1} down)$>>
		}, 'cond}$>>
	};
	want_0_from_2 = ({n = 2} down)$;
};
t9 = {  !! the concatenation spelling joins to the same brane
	tbl = {key = 1; value = 10; key = 2; value = 20};
	want_20 = ({2} {tbl} {'lookup})$;
};
t10 = { !! a waiting scrutinee waits; two lookups in one statement
	tbl = {key = 1; value = 10; key = 2; value = 20};
	waits = {nowhere, tbl, 'lookup}$;       !! stays as written
	want_30 = {1, tbl, 'lookup}$ + {2, tbl, 'lookup}$;
};
```

Negative cases worth pinning whatever is chosen (each a silent wrong value today): `f2_wrongorder`
(`20`), `e5_u12_decoy_unquoted` and `n3_unquoted_trigger_decoy` (`7`), `c4_concat_escape` (`666`),
`h1_positional_pairs` (`2`), `m2`/`m3` (a statement split in two).

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-sonnet-5-5
**Changes**: Quotes of the step-cap banner and alarm now read the texts without the step number (FOOP-37 §11, the owner's ruling of 2026-12-29). See `git log` for earlier entries.
