# FOOP-37 — the pre-existing cases the agent re-checked

Companion to [FOOP-37.md](FOOP-37.md) §13. Under the two-phase rule (FOOP-37 ruling R6: the agent checks,
the human verifies) **the agent has re-checked each case below and signed `checked`**. Each still has its
previous human-signed `verified/` twin, untouched; `einmo_gate_verified` is red for them until the human
verifies. `-` lines are the previous OUTPUT, `+` lines the OUTPUT now in `checked/`.

Paths, from the worktree `/yolo/foolish/.claude/worktrees/foop-37-deferral-by-use-case`:

- input: `foolish-ubca2/einmo_suite/input/<case>.foo`
- what the agent signed: `foolish-ubca2/einmo_suite/checked/<case>.foo.einmo`
- what the human last signed: `foolish-ubca2/einmo_suite/verified/<case>.foo.einmo`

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

- [ ] Verify. Agent's reason for accepting: It is the rule recorded in FOOP-07 and needed by FOOP-37 §4.
      The case's statement names
      (`not_found`, …) still read correctly: nothing was found.

## B2 — `foop/42/humanizing_sequencer_formatting_exhaustive_aka_hfs`

**Rule:** Same rule as above, one statement.

```diff
-  anchoredˍlookupˍfail = braneˍwithˍstuff?noˍsuchˍfield;  !! NK: anchored search found no match
   braneˍwithˍstuff = {
     fieldˍa = 10;
     fieldˍb = 20
   };
+  anchoredˍlookupˍfail = braneˍwithˍstuff?noˍsuchˍfield;  !! NK: anchored search found no match
```

**The input was edited**: the statement `anchored_lookup_fail=brane_with_stuff?no_such_field;` moved from
the line above `brane_with_stuff={field_a=10;field_b=20};` to the line below it.

`anchored_lookup_fail = brane_with_stuff?no_such_field` is written one line BEFORE `brane_with_stuff` is
defined, so its anchor is a name not yet found, not a brane lacking the field.

- [ ] Verify: the case means a lookup that fails on an existing brane, so the input now defines the brane
      first. Left where it was, the statement would have rendered with no annotation, waiting.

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

- [ ] Verify. Agent's reason for accepting: The signed rendering was wrong text for the program.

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

- [ ] Verify. Agent's reason for accepting: the SF is what was written and its value is unchanged. If the
      suite should show the value there instead, that is a change to the renderer, not the evaluator.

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

- [ ] Verify (this is the Q4 decision). This case is exactly the behaviour M3 changes. If M3 stands,
      accept. If a bare
      reference must un-quote what is inside the brane it copies, M3 is wrong and the counting program
      needs another rule.

## B6 — `misc/concat_sf_f_more`

**Rule:** Statements resolve inside the joined brane (FOOP-37 §7). **A value changes: `oo` is `-116`, was
`-54`.**

```diff
-  oo = -54
+  oo = -116
```

`o = f1 <f2> <<f3>>`. **Two** statements of the joined brane change, not one, and both are needed to
reach `-116` (corrected 2026-12-18 after the independent review; the first write-up named only the
second). The joined brane's lines, read with `o#0`, `o#1`, `o#2` added to the program:

```diff
   line 0 (f1's b)   -24      unchanged
   line 1 (f1's a)   -53      unchanged
-  line 2 (f2's b)   -34
+  line 2 (f2's b)   -60
-  line 3 (f3's c)   -54      = oo
+  line 3 (f3's c)   -116     = oo
```

1. **`f2`'s `b = <<x+z>> + <a + <<b>> + <c> >`.** The `<<b>>` written inside the SF now binds in the
   joined brane, to line 0 (`-24`): `-40 + (1 + -24 + 3) = -60`. Before, it was un-quoted where `<f2>`
   was resolved and found the OUTER `b = 2`: `-40 + (1 + 2 + 3) = -34`.
2. **`f3`'s `c = <a + <<b + <x + y + z> >> + <c> >`.** Its `<<b + …>>` likewise binds in the joined
   brane and finds the nearest `b` there, which is line 2 — now `-60`:
   `1 + (-60 + -60) + 3 = -116`. Before: `1 + (2 + -60) + 3 = -54`.

With only the second change (line 2 still `-34`) the result would be `-90`; the signed `-116` rests on
both.

- [ ] Verify (a signed VALUE changes). By the rule you stated on 2026-12-15 (`{a=1, {a=-1}{b=2, c=a}}`
      gives `c =
      -1`) the new value is the right one, and the old value was an instance of the wrong-neighbour
      defect. But it is a signed numeric result, so it should not change on my reading alone.

## B7–B12 — the out-of-bounds unanchored `#-N` (ruling R7, 2026-12-17)

**Rule:** "`#-N` is econstanic" (human, 2026-12-17; FOOP-37 §10, R7, reversing R1). An unanchored `#-N`
that runs off the front of its brane has missed, as an unanchored name misses: it settles ECONSTANIC,
not NK. An ECONSTANIC statement renders as written with no annotation, and a result that has not
concluded renders as the written search.

The agent re-checked each line below under R6 and signed `checked`. Each `misc/` case still has its
previous human-signed `verified/` twin, untouched.

### B7 — `misc/seek_beyond_start` (`{a=1; c=#-99;}`)

```diff
-  c = #-99  !! NK: unknown
+  c = #-99
```

`#-99` from the second statement runs off the front. It was NK; it is now a miss.

- [ ] Verify. Agent's reason: exactly the ruling; the statement still renders as written.

### B8 — `misc/seek_negative_clamping` (`{a=1,b=2; c=#-99;}`)

```diff
-  c = #-99  !! NK: unknown
+  c = #-99
```

- [ ] Verify. Agent's reason: as B7. The case's name says "clamping"; there is none — the index misses,
      it is not clamped to the first statement — which was already true before.

### B9 — `misc/unanchored_seek_large_negative` (`{a=1; b=2; c=3; d=#-100;}`)

```diff
-  d = #-100  !! NK: unknown
+  d = #-100
```

- [ ] Verify. Agent's reason: as B7.

### B10 — `misc/nested_brane_boundary` (`{a = 1; b = {c = #-1; d = 2; e = #-1}; f = #-1;}`)

```diff
-    c = #-1;  !! NK: unknown
+    c = #-1;
     d = 2;
     e = 2
   };
-  f = {
-    c = #-1;  !! NK: unknown
-    d = 2;
-    e = 2
-  }
+  f = #-1
```

`c` is the first statement of `b`, so its `#-1` runs off the front of `b` (an index does not leave its
brane): now a miss. `f = #-1` finds `b` and takes a copy of it. Before, the copy held an NK `c`, which
nothing runs again, so `f` was a finished brane and rendered as one. Now the copy's `c` runs again,
misses again, and `f` has not concluded — so it renders as the written search, as every unconcluded
result does. `b` itself still shows `d = 2; e = 2`.

- [ ] Verify. Agent's reason: follows from the ruling plus the existing rendering rule for unconcluded
      results. **A doubt, not blocking:** the old output showed the reader that `f` is `b`; the new one
      shows only `#-1`. That is the general price of rendering unconcluded results as written, now
      paid here.

### B11 — `misc/seek_across_nested_brane_boundary` (`{a = 1; b = 2; inner = {x = #-1}; c = #-1;}`)

```diff
-    x = #-1  !! NK: unknown
+    x = #-1
   };
-  c = {
-    x = #-1  !! NK: unknown
-  }
+  c = #-1
```

- [ ] Verify. Agent's reason: as B10 — `x` misses, and `c`, a copy of `inner`, has not concluded.

### B12 — `foop/37/u09_partial_positional` (this FOOP's own case; **input edited**)

The statement `want_nk` was renamed `want_6` and the comment rewritten: the case used to assert that
positional partial application is NK under R1, and R7 reverses exactly that.

```diff
   inc = {
     1;
-    r = #-2 + 1  !! NK: operator nk
+    r = #-2 + 1
   };
-  wantˍnk =$ {5; 1; r = #-2 + 1}  !! NK: operator nk
+  wantˍ6 = 6
```

`{1} add` joins one statement in front of `r = #-2 + #-1`: `#-1` is `1`, `#-2` misses and waits. Joined
behind `{5}`, `#-2` counts again and finds `5`: 5 + 1.

- [ ] Verify. Agent's reason: the ruling's direct consequence. No `verified/` twin exists for this case.

## B13 — `foop/62/infinite_loop`, and the input comment of `foop/37/x01_self_mention_waits`

The owner ruled (2026-12-29, `docs/todo/async-fvm/design-iteration-1.md` Q3) that the step limit is not part
of the language and its number is not printed. The banner of a program that never settles changes; nothing
else in the OUTPUT does.

```diff
-!! This Foolish program did not complete stepping within the limit of 9999 steps !!
+!! This Foolish program did not complete stepping within the step budget !!
 {
   f1 = {
     f1
   };
   stuck = f1  !! BRANING
 }
```

The alarm reason it renders from changed the same way (`Iteration exceeded 9999` to `step budget exhausted`).
The `verified/` twin of `foop/62/infinite_loop` still has the old banner; the human must re-verify it.

`foop/37/x01_self_mention_waits` has no banner in its OUTPUT. Its INPUT comment quoted the old alarm
(`looped: ALARM Iteration exceeded 9999.`); the comment would now be false, so it reads `looped: ALARM step
budget exhausted.` The OUTPUT is unchanged. No `verified/` twin exists for it. The cases `misc/large_numbers`,
`arith/overflow` and `euler/c06_digit_sum` only matched `9999` as digits of unrelated literals and did not
move.

- [ ] Verify. Agent's reason: text-only change of the banner; the program, its brane and its `!! BRANING`
  note are identical.

## Last Updated

**Date**: 2026-12-29
**Updated By**: Claude Code / claude-fable-5-2
**Changes**: B13 added (the step-limit number is no longer printed). Before: B6 (`misc/concat_sf_f_more`) completed after the independent review: both statements of
the joined brane that move are shown (`-34` → `-60` and `-54` → `-116`), each with its cause; the earlier
text gave only the second. B1–B5 and B7–B12 unchanged.
