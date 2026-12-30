#!/usr/bin/env python3
"""Generator of DEEP recursive Foolish programs with a Python model of the expected value.

usage: gen.py SEED OUTDIR [shape,shape,...] [--its 20,50,...] [--variants N]
Writes OUTDIR/<id>.foo and OUTDIR/manifest.jsonl (id, shape, variant, its, expected {name: text}).

`its` is the number of iterations (calls nested in each other) the MODEL counts for the program; each call nests
about 5-6 path levels in the stepper, so the old depth cap of 100 is crossed at about 16-20 iterations.
Everything is fixed by (SEED, shape, variant, its): no clock, no global random state.
"""
import json, os, random, sys

PRE = "\t'cond = <<#-1~key=('True)&#1>>;\n\t'mod = <<#-2 - #-2 / #-1 * #-1>>;\n"
I64 = (1 << 63) - 1
LADDER = (list(range(1, 27)) + [30, 40, 50, 75] + list(range(95, 111)) + [120, 150, 200, 300, 400, 600, 800,
          1000, 1500, 2000])


def T(b):
    return "'True" if b else "'False"


def tmod(a, b):
    return a - int(a / b) * b if abs(a) < 2 ** 52 else a - (abs(a) // abs(b)) * abs(b) * (1 if a * b > 0 else -1)


def fibn(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


def collatz_steps(s):
    c = 0
    while s != 1:
        s = s // 2 if s % 2 == 0 else 3 * s + 1
        c += 1
    return c


_COLL = {}


def collatz_start(target, rnd):
    if not _COLL:
        for s in range(2, 400000):
            _COLL.setdefault(collatz_steps(s), []).append(s)
    k = min(_COLL, key=lambda c: (abs(c - target), c))
    return rnd.choice(_COLL[k]), k


# ---- shapes: f(it, v, rnd) -> (statements, expected dict, model iteration count) or None when the shape cannot
# ---- reach `it` iterations.  Statements are tab-indented and end without a result of their own: they define
# ---- the functions and `r0 = ...` calls.

def down(it, v, rnd):
    rows = "\tdownrows = {\n\t\tkey = 'True; value = 0;\n\t\tkey = 'False; value = %s\n\t};\n"
    if v == 0:
        s = rows % "({n = n - 1} down)$" + "\tdown = {r = @downrows~key=({n, 0, 'eq}$)&#1};\n"
        s += "\tr0 = ({n = %d} down)$;\n" % it
    elif v == 1:
        s = rows % "({p - 1} down)$" + "\tdown = {@p = #-1; r = @downrows~key=({p, 0, 'eq}$)&#1};\n"
        s += "\tr0 = ({%d} down)$;\n" % it
    elif v == 2:   # table kept inside the function, quoted
        s = ("\tdown = {\n\t\ttbl = {key = 'True; value = <<0>>; key = 'False; value = <<({n = n - 1} down)$>>};\n"
             "\t\tr = <<tbl~key=({n, 0, 'eq}$)&#1>>\n\t};\n\tr0 = ({n = %d} down)$;\n" % it)
    elif v == 3:   # a wrapper function calls down: function inside a function call chain
        s = rows % "({n = n - 1} down)$" + "\tdown = {r = @downrows~key=({n, 0, 'eq}$)&#1};\n"
        s += "\twrap = {r = ({n = n} down)$};\n\tr0 = ({n = %d} wrap)$;\n" % it
    elif v == 4:   # a function named down inside outer shadows the top-level one
        s = rows % "({n = n - 1} down)$" + "\tdown = {r = @downrows~key=({n, 0, 'eq}$)&#1};\n"
        s += ("\touter = {\n\t\tdown = {r = @downrows~key=({n, 0, 'eq}$)&#1};\n"
              "\t\tr = <<({n = n} down)$>>\n\t};\n\tr0 = ({n = %d} outer)$;\n" % it)
    else:          # an alias of the function inside outer
        s = rows % "({n = n - 1} down)$" + "\tdown = {r = @downrows~key=({n, 0, 'eq}$)&#1};\n"
        s += ("\touter = {\n\t\tinner = down;\n\t\tr = <<({n = n} inner)$>>\n\t};\n"
              "\tr0 = ({n = %d} outer)$;\n" % it)
    return s, {'r0': '0'}, it


def sumn(it, v, rnd):
    if v == 0:
        s = ("\tsumrows = {\n\t\tkey = 'True; value = 0;\n\t\tkey = 'False; value = n + ({n = n - 1} sum)$\n\t};\n"
             "\tsum = {r = @sumrows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({n = %d} sum)$;\n" % it)
        e = it * (it + 1) // 2
    elif v == 1:   # accumulate in the argument, ordered updates
        s = ("\tsumrows = {\n\t\tkey = 'True; value = acc;\n\t\tkey = 'False; value = "
             "({acc = acc + n; n = n - 1} sumacc)$\n\t};\n"
             "\tsumacc = {r = @sumrows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({n = %d; acc = 0} sumacc)$;\n" % it)
        e = it * (it + 1) // 2
    elif v == 2:   # the natural (trap) order: acc reads the already updated n
        s = ("\tsumrows = {\n\t\tkey = 'True; value = acc;\n\t\tkey = 'False; value = "
             "({n = n - 1; acc = acc + n} sumacc)$\n\t};\n"
             "\tsumacc = {r = @sumrows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({n = %d; acc = 0} sumacc)$;\n" % it)
        e = it * (it - 1) // 2
    else:          # positional parameters, accumulate
        s = ("\tsumrows = {\n\t\tkey = 'True; value = a;\n\t\tkey = 'False; value = ({a + k, k - 1} sumpos)$\n\t};\n"
             "\tsumpos = {@a = #-2; @k = #-2; r = @sumrows~key=({k, 0, 'eq}$)&#1};\n"
             "\tr0 = ({0, %d} sumpos)$;\n" % it)
        e = it * (it + 1) // 2
    return s, {'r0': str(e)}, it


def fibtree(it, v, rnd):
    if it > 16:
        return None
    if v == 0:
        s = ("\tfibrows = {\n\t\tkey = 'True; value = n;\n\t\tkey = 'False; value = "
             "({n = n - 1} fib)$ + ({n = n - 2} fib)$\n\t};\n"
             "\tfib = {r = @fibrows~key=({n, 2, 'lt}$)&#1};\n\tr0 = ({n = %d} fib)$;\n" % it)
    elif v == 1:
        s = ("\tfibrows = {\n\t\tkey = 'True; value = p;\n\t\tkey = 'False; value = "
             "({p - 1} fib)$ + ({p - 2} fib)$\n\t};\n"
             "\tfib = {@p = #-1; r = @fibrows~key=({p, 2, 'lt}$)&#1};\n\tr0 = ({%d} fib)$;\n" % it)
    else:
        if it > 13:
            return None
        s = ("\tfib = {\n\t\ttbl = {key = 'True; value = <<n>>; key = 'False; value = "
             "<<({n = n - 1} fib)$ + ({n = n - 2} fib)$>>};\n"
             "\t\tr = <<tbl~key=({n, 2, 'lt}$)&#1>>\n\t};\n\tr0 = ({n = %d} fib)$;\n" % it)
    return s, {'r0': str(fibn(it))}, it


def fibloop(it, v, rnd):
    M = rnd.choice([1000003, 65521, 999983, 10007])
    rows = lambda call: ("\tM = %d;\n\tfrows = {\n\t\tkey = 'True; value = a;\n\t\tkey = 'False; value = %s\n\t};\n" % (M, call))
    a, b = 0, 1
    seq = []
    for _ in range(it):
        a, b = b, (a + b) % M
    e = a
    if v == 0:    # idiom 1: one temporary
        s = rows("({t = {a + b, M, 'mod}$; a = b; b = t; k = k - 1} go)$")
        s += "\tgo = {r = @frows~key=({k, 0, 'eq}$)&#1};\n\tr0 = ({k = %d; a = 0; b = 1} go)$;\n" % it
    elif v == 1:  # idiom 2: snapshot in the function
        s = rows("({a = old.b; b = {old.a + old.b, M, 'mod}$; k = old.k - 1} go)$")
        s += ("\tgo = {old = {a = a; b = b; k = k}; r = @frows~key=({k, 0, 'eq}$)&#1};\n"
              "\tr0 = ({k = %d; a = 0; b = 1} go)$;\n" % it)
    elif v == 2:  # positional, three parameters
        s = rows("({b, {a + b, M, 'mod}$, k - 1} go)$")
        s += ("\tgo = {@a = #-3; @b = #-3; @k = #-3; r = @frows~key=({k, 0, 'eq}$)&#1};\n"
              "\tr0 = ({0, 1, %d} go)$;\n" % it)
    else:         # one temporary per name
        s = rows("({na = b; nb = {a + b, M, 'mod}$; nk = k - 1; a = na; b = nb; k = nk} go)$")
        s += "\tgo = {r = @frows~key=({k, 0, 'eq}$)&#1};\n\tr0 = ({k = %d; a = 0; b = 1} go)$;\n" % it
    return s, {'r0': str(e)}, it


def gcdsub(it, v, rnd):
    y = rnd.randint(1, 9)
    r = rnd.randrange(y) if v == 1 else 0
    x = y * (it + 1) + r
    n, a, b = 0, x, y
    while a != b:
        if a < b:
            b -= a
        else:
            a -= b
        n += 1
        if n > 20000:
            return None
    s = ("\tgr = {\n\t\tkey = 'True; value = x;\n\t\tkey = 'False; value = ({x = x; y = y} gs2)$\n\t};\n"
         "\tgs = {r = @gr~key=({x, y, 'eq}$)&#1};\n"
         "\tgr2 = {\n\t\tkey = 'True; value = ({x = x; y = y - x} gs)$;\n\t\tkey = 'False; value = "
         "({x = x - y; y = y} gs)$\n\t};\n"
         "\tgs2 = {r = @gr2~key=({x, y, 'lt}$)&#1};\n\tr0 = ({x = %d; y = %d} gs)$;\n" % (x, y))
    return s, {'r0': str(a)}, n


def gcdeuclid(it, v, rnd):
    if it > 86:
        return None
    x, y = fibn(it + 3), fibn(it + 2)   # consecutive Fibonacci numbers: it + 1 or so remainders
    n, a, b = 0, x, y
    while b:
        a, b = b, a % b
        n += 1
    rows = ("\tgrows = {\n\t\tkey = 'True; value = x;\n\t\tkey = 'False; value = %s\n\t};\n")
    if v == 0:
        s = rows % "({t = {x, y, 'mod}$; x = y; y = t} gcd)$"
        s += "\tgcd = {r = @grows~key=({y, 0, 'eq}$)&#1};\n"
    else:
        s = rows % "({x = old.y; y = {old.x, old.y, 'mod}$} gcd)$"
        s += "\tgcd = {old = {x = x; y = y}; r = @grows~key=({y, 0, 'eq}$)&#1};\n"
    s += "\tr0 = ({x = %d; y = %d} gcd)$;\n" % (x, y)
    return s, {'r0': str(a)}, n


def collatz(it, v, rnd):
    start, steps = collatz_start(it, rnd)
    s = ("\tcrows = {\n\t\tkey = 'True; value = c;\n\t\tkey = 'False; value = ({n = n; c = c} cs2)$\n\t};\n"
         "\tcr = {r = @crows~key=({n, 1, 'eq}$)&#1};\n"
         "\tcrows2 = {\n\t\tkey = 'True; value = ({n = n / 2; c = c + 1} cr)$;\n\t\tkey = 'False; value = "
         "({n = n * 3 + 1; c = c + 1} cr)$\n\t};\n"
         "\tcs2 = {r = @crows2~key=({{n, 2, 'mod}$, 0, 'eq}$)&#1};\n"
         "\tr0 = ({n = %d; c = 0} cr)$;\n" % start)
    return s, {'r0': str(steps)}, steps * 2


def digitsum(it, v, rnd):
    B = rnd.choice([2, 3, 5, 8, 10, 16])
    import math
    maxd = int(62 / math.log2(B))
    if it > maxd:
        return None
    lo = B ** (it - 1)
    s0 = rnd.randint(lo, min(B ** it - 1, I64 // 2))
    e, t = 0, s0
    while t:
        e += t % B
        t //= B
    s = ("\tdrows = {\n\t\tkey = 'True; value = acc;\n\t\tkey = 'False; value = "
         "({acc = acc + {s, %d, 'mod}$; s = s / %d} dsum)$\n\t};\n"
         "\tdsum = {r = @drows~key=({s, 0, 'eq}$)&#1};\n\tr0 = ({s = %d; acc = 0} dsum)$;\n" % (B, B, s0))
    return s, {'r0': str(e)}, it


def modpow(it, v, rnd):
    m = rnd.randint(1000, 3_000_000_000)
    b = rnd.randint(2, 999)
    if v == 0:
        e = it
        s = ("\tm = %d;\n\tprows = {\n\t\tkey = 'True; value = acc;\n\t\tkey = 'False; value = "
             "({acc = {acc * %d, m, 'mod}$; e = e - 1} pw)$\n\t};\n"
             "\tpw = {r = @prows~key=({e, 0, 'eq}$)&#1};\n\tr0 = ({e = %d; acc = 1} pw)$;\n" % (m, b, e))
        return s, {'r0': str(pow(b, e, m))}, it
    if it > 62:
        return None
    e = rnd.randint(1 << (it - 1), (1 << it) - 1)
    s = ("\tm = %d;\n\tprows = {\n\t\tkey = 'True; value = 1;\n\t\tkey = 'False; value = "
         "({h = ({e = e / 2} pw)$; e = e} pw2)$\n\t};\n"
         "\tpw = {r = @prows~key=({e, 0, 'eq}$)&#1};\n"
         "\tsrows = {\n\t\tkey = 'True; value = {{h * h, m, 'mod}$ * %d, m, 'mod}$;\n"
         "\t\tkey = 'False; value = {h * h, m, 'mod}$\n\t};\n"
         "\tpw2 = {r = @srows~key=({{e, 2, 'mod}$, 1, 'eq}$)&#1};\n"
         "\tr0 = ({e = %d} pw)$;\n" % (m, b, e))
    return s, {'r0': str(pow(b, e, m))}, it


def binrev(it, v, rnd):
    if v == 0:
        if it > 62:
            return None
        n0 = rnd.randint(1 << (it - 1), (1 << it) - 1)
        e, t = 0, n0
        while t:
            e = e * 2 + t % 2
            t //= 2
        k = 2
    else:
        if it > 18:
            return None
        n0 = rnd.randint(1 << (it - 1), (1 << it) - 1)
        e, t = 0, n0
        while t:
            e = e * 10 + t % 2
            t //= 2
        k = 10
        # decimal of the binary digits, least significant first (the reversed numeral)
    s = ("\tbrows = {\n\t\tkey = 'True; value = acc;\n\t\tkey = 'False; value = "
         "({acc = acc * %d + {n, 2, 'mod}$; n = n / 2} rev)$\n\t};\n"
         "\trev = {r = @brows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({n = %d; acc = 0} rev)$;\n" % (k, n0))
    return s, {'r0': str(e)}, it


def josephus(it, v, rnd):
    K = rnd.randint(2, 7)
    j = 0
    for i in range(2, it + 1):
        j = (j + K) % i
    s = ("\tN = %d;\n\tK = %d;\n\tjrows = {\n\t\tkey = 'True; value = j + 1;\n\t\tkey = 'False; value = "
         "({i = i + 1; j = {j + K, i, 'mod}$} jos)$\n\t};\n"
         "\tjos = {r = @jrows~key=({i, N, 'eq}$)&#1};\n\tr0 = ({i = 1; j = 0} jos)$;\n" % (it, K))
    return s, {'r0': str(j + 1)}, it


def hanoi(it, v, rnd):
    if v == 0:
        if it > 62:
            return None
        s = ("\throws = {\n\t\tkey = 'True; value = 0;\n\t\tkey = 'False; value = ({n = n - 1} h)$ * 2 + 1\n\t};\n"
             "\th = {r = @hrows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({n = %d} h)$;\n" % it)
        return s, {'r0': str(2 ** it - 1)}, it
    if it > 11:
        return None
    s = ("\throws = {\n\t\tkey = 'True; value = 0;\n\t\tkey = 'False; value = "
         "({n = n - 1} h)$ + 1 + ({n = n - 1} h)$\n\t};\n"
         "\th = {r = @hrows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({n = %d} h)$;\n" % it)
    return s, {'r0': str(2 ** it - 1)}, 2 ** it


def evenodd(it, v, rnd):
    if v == 0:
        s = ("\tevrows = {key = 'True; value = 'True; key = 'False; value = ({n = n - 1} od)$};\n"
             "\todrows = {key = 'True; value = 'False; key = 'False; value = ({n = n - 1} ev)$};\n"
             "\tev = {r = @evrows~key=({n, 0, 'eq}$)&#1};\n\tod = {r = @odrows~key=({n, 0, 'eq}$)&#1};\n"
             "\tr0 = ({n = %d} ev)$;\n\tr1 = ({n = %d} od)$;\n" % (it, it))
    else:
        s = ("\tevrows = {key = 'True; value = 'True; key = 'False; value = ({p - 1} od)$};\n"
             "\todrows = {key = 'True; value = 'False; key = 'False; value = ({p - 1} ev)$};\n"
             "\tev = {@p = #-1; r = @evrows~key=({p, 0, 'eq}$)&#1};\n"
             "\tod = {@p = #-1; r = @odrows~key=({p, 0, 'eq}$)&#1};\n"
             "\tr0 = ({%d} ev)$;\n\tr1 = ({%d} od)$;\n" % (it, it))
    return s, {'r0': T(it % 2 == 0), 'r1': T(it % 2 == 1)}, it


def twocall(it, v, rnd):
    if v == 0:    # helper sibling plus the recursive call: sum of squares
        s = ("\tsq = {r = n * n};\n\tsqrows = {\n\t\tkey = 'True; value = 0;\n\t\tkey = 'False; value = "
             "({n = n} sq)$ + ({n = n - 1} sumsq)$\n\t};\n"
             "\tsumsq = {r = @sqrows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({n = %d} sumsq)$;\n" % it)
        return s, {'r0': str(sum(k * k for k in range(it + 1)))}, it
    if v == 1:    # c(n) = c(n-1) + c(n-2) + 1, c(0) = c(1) = 1: tree recursion
        if it > 14:
            return None
        c = [1, 1]
        for k in range(2, it + 1):
            c.append(c[-1] + c[-2] + 1)
        s = ("\tcrows = {\n\t\tkey = 'True; value = 1;\n\t\tkey = 'False; value = "
             "({n = n - 1} cnt)$ + ({n = n - 2} cnt)$ + 1\n\t};\n"
             "\tcnt = {r = @crows~key=({n, 2, 'lt}$)&#1};\n\tr0 = ({n = %d} cnt)$;\n" % it)
        return s, {'r0': str(c[it])}, 2 * c[it]
    if it > 11:   # f(n) = f(n-1) + f(n-1), f(0) = 1
        return None
    s = ("\tfrows = {\n\t\tkey = 'True; value = 1;\n\t\tkey = 'False; value = "
         "({n = n - 1} f)$ + ({n = n - 1} f)$\n\t};\n"
         "\tf = {r = @frows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({n = %d} f)$;\n" % it)
    return s, {'r0': str(2 ** it)}, 2 ** it


def factmod(it, v, rnd):
    M = rnd.choice([1000003, 65521, 999983, 2147483647])
    e = 1
    for k in range(1, it + 1):
        e = e * k % M
    if v == 0:
        s = ("\tM = %d;\n\tfrows = {\n\t\tkey = 'True; value = acc;\n\t\tkey = 'False; value = "
             "({acc = {acc * n, M, 'mod}$; n = n - 1} fact)$\n\t};\n"
             "\tfact = {r = @frows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({n = %d; acc = 1} fact)$;\n" % (M, it))
    else:
        s = ("\tM = %d;\n\tfrows = {\n\t\tkey = 'True; value = a;\n\t\tkey = 'False; value = "
             "({{a * k, M, 'mod}$, k - 1} fact)$\n\t};\n"
             "\tfact = {@a = #-2; @k = #-2; r = @frows~key=({k, 0, 'eq}$)&#1};\n\tr0 = ({1, %d} fact)$;\n" % (M, it))
    return s, {'r0': str(e)}, it


def nested2(it, v, rnd):
    """A recursion through a lookup-table row inside a function inside a function (quoted tables)."""
    if v == 0:
        s = ("\touter = {\n\t\tinner = {\n\t\t\ttbl = {key = 'True; value = <<acc>>; key = 'False; value = "
             "<<({acc = acc + n; n = n - 1} inner)$>>};\n"
             "\t\t\tr = <<tbl~key=({n, 0, 'eq}$)&#1>>\n\t\t};\n"
             "\t\tr = <<({n = n; acc = 0} inner)$>>\n\t};\n\tr0 = ({n = %d} outer)$;\n" % it)
    else:
        s = ("\tinner = {\n\t\ttbl = {key = 'True; value = <<acc>>; key = 'False; value = "
             "<<({acc = acc + n; n = n - 1} inner)$>>};\n"
             "\t\tr = <<tbl~key=({n, 0, 'eq}$)&#1>>\n\t};\n"
             "\touter = {r = <<({n = n; acc = 0} inner)$>>};\n\tr0 = ({n = %d} outer)$;\n" % it)
    return s, {'r0': str(it * (it + 1) // 2)}, it


def ack(it, v, rnd):
    """Ackermann with m fixed at v + 1 and n = it: the recursive call is an ARGUMENT of the outer call."""
    import sys
    sys.setrecursionlimit(1000000)
    m0 = v + 1
    if (m0 == 3 and it > 6) or (m0 == 2 and it > 40):
        return None
    calls = [0]

    def a(m, n):
        calls[0] += 1
        if m == 0:
            return n + 1
        if n == 0:
            return a(m - 1, 1)
        return a(m - 1, a(m, n - 1))
    e = a(m0, it)
    s = ("\tarows = {key = 'True; value = n + 1; key = 'False; value = ({m = m; n = n} a2)$};\n"
         "\ta = {r = @arows~key=({m, 0, 'eq}$)&#1};\n"
         "\ta2rows = {\n\t\tkey = 'True; value = ({n = 1; m = m - 1} a)$;\n"
         "\t\tkey = 'False; value = ({n = ({m = m; n = n - 1} a)$; m = m - 1} a)$\n\t};\n"
         "\ta2 = {r = @a2rows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({m = %d; n = %d} a)$;\n" % (m0, it))
    return s, {'r0': str(e)}, calls[0]


def cyc3(it, v, rnd):
    """Three functions calling each other in a ring; the one that meets n = 0 answers its own number."""
    s = ""
    for i, nm in enumerate(('fa', 'fb', 'fc')):
        nxt = ('fb', 'fc', 'fa')[i]
        if v == 0:
            s += ("\t%srows = {key = 'True; value = %d; key = 'False; value = ({n = n - 1} %s)$};\n"
                  "\t%s = {r = @%srows~key=({n, 0, 'eq}$)&#1};\n" % (nm, i + 1, nxt, nm, nm))
        else:
            s += ("\t%srows = {key = 'True; value = %d; key = 'False; value = ({p - 1} %s)$};\n"
                  "\t%s = {@p = #-1; r = @%srows~key=({p, 0, 'eq}$)&#1};\n" % (nm, i + 1, nxt, nm, nm))
    s += "\tr0 = ({%s%d} fa)$;\n" % ('' if v else 'n = ', it)
    return s, {'r0': str(it % 3 + 1)}, it


def tabsum(it, v, rnd):
    """Recursion whose body reads a long data table by key (a lookup row per level)."""
    if it > 1000:
        return None
    vals = [rnd.randint(-50, 99) for _ in range(it + 1)]
    rows = "".join("\t\tkey = %d; value = %s;\n" % (k, ("0 - %d" % -x) if x < 0 else x) for k, x in enumerate(vals))
    rows = rows.rstrip(";\n") + "\n"
    if v == 0:
        s = ("\tdata = {\n%s\t};\n\tsrows = {\n\t\tkey = 'True; value = 0;\n\t\tkey = 'False; value = "
             "@data~key=(n)&#1 + ({n = n - 1} ts)$\n\t};\n"
             "\tts = {r = @srows~key=({n, 0, 'lt}$)&#1};\n\tr0 = ({n = %d} ts)$;\n" % (rows, it))
        return s, {'r0': str(sum(vals))}, it
    # the lookup is in a sibling function called from the recursive row
    s = ("\tdata = {\n%s\t};\n\tget = {r = @data~key=(n)&#1};\n\tsrows = {\n\t\tkey = 'True; value = 0;\n"
         "\t\tkey = 'False; value = ({n = n} get)$ + ({n = n - 1} ts)$\n\t};\n"
         "\tts = {r = @srows~key=({n, 0, 'lt}$)&#1};\n\tr0 = ({n = %d} ts)$;\n" % (rows, it))
    return s, {'r0': str(sum(vals))}, it


def nest(it, v, rnd):
    """Recursion that BUILDS a brane nested `it` deep ({x = {x = ... {leaf = 7}}}); the value the renderer and
    the copy and search code must hold.  The check `nest` is the number of `x = {` lines printed (run.py)."""
    mk = ("\tmkrows = {\n\t\tkey = 'True; value = {leaf = 7};\n\t\tkey = 'False; value = {x = ({n = n - 1} mk)$}\n\t};\n"
          "\tmk = {r = @mkrows~key=({n, 0, 'eq}$)&#1};\n")
    if v == 0:
        return mk + "\tr0 = ({n = %d} mk)$;\n" % it, {'nest': str(it)}, it
    if v == 1:    # a copy of the deep value, and a copy of the copy
        return (mk + "\tc = ({n = %d} mk)$;\n\tr0 = c;\n\tr1 = r0;\n" % it), {'nest': str(3 * it)}, it
    if it > 300:
        return None
    # v2: walk down the deep brane one level per call, passing the brane as an argument
    s = (mk + "\tdeep = ({n = %d} mk)$;\n"
         "\twrows = {key = 'True; value = b.leaf; key = 'False; value = ({b = b.x; n = n - 1} walk)$};\n"
         "\twalk = {r = @wrows~key=({n, 0, 'eq}$)&#1};\n\tr0 = ({b = deep; n = %d} walk)$;\n" % (it, it))
    return s, {'r0': '7', 'nest': str(it)}, it


def marks(it, v, rnd):
    """The same deep recursions called through marks and aliases: `<f>`, `alias = <f>`, `alias = f`, a UFM around
    the call, and a name redefined AFTER the call.  v = 2 * call style + kind (0 down, 1 sum)."""
    style, kind = divmod(v, 2)
    val = "0" if kind == 0 else "n + ({n = n - 1} f)$"
    e = 0 if kind == 0 else it * (it + 1) // 2
    s = ("\tfrows = {\n\t\tkey = 'True; value = 0;\n\t\tkey = 'False; value = %s\n\t};\n"
         "\tf = {r = @frows~key=({n, 0, 'eq}$)&#1};\n" % (val.replace("({n = n - 1} f)$", "({n = n - 1} f)$")))
    if kind == 0:
        s = s.replace("({n = n - 1} f)$", "({n = n - 1} f)$")
        s = s.replace("value = 0\n", "value = ({n = n - 1} f)$\n")
    call = ["\talias = <f>;\n\tr0 = ({n = %d} alias)$;\n", "\tr0 = (<<<{n = %d} f>>>)$;\n",
            "\tr0 = ({n = %d} <f>)$;\n", "\talias = f;\n\tr0 = ({n = %d} alias)$;\n",
            "\tlater = 7;\n\tr0 = ({n = %d} f)$;\n\tn = 5;\n"][style]
    return s + call % it, {'r0': str(e)}, it


SHAPES = {   # name: (function, number of variants)
    'down': (down, 6), 'sum': (sumn, 4), 'fibtree': (fibtree, 3), 'fibloop': (fibloop, 4),
    'gcdsub': (gcdsub, 2), 'gcdeuclid': (gcdeuclid, 2), 'collatz': (collatz, 1), 'digits': (digitsum, 1),
    'modpow': (modpow, 2), 'binrev': (binrev, 2), 'josephus': (josephus, 1), 'hanoi': (hanoi, 2),
    'evenodd': (evenodd, 2), 'twocall': (twocall, 3), 'factmod': (factmod, 2), 'nested2': (nested2, 2),
    'ack': (ack, 3), 'cyc3': (cyc3, 2), 'tabsum': (tabsum, 2),
    'nest': (nest, 3), 'marks': (marks, 10),
}
MAX_MODEL_ITS = 60000   # (counted in the shape's own calls)     # model iteration count above which a program is not written (steps stay near 2 M)


def build(seed, shape, v, it):
    fn, _ = SHAPES[shape]
    rnd = random.Random("%d/%s/%d/%d" % (seed, shape, v, it))
    r = fn(it, v, rnd)
    if r is None:
        return None
    body, exp, n = r
    if n > MAX_MODEL_ITS or any(len(str(x)) > 0 and x.lstrip('-').isdigit() and abs(int(x)) > I64 for x in exp.values()):
        return None
    return "{\n" + PRE + body + "}\n", exp, n


def main(argv):
    seed, out = int(argv[1]), argv[2]
    shapes = list(SHAPES)
    its = LADDER
    rest = argv[3:]
    while rest:
        a = rest.pop(0)
        if a == '--its':
            its = [int(x) for x in rest.pop(0).split(',')]
        elif not a.startswith('--'):
            shapes = a.split(',')
    os.makedirs(out, exist_ok=True)
    count = 0
    with open(os.path.join(out, 'manifest.jsonl'), 'w') as mf:
        for shape in shapes:
            for v in range(SHAPES[shape][1]):
                for it in its:
                    r = build(seed, shape, v, it)
                    if r is None:
                        continue
                    src, exp, n = r
                    pid = "%s-v%d-n%d-s%d" % (shape, v, it, seed)
                    with open(os.path.join(out, pid + '.foo'), 'w') as f:
                        f.write(src)
                    mf.write(json.dumps({'id': pid, 'shape': shape, 'variant': v, 'its': it, 'model_its': n,
                                         'expected': exp}) + "\n")
                    count += 1
    print(count, 'programs in', out)


if __name__ == '__main__':
    main(sys.argv)
