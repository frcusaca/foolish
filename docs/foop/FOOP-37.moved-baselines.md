# FOOP-37 — the six signed baselines that move

Companion to [FOOP-37.md](FOOP-37.md) §13. Each case below has a human-signed `verified/` twin. **None is
promoted by the agent.** For each: what changed, why, and a recommendation. `-` lines are the signed
`checked/` OUTPUT, `+` lines the OUTPUT on branch `claude/foop-37-deferral-by-use-case-1346c51b`.

To see any of them whole: `foolish-ubca2/einmo_suite/checked/<case>.foo.einmo` against
`foolish-ubca2/einmo_suite/output/<case>.foo.einmo`.

## B1 — `misc/anchored_search_constanic_on_constanic`

**Rule:** A search over a waiting anchor waits (FOOP-37 §8; FOOP-07 §4.2, row 2).

```diff
-  notˍfound = b?γ;  !! NK: anchored search found no match
-  alsoˍnotˍfound =^ b?z;  !! NK: anchored index found no match
-  stillˍnotˍfound =$ b?z;  !! NK: anchored index found no match
-  yetˍnotˍfound = b?w  !! NK: anchored search found no match
+  notˍfound = b?γ;
+  alsoˍnotˍfound =^ b?z;
+  stillˍnotˍfound =$ b?z;
+  yetˍnotˍfound = b?w
```

`b` is not defined anywhere in this program, so `b?γ`, `b.z^`, `b.z$` and `b.w` never scanned anything.
Before, each was NK ("anchored search found no match"); now each waits. This is the outcome FOOP-07 §4.2
already specifies for an ECONSTANIC anchor.

- [ ] **Accept.** It is the rule recorded in FOOP-07 and needed by FOOP-37 §4. The case's statement names
      (`not_found`, …) still read correctly: nothing was found.

## B2 — `foop/42/humanizing_sequencer_formatting_exhaustive_aka_hfs`

**Rule:** Same rule as above, one statement.

```diff
-  anchoredˍlookupˍfail = braneˍwithˍstuff?noˍsuchˍfield;  !! NK: anchored search found no match
+  anchoredˍlookupˍfail = braneˍwithˍstuff?noˍsuchˍfield;
```

`anchored_lookup_fail = brane_with_stuff?no_such_field` is written one line BEFORE `brane_with_stuff` is
defined, so its anchor is a name not yet found, not a brane lacking the field.

- [ ] **Accept**, or — if this line is meant to show a field missing from an existing brane — move it
      below the definition of `brane_with_stuff`, where it is NK before and after. That is an input change
      for the human to make.

## B3 — `foop/33/creation/referential_equality`

**Rule:** Renderer correction (FOOP-37 §12, defect P). No value changes.

```diff
-  crossˍsame = ba~=bb?v;
-  crossˍsame = bb~=bb?v;
+  crossˍsame = ba~=(bb?v);
+  crossˍsame = bb~=(bb?v);
-  crossˍdiff = bc~=bd?v;  !! NK: anchored search found no match
-  crossˍdiff = bd~=bd?v
+  crossˍdiff = bc~=(bd?v);  !! NK: anchored search found no match
+  crossˍdiff = bd~=(bd?v)
```

The source is `cross_same = ba~=(bb.v)`. The signed text `ba~=bb?v` parses as `(ba~=bb)?v`, a different
program. The new text `ba~=(bb?v)` parses to the source's tree.

- [ ] **Accept.** The signed rendering was wrong text for the program.

## B4 — `foop/13/concat_brane_nested_shadowed_resolution`

**Rule:** An SF arrives in the joined brane as written and is rendered as written (M5). No value changes.

```diff
-    y = 111;
+    y = <grabˍshadow>;
-    g2 = 101;
+    g2 = <grabˍpˍao>;
```

`{y = <grab_shadow>}` is a bare brane constituent. Before, the join's copy threw the SF away and the bare
search's value `111` was shown. Now the SF survives the copy, finds `grab_shadow` in the joined brane, and
the statement renders as it was written. Measured on both builds by reading the values back: `extended.y`
is `111` and `extended.g2` is `101`, before and after.

- [ ] **Accept**, unless the suite should show the value there; in that case the renderer, not the
      evaluator, is what to change.

## B5 — `misc/complex_sff_in_nested_brane`

**Rule:** M3: a quote inside a nested brane waits for that brane.

```diff
-  {
-    c = 3;
-    3
-  }
+  inner
```

`inner = {c = <<a+b>>; c}; inner;`. Before, the bare reference `inner;` copied the brane and un-quoted `c`
on the way, giving `{c = 3; 3}`. Now the copy leaves `c = <<a+b>>` quoted, so the copied brane is still
waiting and renders as the reference `inner`. Inside `inner` itself the second statement `c` is still `3`.

- [ ] **Depends on Q4.** This case is exactly the behaviour M3 changes. If M3 stands, accept. If a bare
      reference must un-quote what is inside the brane it copies, M3 is wrong and the counting program
      needs another rule.

## B6 — `misc/concat_sf_f_more`

**Rule:** Statements resolve inside the joined brane (FOOP-37 §7). **A value changes: `oo` is `-116`, was
`-54`.**

```diff
-  oo = -54
+  oo = -116
```

`o = f1 <f2> <<f3>>`, and `f3 = {c = <a + <<b + <x + y + z> >> + <c> >}`. The joined brane's lines are `b
= -24; a = -53; b = -60; c = …`. In `c`, the quoted `b` is un-quoted at the join. Before, it was un-quoted
earlier — when `<<f3>>` was resolved, before the join — and found the OUTER `b = 2`: `1 + (2 + -60) + 3 =
-54`. Now it is un-quoted in the joined brane and finds the nearest `b` there, `-60`: `1 + (-60 + -60) + 3
= -116`.

- [ ] **Needs your decision.** By the rule you stated on 2026-12-15 (`{a=1, {a=-1}{b=2, c=a}}` gives `c =
      -1`) the new value is the right one, and the old value was an instance of the wrong-neighbour
      defect. But it is a signed numeric result, so it should not change on my reading alone.

## Last Updated

**Date**: 2026-12-16
**Updated By**: Claude Code / claude-fable-5-2
**Changes**: Created, for the human's review of the baselines FOOP-37 moves.
