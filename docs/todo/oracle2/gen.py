#!/usr/bin/env python3
"""Differential-fuzzing generator for Foolish, ROUND 2 (FOOP-37 work branch).  Round 1 is docs/todo/oracle/.

Builds a small AST, emits Foolish text AND evaluates the same AST with an independent Python model
(`ev`).  Deterministic per (family, seed, index).  See docs/todo/oracle/README.md for the conventions.

AST nodes are tuples:
  ('I', n)                 integer literal            ('K', bool)  'True / 'False literal
  ('N', name)              unanchored name read       ('B', op, l, r)  + - * /   (/ truncates toward 0)
  ('C', l, r, kind)        {l, r, 'kind}$  kind in eq lt gt  -> bool
  ('Q', e) <<e>>   ('S', e) <e>   ('R', name) @name
  ('D', e, field)          e.field
  ('Call', fname, args, pos)   ({n = e; ...} f)$   (pos: args are bare, comma separated)
  ('Sel', tbl, key, byref)  [@]tbl~key=(key)&#1      tbl is ('N', name) or ('Br', stmts)
  ('Cond', rows)           {{rows}, 'cond}$   first row whose key is 'True
  ('Br', stmts)            brane literal
  ('Pos', i, n)            #-n  (the i-th positional parameter of n)
Round 2 adds: ('QL', e) <<e>> that evaluates at the READER (lazy), ('U', e) UFM <<<e>>>, ('Val', v), ('Pat', name) ?name,
  ('Cx', anchor, ctx) `anchor&~y` contexted search from a statement of the CURRENT top brane (positions, WAIT),
  ('Part', callee, args, True) positional partial application (args are bare).
A statement is [name, expr, flavour] with flavour '' | '@def' (@name = e) | '=@' (name =@ e).
"""
import random, sys, copy

LIMIT = 2 ** 63 - 1


class Unres(Exception):
    pass


class Reject(Exception):
    pass


class _NK:
    def __repr__(self):
        return 'NK'


NK = _NK()


# ----------------------------------------------------------------------------- the Python model
class Closure:
    __slots__ = ('stmts', 'defchain', 'pre', 'ppre')

    def __init__(self, stmts, defchain, pre=None, ppre=None):
        self.stmts = stmts
        self.defchain = defchain
        self.pre = pre or {}
        self.ppre = ppre or []


class Body(dict):
    """The statements of a function body being evaluated; `skip` is the function's own definition-time chain."""
    skip = ()


class Lazy:
    """A quoted statement <<e>>: it is evaluated by whoever READS it, in the reader's chain (README 'When a mark
    comes off', FOOP-37 §6 M2)."""
    __slots__ = ('expr',)

    def __init__(self, expr):
        self.expr = expr


class _WAIT:
    def __repr__(self):
        return 'WAIT'


class WaitAt:
    """A forward contexted read that landed on a statement not yet stepped.  It waits; `pos` is the statement,
    so the harness can also accept the value that statement finally has (reported apart, not as a defect)."""
    def __init__(self, pos=None, val=None):
        self.pos = pos
        self.val = val


WAIT = _WAIT()
NKMODE = False           # family i64: overflow / division by zero / out-of-range literal settle NK
SELF_NK = False         # family cs: a contexted read that lands on its own statement is NK (FOOP-37 §19b)
STRICT_MISS = True       # contexted &~ &? misses are rejected (rule not stated); family cm sets False
CUR = {'stmts': None, 'i': None, 'vals': None}


def snap(chain):
    return [dict(d) for d in chain]


def look(chain, name):
    for d in chain:
        if name in d:
            return d[name]
    raise Unres(name)


def tdiv(a, b):
    if b == 0:
        raise Reject('div0')
    q = abs(a) // abs(b)
    return q if (a >= 0) == (b > 0) else -q


def same(a, b):
    return type(a) is type(b) and a == b


def ev(e, chain, depth=0):
    if depth > 200:
        raise Reject('deep')
    t = e[0]
    if t == 'I':
        if NKMODE and e[1] > LIMIT:
            return NK
        return e[1]
    if t == 'K':
        return e[1]
    if t == 'N' or t == 'Pat':
        v = look(chain, e[1])
        if isinstance(v, Lazy):          # a quote written directly in the statement read is removed (M2)
            return ev(v.expr, chain, depth + 1)
        return v
    if t == 'Raw':
        return e[2]
    if t == 'QL':
        return Lazy(e[1])
    if t == 'Val':
        return e[1]
    if t == 'U':                         # UFM: marks off, the copy runs where the UFM stands (README, s01)
        v = ev(e[1], chain, depth + 1)
        if isinstance(v, Closure):
            ns = [[s_[0], ('Val', ev(s_[1][1], chain, depth + 1)), s_[2]] if s_[1][0] == 'QL' else s_
                  for s_ in v.stmts]
            return Closure(ns, v.defchain, v.pre, v.ppre)
        return v
    if t == 'B':
        a = ev(e[2], chain, depth + 1)
        b = ev(e[3], chain, depth + 1)
        if NKMODE and (a is NK or b is NK):
            return NK
        if not (type(a) is int and type(b) is int):
            raise Reject('type')
        if NKMODE and e[1] == '/' and b == 0:
            return NK
        r = a + b if e[1] == '+' else a - b if e[1] == '-' else a * b if e[1] == '*' else tdiv(a, b)
        if NKMODE:
            return r if -2 ** 63 <= r <= LIMIT else NK
        if abs(r) > LIMIT:
            raise Reject('big')
        return r
    if t == 'C':
        a = ev(e[1], chain, depth + 1)
        b = ev(e[2], chain, depth + 1)
        if NKMODE and (a is NK or b is NK):
            return NK
        if not (type(a) is int and type(b) is int):
            raise Reject('type')
        return a == b if e[3] == 'eq' else a < b if e[3] == 'lt' else a > b
    if t in ('Q', 'S'):
        return ev(e[1], chain, depth + 1)
    if t == 'R':
        return look(chain, e[1])
    if t == 'Br':
        return Closure(e[1], snap(chain))
    if t == 'D':
        v = ev(e[1], chain, depth + 1)
        if not isinstance(v, Closure):
            raise Reject('dot')
        body = {}
        for s in v.stmts:
            body[s[0]] = ev(s[1], [body] + v.defchain, depth + 1)
        if e[2] not in body:
            raise Unres(e[2])
        r_ = body[e[2]]
        if isinstance(r_, Lazy):
            return ev(r_.expr, chain, depth + 1)
        return r_
    if t == 'Idx':
        tb = ev(e[1], chain, depth + 1)
        if not isinstance(tb, Closure):
            raise Reject('idx')
        items = []
        body = {}
        for st in tb.stmts:
            v = ev(st[1], [body] + tb.defchain, depth + 1)
            if st[0]:
                body[st[0]] = v
            items.append((st[0], v))
        r_ = search_items(items, e[2], e[3], e[4])
        if isinstance(r_, Lazy):
            return ev(r_.expr, chain, depth + 1)
        return r_
    if t == 'Part':
        f = look(chain, e[1]) if isinstance(e[1], str) else ev(e[1], chain, depth + 1)
        if not isinstance(f, Closure):
            raise Reject('callee')
        A0 = {}
        newpos = []
        for (n, a) in e[2]:
            if n is None:
                newpos.append(ev(a, [A0] + chain, depth + 1))
            else:
                A0[n] = ev(a, [A0] + chain, depth + 1)
        pre = dict(f.pre)
        pre.update(A0)
        return Closure(f.stmts, f.defchain, pre, newpos + f.ppre)
    if t == 'Mod':
        a = ev(e[1], chain, depth + 1)
        b = ev(e[2], chain, depth + 1)
        if not (type(a) is int and type(b) is int) or a < 0 or b <= 0:
            raise Reject('mod')
        return a - a // b * b
    if t == 'Call' and len(e) > 4 and e[4]:
        # A call written in a function body (FOOP-37 §7): if it concludes where the function is WRITTEN it stays
        # concluded; if it waits (a parameter, a name still missing) the copy that the call takes joins it again,
        # and then every name in it, arguments included, is looked up in the joined brane and at the call site.
        body_ = chain[0]
        try:
            return ev(e[:4], [body_] + list(body_.skip), depth + 1)
        except Unres:
            return ev(e[:4], [d for d in chain if not any(d is x for x in body_.skip)], depth + 1)
    if t == 'Call':
        f = look(chain, e[1]) if isinstance(e[1], str) else ev(e[1], chain, depth + 1)
        if not isinstance(f, Closure):
            raise Reject('callee')
        A = dict(f.pre)
        posargs = []
        for (n, a) in e[2]:
            v = ev(a, [A] + chain, depth + 1)
            if n is None:
                posargs.append(v)
            else:
                A[n] = v
        posargs = posargs + f.ppre      # the arguments of a call stand in front of those of a partial application
        body = Body()
        body.skip = f.defchain
        last = None
        for s in f.stmts:
            ex = s[1]
            if ex[0] == 'Pos':
                # `p_i = #-n` on a joined brane [args..., p_0 .. p_{n-1}]: p_i is n back from its own line
                idx = len(posargs) - ex[2] + ex[1]
                if idx < 0:
                    raise Reject('arity')      # ran off the front: waits (R7); not generated
                v = posargs[idx]
            elif ex[0] == 'QL':
                # a quote in the function's own statements is removed by the call and runs in the JOINED brane
                v = ev(ex[1], [body] + [A] + chain, depth + 1)
            else:
                v = ev(ex, [body] + f.defchain + [A] + chain, depth + 1)
            body[s[0]] = v
            last = v
        if last is None:
            raise Reject('empty')
        return last
    if t == 'Sel':
        tb = ev(e[1], chain, depth + 1)
        if not isinstance(tb, Closure):
            raise Reject('seltbl')
        k = ev(e[2], chain, depth + 1)
        if NKMODE and k is NK:
            return NK
        r_ = select(tb, chain, lambda kv: same(kv, k), depth)
        if isinstance(r_, Lazy):
            return ev(r_.expr, chain, depth + 1)
        return r_
    if t == 'Cond':
        tb = Closure(e[1], snap(chain))
        r_ = select(tb, chain, lambda kv: kv is True, depth)
        if isinstance(r_, Lazy):
            return ev(r_.expr, chain, depth + 1)
        return r_
    if t == 'Cx':
        return ev_cx(e)
    raise Reject('node ' + t)


def search_items(items, op, arg, ctx):
    n = len(items)
    pos = None
    if op in ('dot', 'q'):
        for i in range(n - 1, -1, -1):
            if items[i][0] == arg:
                pos = i
                break
    elif op == 'tilde':
        for i in range(n):
            if items[i][0] == arg:
                pos = i
                break
    elif op == 'hash':
        pos = arg if arg >= 0 else n + arg
        if not 0 <= pos < n:
            pos = None
    elif op == 'head':
        pos = 0 if n else None
    elif op == 'tail':
        pos = n - 1 if n else None
    elif op == 'veqb':
        for i in range(n - 1, -1, -1):
            if same(items[i][1], arg):
                pos = i
                break
    elif op == 'veqf':
        for i in range(n):
            if same(items[i][1], arg):
                pos = i
                break
    if pos is None:
        return NK
    for c in ctx:
        if c[0] == 'off':
            pos = pos + c[1]
            if not 0 <= pos < n:
                return NK
        elif c[0] == 'head':
            pos = 0
        elif c[0] == 'tail':
            pos = n - 1
        else:
            pos = ctx_scan(items, pos, c)
            if pos is None:
                if STRICT_MISS:
                    raise Reject('ctxmiss')
                return NK
    return items[pos][1]


def ctx_scan(items, pos, c):
    """Contexted name / value scans (FOOP-23 C.3).  The scan INCLUDES the anchor (an open question there), so a
    program in which the anchor itself would match is rejected: only the unambiguous ones are generated."""
    n = len(items)
    kind, arg = c
    if kind in ('fwd', 'bwd'):
        if items[pos][0] == arg:
            raise Reject('inclusive')
    else:
        if same(items[pos][1], arg):
            raise Reject('inclusive')
    rng = range(pos, n) if kind in ('fwd', 'fwdv') else range(pos, -1, -1)
    for i in rng:
        if (items[i][0] == arg) if kind in ('fwd', 'bwd') else same(items[i][1], arg):
            return i
    return None


def ev_cx(e):
    """`anchor&OP`: the anchor is the nearest preceding statement of the CURRENT top brane called `anchor`; OP
    scans that brane by position.  A statement AFTER the reader is stepped later: a literal integer is born
    independent (read as its value), anything else is not stepped yet and the read WAITs."""
    stmts, i, vals = CUR['stmts'], CUR['i'], CUR['vals']
    cands = [j for j in range(i) if stmts[j][0] == e[1]]
    if not cands:
        raise Unres(e[1])
    pos = cands[-1]
    n = len(stmts)
    waited = False
    for c in e[2]:
        if c[0] == 'off':
            pos = pos + c[1]
            if not 0 <= pos < n:
                return WaitAt(val=NK) if waited else NK
        elif c[0] in ('fwd', 'bwd', 'bwdv'):
            items = []
            for j in range(n):
                if j < i:
                    items.append((stmts[j][0], vals[j]))
                elif j == i:
                    items.append(('\0reader', WAIT))
                else:
                    items.append((stmts[j][0], stmts[j][1][1] if stmts[j][1][0] == 'I' else WAIT))
            if c[0] == 'bwdv' and any(vals[j] is NK for j in range(min(i, pos + 1))):
                raise Reject('nk-in-scan')        # defect D5 (docs/todo/oracle2/defects): pinned by family nv
            pos = ctx_scan(items, pos, c)
            if pos is None:
                raise Reject('ctxmiss')
        else:
            raise Reject('ctx')
        if pos == i:
            if SELF_NK:
                return WaitAt(val=NK) if waited else NK
            raise Reject('self')
        if pos > i and stmts[pos][1][0] != 'I':
            if stmts[pos][1][0] in ('Cx',):
                raise Reject('cxdep')          # a ring of readers settles NK (statement cannot read itself)
            waited = True
        if pos < i and isinstance(vals[pos], WaitAt):
            raise Reject('waitdep')
    if pos > i:
        if stmts[pos][1][0] != 'I':
            return WaitAt(pos=pos)
        return WaitAt(val=stmts[pos][1][1]) if waited else stmts[pos][1][1]
    return WaitAt(val=vals[pos]) if waited else vals[pos]


def select(tb, chain, match, depth):
    body = {}
    st = tb.stmts
    for i, s in enumerate(st):
        if s[0] == 'key':
            kv = ev(s[1], [body] + tb.defchain + [{}] + chain, depth + 1)
            if match(kv):
                if i + 1 >= len(st):
                    raise Reject('norow')
                return ev(st[i + 1][1], [body] + tb.defchain + [{}] + chain, depth + 1)
        body[s[0]] = None  # placeholder: rows never read each other
    return NK


def run_program(stmts):
    """Evaluate the top brane; returns {name: value} for names starting with 'r' + digits (results)."""
    top = {}
    out = {}
    vals = [None] * len(stmts)
    CUR.update(stmts=stmts, vals=vals)
    for i, s in enumerate(stmts):
        CUR['i'] = i
        v = ev(s[1], [top])
        vals[i] = v
        top[s[0]] = v
        if s[0] and s[0][0] == 'r' and s[0][1:].isdigit():
            out[s[0]] = v
    for k, v in list(out.items()):      # what a waiting read finally sees: the value its target ends with
        seen = 0
        while isinstance(v, WaitAt) and seen < 5:
            v, seen = (v.val if v.pos is None else vals[v.pos]), seen + 1
        if isinstance(out[k], WaitAt):
            out[k] = ('WAIT', v if not isinstance(v, WaitAt) else None)
    return out


# ----------------------------------------------------------------------------- the Foolish emitter
PREC = {'+': 1, '-': 1, '*': 2, '/': 2}


def em(e, ind=1, mini=True):
    t = e[0]
    if t == 'I':
        return str(e[1])
    if t == 'K':
        return "'True" if e[1] else "'False"
    if t == 'N':
        return e[1]
    if t == 'B':
        op = e[1]

        def side(c, right):
            s = em(c, ind, mini)
            if c[0] == 'B':
                p = PREC[c[1]]
                if (not mini) or p < PREC[op] or (right and p <= PREC[op]):
                    return '(' + s + ')'
            return s
        return side(e[2], False) + ' ' + op + ' ' + side(e[3], True)
    if t == 'C':
        return '{' + em(e[1], ind, mini) + ', ' + em(e[2], ind, mini) + ", '" + e[3] + '}$'
    if t in ('Q', 'QL'):
        return '<<' + em(e[1], ind, mini) + '>>'
    if t == 'U':
        return '<<<' + em(e[1], ind, mini) + '>>>'
    if t == 'Pat':
        return '?' + e[1]
    if t == 'Cx':
        return e[1] + ''.join(em_ctx(c) for c in e[2])
    if t == 'Val':
        return str(e[1])
    if t == 'Raw':
        return e[1]
    if t == 'S':
        return '<' + em(e[1], ind, mini) + '>'
    if t == 'R':
        return '@' + e[1]
    if t == 'D':
        return em(e[1], ind, mini) + '.' + e[2]
    if t in ('Call', 'Part'):
        if len(e) > 3 and e[3]:
            a = ', '.join(em(x[1], ind, mini) for x in e[2])
        else:
            a = '; '.join(x[0] + ' = ' + em(x[1], ind, mini) for x in e[2])
        callee = e[1] if isinstance(e[1], str) else em(e[1], ind, mini)
        if t == 'Part':
            return '{' + a + '} ' + callee
        return '({' + a + '} ' + callee + ')$'
    if t == 'Idx':
        op, arg = e[2], e[3]
        base = em(e[1], ind, mini)
        o = {'dot': '.%s' % arg, 'q': '?%s' % arg, 'tilde': '~%s' % arg, 'hash': '#%d' % (arg if isinstance(arg, int) else 0),
             'head': '^', 'tail': '$', 'veqb': '?=%s' % em(arg, ind, mini) if isinstance(arg, tuple) else '?=%s' % arg,
             'veqf': '~=%s' % arg}[op]
        cx = ''.join(em_ctx(c) for c in e[4])
        return base + o + cx
    if t == 'Mod':
        return '{' + em(e[1], ind, mini) + ', ' + em(e[2], ind, mini) + ", 'mod}$"
    if t == 'Sel':
        return ('@' if e[3] else '') + em(e[1], ind, mini) + '~key=(' + em(e[2], ind, mini) + ')&#1'
    if t == 'Cond':
        return '{' + em(('Br', e[1]), ind, mini) + ", 'cond}$"
    if t == 'Br':
        return em_brane(e[1], ind, mini)
    if t == 'Pos':
        return '#-' + str(e[2])
    raise ValueError(t)


def em_ctx(c):
    k = c[0]
    if k == 'off':
        return '&#%d' % c[1]
    if k == 'head':
        return '&^'
    if k == 'tail':
        return '&$'
    return {'fwd': '&~%s', 'bwd': '&?%s', 'fwdv': '&~=%s', 'bwdv': '&?=%s'}[k] % c[1]


def em_stmt(s, ind, mini):
    nm, ex, fl = s
    if nm == '':
        return em(ex, ind, mini)
    if fl == '@def':
        return '@' + nm + ' = ' + em(ex, ind, mini)
    if fl == '=@':
        return nm + ' =@ ' + em(ex, ind, mini)
    return nm + ' = ' + em(ex, ind, mini)


def em_brane(stmts, ind, mini):
    pad = '\t' * (ind + 1)
    body = ''.join(pad + em_stmt(s, ind + 1, mini) + ';\n' for s in stmts)
    return '{\n' + body + '\t' * ind + '}'


def emit_program(stmts, mini=True):
    return em_brane(stmts, 0, mini) + '\n'


def S(n, e, fl=''):
    return [n, e, fl]


I = lambda n: ('I', n)
N = lambda x: ('N', x)
Bn = lambda op, l, r: ('B', op, l, r)


# ----------------------------------------------------------------------------- generator helpers
class G:
    def __init__(self, rnd):
        self.r = rnd

    def const(self):
        return I(self.r.choice([0, 1, 1, 2, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12]))

    def expr(self, names, depth=2, allow_div=True):
        r = self.r
        if depth == 0 or r.random() < 0.3:
            if names and r.random() < 0.65:
                return N(r.choice(names))
            return self.const()
        op = r.choice(['+', '+', '-', '*', '*', '/'] if allow_div else ['+', '-', '*'])
        l = self.expr(names, depth - 1, allow_div)
        if op == '/':
            rr = I(r.randint(1, 5)) if r.random() < 0.75 else self.expr(names, depth - 1, allow_div)
        else:
            rr = self.expr(names, depth - 1, allow_div)
        return Bn(op, l, rr)


def try_build(rnd, build, tries=60):
    """Rejection sampling: build() -> stmts; must evaluate under the model without Reject/Unres."""
    for _ in range(tries):
        stmts = build()
        try:
            exp = run_program(stmts)
        except (Reject, Unres, RecursionError):
            continue
        if not exp:
            continue
        return stmts, exp
    return None


# ----------------------------------------------------------------------------- families
def fam_a(rnd):
    """Arithmetic over named constants: order, shadowing, outer vs inner definitions, self-update."""
    g = G(rnd)
    pool = list('abcdexyz')

    def build():
        stmts = []
        defined = []
        nres = 0
        n = rnd.randint(4, 9)
        inner_names = []
        for i in range(n):
            kind = rnd.random()
            if kind < 0.45 or not defined:
                nm = rnd.choice(pool) if (rnd.random() < 0.3 and defined) else rnd.choice(
                    [p for p in pool if p not in defined] or pool)
                stmts.append(S(nm, g.expr(defined, 2)))
                if nm not in defined:
                    defined.append(nm)
            elif kind < 0.55:
                nm = rnd.choice(defined)  # self update: reads the PREVIOUS binding
                stmts.append(S(nm, Bn(rnd.choice('+-*'), N(nm), g.expr(defined, 1))))
            elif kind < 0.75:
                bn = 'in%d' % i
                ins = []
                idef = []
                for j in range(rnd.randint(1, 3)):
                    inm = rnd.choice(pool) if rnd.random() < 0.4 else 'v%d' % j
                    ins.append(S(inm, g.expr(defined + idef, 2)))
                    if inm not in idef:
                        idef.append(inm)
                stmts.append(S(bn, ('Br', ins)))
                inner_names.append((bn, idef))
            else:
                if inner_names and rnd.random() < 0.6:
                    bn, idef = rnd.choice(inner_names)
                    ex = ('D', N(bn), rnd.choice(idef))
                    if rnd.random() < 0.5:
                        ex = Bn(rnd.choice('+-*'), ex, g.expr(defined, 1))
                else:
                    ex = g.expr(defined, 3)
                stmts.append(S('r%d' % nres, ex))
                nres += 1
        for _ in range(rnd.randint(1, 2)):
            stmts.append(S('r%d' % nres, g.expr(defined, 3)))
            nres += 1
        return stmts
    return try_build(rnd, build)


FN = ['f', 'g', 'h', 'm']
PN = ['p', 'q', 'w', 'u']
GN = list('abcxyz')


def arg_names(names, params, i):
    """Names an argument may read: not a parameter of the callee unless an EARLIER argument set it (the
    sequential rule).  A later-argument name read while still waiting is the documented STV trap
    (README 'Search to value'), which would make the oracle disagree by design."""
    return [n for n in names if n not in params] + list(params[:i])


def gen_args(rnd, g, names, params):
    return [(pp, g.expr(arg_names(names, params, i), 1, False)) for i, pp in enumerate(params)]


def fn_body(rnd, g, params, globs, callable_fns, nstat, pre='t'):
    """Body of a function: temps then r.  Free names are only params + globals bound before it."""
    names = list(params) + list(globs)
    body = []
    for j in range(nstat - 1):
        t = '%s%d' % (pre, j)
        body.append(S(t, g.expr(names, 2)))
        names.append(t)
    if callable_fns and rnd.random() < 0.45:
        fname, fpar = rnd.choice(callable_fns)
        args = gen_args(rnd, g, names, fpar)
        body.append(S('r', Bn(rnd.choice('+-*'), ('Call', fname, args, False), g.expr(names, 1, False))))
    else:
        body.append(S('r', g.expr(names, 2)))
    return body


def mk_call(rnd, g, fname, params, names, depth, fns, pos=False):
    args = []
    for i, pp in enumerate(params):
        if depth > 0 and fns and rnd.random() < 0.3:
            f2, p2 = rnd.choice(fns)
            ex = ('Call', f2, gen_args(rnd, g, names, p2), False)
            if rnd.random() < 0.5:
                ex = Bn(rnd.choice('+-'), ex, g.const())
        else:
            ex = g.expr(arg_names(names, params, i), 1, False)
        args.append((pp, ex))
    if pos:
        args = [(None, a[1]) for a in args]
    return ('Call', fname, args, pos)


def mk_arg(rnd, g, names):
    return g.expr(names, 1, False)


def fam_b(rnd):
    """Calls: 1-3 params, sibling functions, nested calls, calls in arguments.  Names defined BEFORE functions."""
    g = G(rnd)

    def build():
        stmts = []
        globs = []
        for gn in rnd.sample(GN, rnd.randint(1, 3)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        fns = []
        nf = rnd.randint(1, 3)
        for k in range(nf):
            fname = FN[k]
            params = [fname + 'p%d' % (j + 1) for j in range(rnd.randint(1, 3))]
            body = fn_body(rnd, g, params, globs, fns, rnd.randint(1, 3), fname + 't')
            stmts.append(S(fname, ('Br', body)))
            fns.append((fname, params))
        for i in range(rnd.randint(1, 4)):
            fname, params = rnd.choice(fns)
            c = mk_call(rnd, g, fname, params, globs, 2, fns)
            ex = c if rnd.random() < 0.6 else Bn(rnd.choice('+-*'), c, g.expr(globs, 1, False))
            stmts.append(S('r%d' % i, ex))
        return stmts
    return try_build(rnd, build)


def fam_b_pos(rnd):
    """Positional parameters via `@pK = #-N` (README: Choosing/Updating): ({e1, e2} f)$."""
    g = G(rnd)

    def build():
        stmts = []
        globs = []
        for gn in rnd.sample(GN, rnd.randint(1, 2)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        np_ = rnd.randint(1, 3)
        params = PN[:np_]
        body = [S(pp, ('Pos', i, np_), '@def') for i, pp in enumerate(params)]
        names = params + globs
        body.append(S('t0', g.expr(names, 2)))
        body.append(S('r', g.expr(names + ['t0'], 2)))
        stmts.append(S('f', ('Br', body)))
        for i in range(rnd.randint(1, 3)):
            args = [(None, g.expr(globs, 2, False)) for _ in params]
            stmts.append(S('r%d' % i, ('Call', 'f', args, True)))
        return stmts
    return try_build(rnd, build)


def fam_b_row(rnd):
    """Calls inside lookup-table rows, selected by a computed key; table by reference or quoted inside."""
    g = G(rnd)

    def build():
        stmts = []
        globs = []
        for gn in rnd.sample(GN, rnd.randint(1, 3)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        # a helper function first
        hp = rnd.sample(PN[1:], rnd.randint(1, 2))
        stmts.append(S('h', ('Br', fn_body(rnd, g, hp, globs, [], 2, 'ht'))))
        # the table: rows read `p` (free: the caller supplies it) and may call h
        cmpk = rnd.choice(['eq', 'lt', 'gt'])
        thr = rnd.randint(0, 6)
        names = ['p'] + globs
        callh = ('Call', 'h', gen_args(rnd, g, names, hp), False)
        v1 = callh if rnd.random() < 0.5 else g.expr(names, 2)
        v2 = g.expr(names, 2) if v1 is callh else callh
        rows = [S('key', ('K', True)), S('value', v1), S('key', ('K', False)), S('value', v2)]
        keyexpr = ('C', N('p'), I(thr), cmpk)
        if rnd.random() < 0.6:  # table outside, read by reference
            stmts.append(S('rows', ('Br', rows)))
            stmts.append(S('pick', ('Br', [S('r', ('Sel', N('rows'), keyexpr, True))])))
        else:                    # table inside the function, quoted selection
            stmts.append(S('pick', ('Br', [S('tbl', ('Br', rows)),
                                           S('r', ('Q', ('Sel', N('tbl'), keyexpr, False)))])))
        for i in range(rnd.randint(1, 4)):
            stmts.append(S('r%d' % i, ('Call', 'pick', [('p', I(rnd.randint(0, 9)))], False)))
        return stmts
    return try_build(rnd, build)


def fam_c_table(rnd):
    """Numeric-key lookup tables selected by a computed key; first duplicate wins; a miss is NK."""
    g = G(rnd)

    def build():
        stmts = []
        globs = []
        for gn in rnd.sample(GN, rnd.randint(1, 3)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        nrows = rnd.randint(2, 5)
        keys = [rnd.randint(0, 6) for _ in range(nrows)]
        rows = []
        for k in keys:
            rows.append(S('key', I(k)))
            rows.append(S('value', g.expr(globs, 2)))
        inline = rnd.random() < 0.2
        stmts.append(S('tb', ('Br', rows)))
        for i in range(rnd.randint(1, 4)):
            ke = g.expr(globs, 2, False) if rnd.random() < 0.7 else I(rnd.choice(keys))
            tbl = ('Br', rows) if inline else N('tb')
            stmts.append(S('r%d' % i, ('Sel', tbl, ke, (not inline) and rnd.random() < 0.5)))
        return stmts
    out = try_build(rnd, build)
    return out


def fam_c_cond(rnd):
    """Conditional functions: 'True/'False table, and 'cond multiway; comparisons eq lt gt on computed keys."""
    g = G(rnd)

    def build():
        stmts = [S("'cond", ('Q', ('Sel', ('Pos', 0, 1), ('K', True), False)))]
        stmts = []
        globs = []
        for gn in rnd.sample(GN, rnd.randint(0, 2)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        names = ['n'] + globs
        mode = rnd.choice(['tf', 'tf_in', 'cond'])
        keyc = lambda: ('C', g.expr(names, 1, False), g.expr(globs, 1, False) if rnd.random() < .5 else g.const(),
                        rnd.choice(['eq', 'lt', 'gt']))
        if mode == 'cond':
            rows = []
            for _ in range(rnd.randint(1, 3)):
                rows.append(S('key', keyc()))
                rows.append(S('value', g.expr(names, 2)))
            rows.append(S('key', ('K', True)))
            rows.append(S('value', g.expr(names, 2)))
            stmts.insert(0, S("'cond", ('Q', ('RAWCOND',))))
            stmts.append(S('pick', ('Br', [S('r', ('Q', ('Cond', rows)))])))
        else:
            rows = [S('key', ('K', True)), S('value', g.expr(names, 2)), S('key', ('K', False)),
                    S('value', g.expr(names, 2))]
            kx = keyc()
            if mode == 'tf':
                stmts.append(S('rows', ('Br', rows)))
                stmts.append(S('pick', ('Br', [S('r', ('Sel', N('rows'), kx, True))])))
            else:
                stmts.append(S('pick', ('Br', [S('tbl', ('Br', rows)), S('r', ('Q', ('Sel', N('tbl'), kx, False)))])))
        for i in range(rnd.randint(1, 5)):
            stmts.append(S('r%d' % i, ('Call', 'pick', [('n', I(rnd.randint(0, 9)))], False)))
        return stmts

    def build_checked():
        s = build()
        return s
    return try_build_cond(rnd, build_checked)


def try_build_cond(rnd, build):
    """The 'cond helper is written as raw text, so the model skips its definition."""
    for _ in range(60):
        stmts = build()
        model = [s for s in stmts if s[0] != "'cond"]
        try:
            exp = run_program(model)
        except (Reject, Unres, RecursionError):
            continue
        if exp:
            return stmts, exp
    return None


META = {}


def fam_c_rec(rnd):
    """Recursion at small depth: count-down, sum, fib, powers, accumulator forms; table by reference or quoted."""
    g = G(rnd)
    kind = rnd.choice(['down', 'sum', 'fib', 'lin', 'fact', 'pow', 'acc'])
    byref = rnd.random() < 0.6
    META['kind'] = kind
    META['byref'] = byref
    stmts = []
    globs = []
    for gn in rnd.sample(GN, rnd.randint(0, 2)):
        stmts.append(S(gn, I(rnd.randint(1, 4))))
        globs.append(gn)
    nm = 'go'
    rec = lambda arg: ('Call', nm, arg, False)
    dec = [('n', Bn('-', N('n'), I(1)))]
    key0 = ('C', N('n'), I(0), 'eq')
    m = rnd.choice(globs) if globs else None
    mm = N(m) if m else I(rnd.randint(1, 3))
    maxn = 8
    if kind == 'down':
        base, step, key = I(0), rec(dec), key0
    elif kind == 'sum':
        base, step, key = I(0), Bn('+', N('n'), rec(dec)), key0
    elif kind == 'lin':
        base, step, key = mm, Bn(rnd.choice('+-'), Bn('*', N('n'), mm), rec(dec)), key0
    elif kind == 'fact':
        base, step, key, maxn = I(1), Bn('*', N('n'), rec(dec)), key0, 7
    elif kind == 'pow':
        base, step, key, maxn = I(1), Bn('*', mm, rec(dec)), key0, 8
        if m is None:
            base, step = I(1), Bn('*', I(rnd.randint(2, 3)), rec(dec))
    elif kind == 'fib':
        base, key, maxn = N('n'), ('C', N('n'), I(2), 'lt'), 7
        step = Bn('+', rec(dec), rec([('n', Bn('-', N('n'), I(2)))]))
    else:  # acc: tail recursion carrying an accumulator; the order of the two argument lines matters
        key = key0
        base = N('acc')
        order = rnd.choice(['acc_first', 'n_first'])
        a1 = ('acc', Bn('+', N('acc'), N('n')))
        a2 = ('n', Bn('-', N('n'), I(1)))
        # acc_first: acc reads the OLD n.  n_first: acc reads the NEW n (sequential update in the joined brane)
        step = rec([a1, a2] if order == 'acc_first' else [a2, a1])
        for_acc = True
    rows = [S('key', ('K', True)), S('value', base), S('key', ('K', False)), S('value', step)]
    if byref:
        stmts.append(S('rows', ('Br', rows)))
        stmts.append(S(nm, ('Br', [S('r', ('Sel', N('rows'), key, True))])))
    else:   # README 'the older way': every row value quoted, and the selection
        rows = [S(r_[0], ('Q', r_[1])) if r_[0] == 'value' else r_ for r_ in rows]
        stmts.append(S(nm, ('Br', [S('tbl', ('Br', rows)), S('r', ('Q', ('Sel', N('tbl'), key, False)))])))
    for i in range(rnd.randint(1, 3)):
        nv = rnd.randint(0, maxn)
        args = [('n', I(nv))]
        if kind == 'acc':
            args.append(('acc', I(rnd.randint(0, 3))))
        stmts.append(S('r%d' % i, ('Call', nm, args, False)))
    try:
        exp = run_program(stmts)
    except (Reject, Unres, RecursionError):
        return None
    return stmts, exp


def fam_d_loop(rnd):
    """Loop-state idioms (README 'Updating the state of a loop'): ordered temp, old snapshot, positional,
    temp-per-name, and the natural form as a NEGATIVE control (model = sequential update)."""
    g = G(rnd)
    kind = rnd.choice(['fib', 'lin2', 'gcd'])
    idiom = rnd.choice(['order', 'old', 'pos', 'temps', 'natural', 'natural'])
    META['kind'] = kind
    META['idiom'] = idiom
    predef = rnd.random() < 0.0
    K = lambda: ('C', N('k'), I(0), 'eq')
    if kind == 'gcd':
        vars_ = ['x', 'y']
        fnew = {'x': lambda R: R('y'), 'y': lambda R: Bn('-', R('x'), Bn('*', Bn('/', R('x'), R('y')), R('y')))}
        key = ('C', N('y'), I(0), 'eq')
        out = 'x'
        init = {'x': rnd.randint(1, 40), 'y': rnd.randint(1, 40)}
        counter = False
    else:
        vars_ = ['a', 'b', 'k']
        if kind == 'fib':
            fnew = {'a': lambda R: R('b'), 'b': lambda R: Bn('+', R('a'), R('b')),
                    'k': lambda R: Bn('-', R('k'), I(1))}
        else:
            c1, c2, c3 = rnd.randint(1, 3), rnd.randint(0, 2), rnd.randint(0, 2)
            fnew = {'a': lambda R: Bn('+', Bn('*', R('a'), I(c1)), R('b')),
                    'b': lambda R: Bn('+', R('a'), I(c2)) if c3 == 0 else Bn('-', R('b'), I(1)),
                    'k': lambda R: Bn('-', R('k'), I(1))}
        key = K()
        out = rnd.choice(['a', 'b'])
        init = {'a': rnd.randint(0, 3), 'b': rnd.randint(0, 3), 'k': rnd.randint(1, 8)}
        counter = True
    if kind == 'gcd':
        init = {'x': rnd.choice([12, 18, 21, 34, 55, 8, 30]), 'y': rnd.choice([8, 5, 13, 21, 6, 14, 9])}
    rd = lambda n: N(n)
    body_pre = []
    if idiom == 'order':
        # one temporary for the cycle: t = f(a,b); then the others that read old values; then a = t.
        v0, v1 = vars_[0], vars_[1]
        args = [('t', fnew[v0](rd)), (v1, fnew[v1](rd)), (v0, N('t'))]
        if counter:
            args.append(('k', fnew['k'](rd)))
    elif idiom == 'temps':
        args = [('n' + v, fnew[v](rd)) for v in vars_] + [(v, N('n' + v)) for v in vars_]
    elif idiom == 'old':
        o = lambda n: ('D', N('old'), n)
        args = [(v, fnew[v](o)) for v in vars_]
        body_pre = [S('old', ('Br', [S(v, N(v)) for v in vars_]))]
    elif idiom == 'pos':
        args = None
    else:  # natural: sequential reading in the joined brane
        args = [(v, fnew[v](rd)) for v in vars_]
    stmts = []
    if idiom == 'pos':
        call = ('Call', 'go', [(None, fnew[v](rd)) for v in vars_], True)
        gobody = [S(v, ('Pos', i, len(vars_)), '@def') for i, v in enumerate(vars_)]
    else:
        call = ('Call', 'go', args, False)
        gobody = list(body_pre)
    rows = [S('key', ('K', True)), S('value', N(out)), S('key', ('K', False)), S('value', call)]
    stmts.append(S('rows', ('Br', rows)))
    gobody.append(S('r', ('Sel', N('rows'), key, True)))
    stmts.append(S('go', ('Br', gobody)))
    for i in range(rnd.randint(1, 2)):
        if kind == 'gcd':
            iv = {'x': rnd.choice([12, 18, 21, 34, 55, 8, 30, 7]), 'y': rnd.choice([8, 5, 13, 21, 6, 14, 9, 1])}
        else:
            iv = {'a': rnd.randint(0, 3), 'b': rnd.randint(0, 3), 'k': rnd.randint(1, 8)}
        if idiom == 'pos':
            cargs = [(None, I(iv[v])) for v in vars_]
            stmts.append(S('r%d' % i, ('Call', 'go', cargs, True)))
        else:
            stmts.append(S('r%d' % i, ('Call', 'go', [(v, I(iv[v])) for v in vars_], False)))
    try:
        exp = run_program(stmts)
    except (Reject, Unres, RecursionError):
        return None
    return stmts, exp


def reads(e, acc=None):
    acc = [] if acc is None else acc
    if e[0] == 'N':
        acc.append(e[1])
    elif e[0] in ('B',):
        reads(e[2], acc)
        reads(e[3], acc)
    elif e[0] in ('Q', 'S'):
        reads(e[1], acc)
    return acc


def has_mark(e):
    if e[0] in ('Q', 'S', 'R'):
        return True
    if e[0] == 'B':
        return has_mark(e[2]) or has_mark(e[3])
    return False


def mark_expr(rnd, e, names_ok):
    """Wrap a subexpression in a mark that cannot change a value when every name is bound already."""
    t = e[0]
    if t == 'N' and e[1] in names_ok and rnd.random() < 0.3:
        return rnd.choice([('R', e[1]), ('Q', e), ('S', e)])
    if t == 'B':
        ne = ('B', e[1], mark_expr(rnd, e[2], names_ok), mark_expr(rnd, e[3], names_ok))
        if rnd.random() < 0.15:
            return rnd.choice([('Q', ne), ('S', ne)]) if False else ne
        return ne
    return e


def fam_e_marks(rnd):
    """Marks that only defer: unique names, results read marked definitions; also `@name = e`, `name =@ e`
    and quotes of params in function bodies (README forms that are documented to work)."""
    g = G(rnd)
    sub = rnd.choice(['top', 'top', 'func'])

    def build():
        stmts = []
        defined = []
        if sub == 'top':
            marked = []
            for i in range(rnd.randint(3, 6)):
                nm = 'abcdexyz'[i]
                ex = g.expr(defined, 2)
                fl = ''
                mark = rnd.random()
                clean = not (set(reads(ex)) & set(marked))
                if mark < 0.3 and clean:
                    ex = ('Q', ex)
                    marked.append(nm)
                elif mark < 0.45 and clean:
                    ex = ('S', ex)
                    marked.append(nm)
                elif mark < 0.6 and clean:
                    fl = '@def'
                    marked.append(nm)
                elif mark < 0.7 and clean:
                    fl = '=@'
                    marked.append(nm)
                else:
                    ex = mark_expr(rnd, ex, [d for d in defined if d not in marked])
                if has_mark(ex) and nm not in marked:
                    marked.append(nm)
                stmts.append(S(nm, ex, fl))
                defined.append(nm)
            for i in range(rnd.randint(1, 3)):
                ex = g.expr(defined, 2)
                stmts.append(S('r%d' % i, ex))
            return stmts
        globs = []
        for gn in rnd.sample(GN, rnd.randint(1, 2)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        params = rnd.sample(PN, rnd.randint(1, 3))
        form = rnd.choice(['quote_each', 'ref_each', 'quote_all', 'refdef'])
        names = params + globs

        def wrap_params(e):
            if e[0] == 'N' and e[1] in params:
                return ('Q', e) if form == 'quote_each' else ('R', e[1])
            if e[0] == 'B':
                return ('B', e[1], wrap_params(e[2]), wrap_params(e[3]))
            return e
        ex = g.expr(names, 2)
        if form in ('quote_each', 'ref_each'):
            body = [S('r', wrap_params(ex))]
        elif form == 'quote_all':
            body = [S('r', ('Q', ex))]
        else:
            body = [S('s', ex, '@def'), S('r', Bn('+', N('s'), I(1)))]
        stmts.append(S('f', ('Br', body)))
        for i in range(rnd.randint(1, 3)):
            stmts.append(S('r%d' % i, ('Call', 'f', [(pp, g.expr(globs, 1, False)) for pp in params], False)))
        return stmts
    return try_build(rnd, build)


def fam_f_recoord(rnd):
    """Recoordination (FOOP-37 §7, §19a): a free name supplied by the caller / by the call site / bound
    before the function (stays bound).  Names are unique so the binding rule is the only variable."""
    g = G(rnd)
    sub = rnd.choice(['arg', 'site', 'site_nested', 'bound', 'argwins', 'through'])
    META['sub'] = sub

    def build():
        stmts = []
        v_other = rnd.randint(1, 9)
        stmts.append(S('c', I(v_other)))
        free = 'a'
        if sub == 'bound':
            stmts.append(S('a', I(rnd.randint(1, 9))))
        body_e = g.expr([free, 'c'], 2)
        # make sure `a` is actually read
        body_e = Bn('+', body_e, N(free)) if rnd.random() < 0.8 else Bn('+', N(free), body_e)
        stmts.append(S('f', ('Br', [S('r', body_e)])))
        if sub == 'arg':
            for i in range(rnd.randint(1, 2)):
                stmts.append(S('r%d' % i, ('Call', 'f', [(free, I(rnd.randint(0, 9)))], False)))
        elif sub == 'site':
            stmts.append(S('a', I(rnd.randint(0, 9))))
            stmts.append(S('r0', ('Call', 'f', [('u', I(0))], False)))
        elif sub == 'site_nested':
            stmts.append(S('a', I(rnd.randint(0, 9))))
            stmts.append(S('z', ('Br', [S('a', I(rnd.randint(0, 9))), S('s', ('Call', 'f', [('u', I(0))], False))])))
            stmts.append(S('r0', ('D', N('z'), 's')))
            stmts.append(S('r1', ('Call', 'f', [('u', I(0))], False)))
        elif sub == 'bound':
            stmts.append(S('r0', ('Call', 'f', [(free, I(rnd.randint(0, 9)))], False)))
        elif sub == 'argwins':
            stmts.append(S('a', I(rnd.randint(0, 9))))
            stmts.append(S('r0', ('Call', 'f', [(free, I(rnd.randint(0, 9)))], False)))
        else:  # through: g's call of f finds `a` in g's own joined brane
            stmts.append(S('g', ('Br', [S('r', Bn('+', ('Call', 'f', [('u', I(0))], False), g.const()))])))
            stmts.append(S('r0', ('Call', 'g', [(free, I(rnd.randint(0, 9)))], False)))
        return stmts
    return try_build(rnd, build)


def fam_lib(rnd):
    """Functions kept in a library brane and called as lib.f; siblings inside the library; aliases."""
    g = G(rnd)

    def build():
        stmts = []
        globs = []
        for gn in rnd.sample(GN, rnd.randint(1, 2)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        lib = []
        fns = []
        for k in range(rnd.randint(1, 3)):
            fname = FN[k]
            params = [fname + 'p%d' % (j + 1) for j in range(rnd.randint(1, 2))]
            lib.append(S('k%d' % k, g.const()))
            body = fn_body(rnd, g, params, globs + ['k%d' % k], [], rnd.randint(1, 2), fname + 't')  # no sibling calls: see defects/d3
            lib.append(S(fname, ('Br', body)))
            fns.append((fname, params))
        stmts.append(S('lib', ('Br', lib)))
        aliases = {}
        if rnd.random() < 0.5:
            fname, params = rnd.choice(fns)
            stmts.append(S('al', ('D', N('lib'), fname) if rnd.random() < 0.5 else ('S', ('D', N('lib'), fname))))
            aliases['al'] = params
        for i in range(rnd.randint(1, 4)):
            if aliases and rnd.random() < 0.4:
                callee, params = 'al', aliases['al']
            else:
                fname, params = rnd.choice(fns)
                callee = ('D', N('lib'), fname)
            args = [(pp, g.expr(arg_names(globs, params, j), 1, False)) for j, pp in enumerate(params)]
            stmts.append(S('r%d' % i, ('Call', callee, args, False)))
        return stmts
    return try_build(rnd, build)


def fam_partial(rnd):
    """Partial application with NAMES (README: `inc = {p = 1} add`), then the rest of the arguments."""
    g = G(rnd)

    def build():
        stmts = []
        globs = []
        for gn in rnd.sample(GN, rnd.randint(1, 2)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        params = ['fp%d' % (j + 1) for j in range(rnd.randint(2, 3))]
        stmts.append(S('f', ('Br', fn_body(rnd, g, params, globs, [], rnd.randint(1, 2), 'ft'))))
        cut = rnd.randint(1, len(params) - 1)
        pre = [(pp, g.expr(globs, 1, False)) for pp in params[:cut]]
        stmts.append(S('part', ('Part', 'f', pre)))
        if rnd.random() < 0.3 and len(params) - cut >= 2:
            pre2 = [(params[cut], g.expr(globs, 1, False))]
            stmts.append(S('part2', ('Part', 'part', pre2)))
            rest, callee = params[cut + 1:], 'part2'
        else:
            rest, callee = params[cut:], 'part'
        for i in range(rnd.randint(1, 3)):
            args = [(pp, g.expr(globs, 1, False)) for pp in rest]
            stmts.append(S('r%d' % i, ('Call', callee, args, False)))
        return stmts
    return try_build(rnd, build)


def fam_cond_nest(rnd):
    """Chains of conditional functions: a row of one calls the next; comparisons eq lt gt, the 'cond helper,
    and 'mod.  Three styles for the selection (by reference, quoted inside, 'cond)."""
    g = G(rnd)

    def build():
        stmts = []
        globs = []
        for gn in rnd.sample(GN, rnd.randint(1, 2)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        depth = rnd.randint(1, 3)
        prev = None
        for k in range(depth):
            fname = 'cf%d' % k
            par = 'x%d' % k
            names = [par] + globs
            kx = ('C', g.expr(names, 1, False), I(rnd.randint(0, 6)), rnd.choice(['eq', 'lt', 'gt']))
            if rnd.random() < 0.3:
                kx = ('C', ('Mod', N(par), I(rnd.randint(2, 4))), I(rnd.randint(0, 1)), 'eq')

            def val():
                if prev and rnd.random() < 0.6:
                    return ('Call', prev[0], [(prev[1], g.expr(names, 1, False))], False)
                return g.expr(names, 2)
            style = rnd.choice(['ref', 'quoted', 'cond'])
            if style == 'cond':
                rows = [S('key', kx), S('value', val()), S('key', ('K', True)), S('value', val())]
                if rnd.random() < 0.5:
                    rows = [S('key', ('C', g.expr(names, 1, False), g.const(), 'lt')), S('value', val())] + rows
                stmts.append(S(fname, ('Br', [S('r', ('Q', ('Cond', rows)))])))
            else:
                rows = [S('key', ('K', True)), S('value', val()), S('key', ('K', False)), S('value', val())]
                if style == 'ref':
                    stmts.append(S('rw%d' % k, ('Br', rows)))
                    stmts.append(S(fname, ('Br', [S('r', ('Sel', N('rw%d' % k), kx, True))])))
                else:
                    stmts.append(S(fname, ('Br', [S('tbl', ('Br', rows)), S('r', ('Q', ('Sel', N('tbl'), kx, False)))])))
            prev = (fname, par)
        for i in range(rnd.randint(1, 4)):
            stmts.append(S('r%d' % i, ('Call', prev[0], [(prev[1], I(rnd.randint(0, 9)))], False)))
        return stmts
    return try_build_cond(rnd, build)


def fam_rec2(rnd):
    """Recursion with a conditional: mutual even/odd, binomial (2 params, 'cond), Euclid gcd (ordered temp),
    modulo helper; depth kept small."""
    kind = rnd.choice(['evod', 'binom', 'gcd', 'modsum'])
    META['kind'] = kind
    META['byref'] = True
    stmts = []
    if kind == 'evod':
        for nm, other, b in (('ev', 'od', 1), ('od', 'ev', 0)):
            rows = [S('key', ('K', True)), S('value', I(b)), S('key', ('K', False)),
                    S('value', ('Call', other, [('n', Bn('-', N('n'), I(1)))], False))]
            stmts.append(S(nm + 'rows', ('Br', rows)))
            stmts.append(S(nm, ('Br', [S('r', ('Sel', N(nm + 'rows'), ('C', N('n'), I(0), 'eq'), True))])))
        for i in range(rnd.randint(1, 3)):
            stmts.append(S('r%d' % i, ('Call', rnd.choice(['ev', 'od']), [('n', I(rnd.randint(0, 8)))], False)))
    elif kind == 'binom':
        rows = [S('key', ('C', N('k'), I(0), 'eq')), S('value', I(1)),
                S('key', ('C', N('n'), N('k'), 'eq')), S('value', I(1)),
                S('key', ('K', True)),
                S('value', Bn('+', ('Call', 'bin', [('n', Bn('-', N('n'), I(1))), ('k', Bn('-', N('k'), I(1)))], False),
                              ('Call', 'bin', [('n', Bn('-', N('n'), I(1)))], False)))]
        rows = [S(r_[0], ('Q', r_[1])) if r_[0] == 'value' else r_ for r_ in rows]  # recursive rows must be quoted
        stmts.append(S('bin', ('Br', [S('r', ('Q', ('Cond', rows)))])))
        for i in range(rnd.randint(1, 3)):
            n = rnd.randint(0, 5)
            stmts.append(S('r%d' % i, ('Call', 'bin', [('n', I(n)), ('k', I(rnd.randint(0, n)))], False)))
    elif kind == 'gcd':
        step = ('Call', 'gcd', [('t', Bn('-', N('a'), Bn('*', Bn('/', N('a'), N('b')), N('b')))),
                                ('a', N('b')), ('b', N('t'))], False)
        rows = [S('key', ('K', True)), S('value', N('a')), S('key', ('K', False)), S('value', step)]
        stmts.append(S('grows', ('Br', rows)))
        stmts.append(S('gcd', ('Br', [S('r', ('Sel', N('grows'), ('C', N('b'), I(0), 'eq'), True))])))
        for i in range(rnd.randint(1, 3)):
            stmts.append(S('r%d' % i, ('Call', 'gcd', [('a', I(rnd.choice([12, 18, 21, 34, 8, 30, 7, 15, 9]))),
                                                      ('b', I(rnd.choice([8, 5, 13, 6, 14, 9, 1, 4, 10])))], False)))
    else:  # modsum: sum of (n mod m) for n..1, rows by reference
        m = rnd.randint(2, 4)
        rows = [S('key', ('K', True)), S('value', I(0)), S('key', ('K', False)),
                S('value', Bn('+', ('Mod', N('n'), I(m)), ('Call', 'ms', [('n', Bn('-', N('n'), I(1)))], False)))]
        stmts.append(S('msrows', ('Br', rows)))
        stmts.append(S('ms', ('Br', [S('r', ('Sel', N('msrows'), ('C', N('n'), I(0), 'eq'), True))])))
        for i in range(rnd.randint(1, 3)):
            stmts.append(S('r%d' % i, ('Call', 'ms', [('n', I(rnd.randint(0, 8)))], False)))
    exp = None
    if kind in ('binom', 'gcd'):
        pass
    try:
        exp = run_program(stmts)
    except (Reject, Unres, RecursionError):
        return None
    return stmts, exp


def fam_deep(rnd):
    """Deep nesting and shadowing with .-paths: inner branes inside inner branes, inner reads outer-outer."""
    g = G(rnd)
    pool = list('abcxyz')

    def build_brane(depth, visible, counter):
        stmts = []
        vis = list(visible)
        paths = []
        for i in range(rnd.randint(2, 4)):
            r = rnd.random()
            if r < 0.5 or not vis:
                nm = rnd.choice(pool) if rnd.random() < 0.4 else 'v%d_%d' % (depth, i)
                stmts.append(S(nm, g.expr(vis, 2)))
                if nm not in vis:
                    vis.append(nm)
                paths.append((nm, None))
            elif depth < 3:
                nm = 'b%d_%d' % (depth, i)
                inner, ipaths = build_brane(depth + 1, vis, counter)
                stmts.append(S(nm, ('Br', inner)))
                paths += [(nm, ip) for ip in ipaths if ip[1] is None or True]
        return stmts, paths

    def build():
        stmts, paths = build_brane(0, [], [0])
        # read paths
        scalar = [p for p in paths]
        out = stmts
        k = 0
        for _ in range(rnd.randint(2, 4)):
            p = rnd.choice(paths)
            ex = None
            node = p
            chain = []
            while True:
                chain.append(node[0])
                if node[1] is None:
                    break
                node = node[1]
            ex = N(chain[0])
            for c in chain[1:]:
                ex = ('D', ex, c)
            out.append(S('r%d' % k, Bn(rnd.choice('+-*'), ex, g.const()) if rnd.random() < 0.5 else ex))
            k += 1
        return out
    return try_build(rnd, build)


def fam_search(rnd, ht=False):
    """Anchored searches on a brane of anonymous and named ints: .x ?x ~x #N ^ $ ?=v ~=v with &#k &^ &$ after."""
    g = G(rnd)
    pool = list('xyzw')

    def build():
        stmts = []
        outer = []
        for gn in rnd.sample(GN, rnd.randint(1, 3)):
            stmts.append(S(gn, g.const()))
            outer.append(gn)
        rows = []
        nm_in = []
        n = rnd.randint(3, 7)
        for i in range(n):
            nm = rnd.choice(pool) if rnd.random() < 0.55 else ''
            ex = g.expr(outer + nm_in, 1, False) if rnd.random() < 0.7 else g.const()
            rows.append(S(nm, ex))
            if nm and nm not in nm_in:
                nm_in.append(nm)
        stmts.append(S('t', ('Br', rows)))
        nest = rnd.random() < 0.3
        base = N('t')
        if nest:
            stmts.append(S('u', ('Br', [S('k', I(rnd.randint(0, 9))), S('t', ('Br', rows))])))
            base = ('D', N('u'), 't')
        for i in range(rnd.randint(2, 6)):
            op = rnd.choice(['dot', 'q', 'tilde', 'hash', 'hash', 'head', 'tail', 'veqb', 'veqf'])
            arg = None
            if op in ('dot', 'q', 'tilde'):
                arg = rnd.choice(nm_in + ['zz']) if nm_in else 'zz'
            elif op == 'hash':
                arg = rnd.randint(-n, n)
            elif op in ('veqb', 'veqf'):
                arg = rnd.randint(0, 12)
            ctx = []
            if ht or rnd.random() < 0.35:
                ctx = [rnd.choice([('head',), ('tail',)]) if ht else ('off', rnd.choice([-2, -1, 1, 2]))]
            stmts.append(S('r%d' % i, ('Idx', base, op, arg, ctx)))
        # a contexted search over an anchor that MISSED waits instead of settling NK (FOOP-23 does not say
        # which): keep only contexts whose anchor is found.
        plain = [list(x) if x[0][0] != 'r' else [x[0], ('Idx',) + x[1][1:4] + ([],), x[2]] for x in stmts]
        pv = run_program(plain)
        for x in stmts:
            if x[0][0] == 'r' and x[0][1:].isdigit() and pv.get(x[0]) is NK:
                x[1] = ('Idx',) + x[1][1:4] + ([],)
        return stmts
    return try_build(rnd, build)


def fam_f2(rnd):
    """Recoordination, shadowing probes: a name bound before the function stays bound even when the call
    stands inside a brane that shadows it (operands rest at their result; documented sibling rule)."""
    g = G(rnd)

    def build():
        stmts = [S('a', I(rnd.randint(1, 9))), S('c', I(rnd.randint(1, 9)))]
        body_e = Bn(rnd.choice('+-*'), g.expr(['a', 'c', 'fp1'], 2, False), N('a'))
        stmts.append(S('f', ('Br', [S('r', body_e)])))
        stmts.append(S('z', ('Br', [S('a', I(rnd.randint(1, 9))),
                                    S('s', ('Call', 'f', [('fp1', g.const())], False))])))
        stmts.append(S('r0', ('D', N('z'), 's')))
        stmts.append(S('r1', ('Call', 'f', [('fp1', g.const())], False)))
        return stmts
    return try_build(rnd, build)



# ============================================================================= ROUND 2 FAMILIES
def fam_ppart(rnd):
    """(1) Positional partial application: `{1} add` then `({2} part)$` with `p_i = #-n` parameters (README
    'Limits today': the last parameter is bound first; ruling R7: running off the front waits).  Model: the
    joined brane is [call args..., partial args (outer first)..., p_0 .. p_{n-1}]; p_i reads n back from its line.
    Programs where a parameter would run off the front (too few arguments) are never generated."""
    g = G(rnd)

    def build():
        stmts, globs = [], []
        for gn in rnd.sample(GN, rnd.randint(1, 2)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        n = rnd.randint(2, 3)
        params = PN[:n]
        flav = rnd.choice(['', '', '@def'])
        body = [S(pp, ('Pos', i, n), flav) for i, pp in enumerate(params)]
        names = params + globs
        if rnd.random() < 0.5:
            body.append(S('t0', g.expr(names, 2)))
            names = names + ['t0']
        body.append(S('r', g.expr(names, 2)))
        stmts.append(S('f', ('Br', body)))
        cur, have = 'f', 0
        for j in range(rnd.choice([0, 1, 1, 2])):
            if n - have <= 1:
                break
            take = rnd.randint(1, n - have - 1)
            stmts.append(S('pt%d' % j, ('Part', cur, [(None, g.expr(globs, 1, False)) for _ in range(take)], True)))
            cur, have = 'pt%d' % j, have + take
        need = n - have
        if rnd.random() < 0.3:
            stmts.append(S('al', N(cur) if rnd.random() < 0.5 else ('S', N(cur))))     # plain alias, or <alias>
            cur = 'al'
        for i in range(rnd.randint(1, 3)):
            cnt = need + (1 if rnd.random() < 0.12 else 0)      # one too many: the front one is not read
            args = [(None, g.expr(globs, 2, False)) for _ in range(cnt)]
            if rnd.random() < 0.25 and have == 0 and cur == 'f':
                # a complete call as one argument of another call: ({({1, 2} f)$, 3} f)$
                inner = ('Call', 'f', [(None, g.expr(globs, 1, False)) for _ in range(n)], True)
                args[0] = (None, inner)
            stmts.append(S('r%d' % i, ('Call', cur, args, True)))
        return stmts
    return try_build(rnd, build)


def fam_redef(rnd):
    """(2) A name REDEFINED between a function's definition and its call.  Rule (FOOP-37 §7, §19a): a name found
    where the function is written stays bound; a name that MISSED there is looked up in the joined brane
    (arguments, nearest last) and then at the call site, i.e. its nearest definition BEFORE the call.  Function
    names themselves are not redefined (that is D3 of round 1)."""
    g = G(rnd)

    def build():
        stmts = []
        names = rnd.sample(GN, 4)
        bound, late = names[:2], names[2:]
        for b in bound:
            stmts.append(S(b, g.const()))
        params = ['fp%d' % (j + 1) for j in range(rnd.randint(0, 2))]
        fnames = params + bound + late
        body = []
        for j in range(rnd.randint(0, 2)):
            body.append(S('t%d' % j, g.expr(fnames, 2, False)))
        allv = fnames + [b[0] for b in body]
        # make sure the late names and a bound name are read
        ex = g.expr(allv, 2, False)
        for nm in late[:rnd.randint(1, 2)] + bound[:1]:
            ex = Bn(rnd.choice('+-'), ex, N(nm))
        body.append(S('r', ex))
        stmts.append(S('f', ('Br', body)))
        defined = list(bound)

        def redefine():
            for _ in range(rnd.randint(1, 3)):
                nm = rnd.choice(names)
                if nm in defined and rnd.random() < 0.35:
                    stmts.append(S(nm, Bn(rnd.choice('+-*'), N(nm), g.const())))
                else:
                    stmts.append(S(nm, g.const()))
                if nm not in defined:
                    defined.append(nm)
        redefine()
        k = 0
        for _ in range(rnd.randint(1, 3)):
            mode = rnd.choice(['top', 'top', 'nested', 'redef'])
            if mode == 'redef':
                redefine()
                continue
            args = [(pp, g.const()) for pp in params]
            if rnd.random() < 0.4:
                args.append((rnd.choice(names), g.const()))        # an argument named like a global
            if rnd.random() < 0.5:
                rnd.shuffle(args)
            if mode == 'top':
                stmts.append(S('r%d' % k, ('Call', 'f', args, False)))
            else:
                inner = [S(rnd.choice(names), g.const()) for _ in range(rnd.randint(0, 2))]
                zname = 'z%d' % k
                stmts.append(S(zname, ('Br', inner + [S('s', ('Call', 'f', args, False))])))
                stmts.append(S('r%d' % k, ('D', N(zname), 's')))
            k += 1
        return stmts
    return try_build(rnd, build)


def fam_marks(rnd):
    """(3) Marks that CHANGE a value, only where the spec is explicit.  m2: `c = <<e>>` is evaluated where it is
    READ, after later redefinitions (README 'When a mark comes off', M2); m3: a quote inside a nested brane is
    reproduced by a plain copy and runs at the final read (M3; cases u13, the README's `boom` family); ufm: the
    same brane through `<<<inner>>>` runs where the UFM stands (s01, s04); fn: a quote in a function's own
    statements is removed by the call and binds in the JOINED brane (§19a: argument first, then the call site)."""
    g = G(rnd)
    sub = rnd.choice(['m2', 'm2', 'm3', 'm3', 'ufm', 'ufm', 'fn', 'tbl', 'fnarg', 'fnarg'])
    META['sub'] = sub

    def redefs(stmts, names, defined, lo=1, hi=3):
        for _ in range(rnd.randint(lo, hi)):
            nm = rnd.choice(names)
            if nm in defined and rnd.random() < 0.3:
                stmts.append(S(nm, Bn(rnd.choice('+-'), N(nm), g.const())))
            else:
                stmts.append(S(nm, g.const()))
            if nm not in defined:
                defined.append(nm)

    def build():
        stmts, defined = [], []
        names = rnd.sample(GN, 4)
        for nm in names[:2]:
            stmts.append(S(nm, g.const()))
            defined.append(nm)
        qexpr = lambda: g.expr(names[:rnd.randint(2, 3)], 2, False)     # may name a not-yet-defined name
        k = 0
        if sub == 'm2':
            stmts.append(S('c', ('QL', qexpr())))
            redefs(stmts, names, defined, 0, 2)
            if rnd.random() < 0.4:
                stmts.append(S('e', ('QL', Bn('+', N('c'), g.const()))))
            redefs(stmts, names, defined, 0, 2)
            if rnd.random() < 0.5:
                stmts.append(S('d', Bn('*', N('c'), g.const())))      # read now: fixed at d
                redefs(stmts, names, defined, 1, 2)
            srcs = ['c'] + (['e'] if any(x[0] == 'e' for x in stmts) else []) + (['d'] if any(x[0] == 'd' for x in stmts) else [])
            for _ in range(rnd.randint(1, 3)):
                src = rnd.choice(srcs)
                ex = N(src) if rnd.random() < 0.6 else Bn(rnd.choice('+-*'), N(src), g.expr(names[:2], 1, False))
                stmts.append(S('r%d' % k, ex))
                k += 1
                if rnd.random() < 0.4:
                    redefs(stmts, names, defined, 1, 1)
        elif sub in ('m3', 'ufm'):
            inner = [S('v', ('QL', qexpr())), S('w', g.const())]
            if rnd.random() < 0.4:
                inner.append(S('v2', ('QL', g.expr(names, 2, False))))
            stmts.append(S('inner', ('Br', inner)))
            stmts.append(S('copy', N('inner')))
            redefs(stmts, names, defined, 1, 2)
            if sub == 'ufm':
                stmts.append(S('u', ('U', N('inner'))))
                if rnd.random() < 0.4:
                    stmts.append(S('u2', N('u')))                     # a UFM does not survive a copy: a value
                redefs(stmts, names, defined, 1, 2)
            reads = [('inner', 'v'), ('copy', 'v'), ('copy', 'v'), ('inner', 'v'), ('copy', 'w')]
            if sub == 'ufm':
                reads += [('u', 'v'), ('u', 'v'), ('u', 'w')] + ([('u2', 'v')] if any(x[0] == 'u2' for x in stmts) else [])
            if any(x[0] == 'v2' for x in inner):
                reads += [('copy', 'v2')]
            for _ in range(rnd.randint(2, 4)):
                a, b = rnd.choice(reads)
                stmts.append(S('r%d' % k, ('D', N(a), b)))
                k += 1
                if rnd.random() < 0.3:
                    redefs(stmts, names, defined, 1, 1)
        elif sub == 'tbl':
            rows = [S('key', ('K', True)), S('value', g.const()), S('key', ('K', False)), S('value', ('QL', qexpr()))]
            stmts.append(S('tbl', ('Br', rows)))
            stmts.append(S('t2', N('tbl')))
            redefs(stmts, names, defined, 1, 2)
            for _ in range(rnd.randint(1, 3)):
                form = rnd.choice(['sel', 'dot'])
                if form == 'sel':
                    stmts.append(S('r%d' % k, ('Sel', N('t2'), ('K', rnd.random() < 0.5), False)))
                else:
                    stmts.append(S('r%d' % k, ('D', N('t2'), 'value')))
                k += 1
                if rnd.random() < 0.3:
                    redefs(stmts, names, defined, 1, 1)
        elif sub == 'fnarg':
            # a quoted statement passed as an ARGUMENT: the argument is a reader, so the quote comes off there and
            # runs in the joined brane, at the call (argument first, then the call site)
            stmts.append(S('c', ('QL', qexpr())))
            stmts.append(S('f', ('Br', [S('r', g.expr(['fp1', names[0]], 2, False))] if False else [S('t0', Bn('+', N('fp1'), N(names[0]))), S('r', Bn(rnd.choice('+*'), N('t0'), N('fp1')))])))
            redefs(stmts, names, defined, 1, 2)
            for _ in range(rnd.randint(1, 3)):
                a = N('c') if rnd.random() < 0.8 else Bn('+', N('c'), g.const())
                stmts.append(S('r%d' % k, ('Call', 'f', [('fp1', a)], False)))
                k += 1
                if rnd.random() < 0.5:
                    redefs(stmts, names, defined, 1, 1)
        else:   # fn
            qn = names[2:]
            params = ['fp1'] if rnd.random() < 0.5 else []
            body = []
            if rnd.random() < 0.4:
                body.append(S('t0', g.expr(names[:2] + params, 1, False)))
            # the quoted statement is the LAST one: a sibling that read it would remove the quote where the
            # function is written (measured: `f = {k = <<a>>; r = k}` concludes at its definition)
            body.append(S('r', ('QL', g.expr(names[:2] + qn + params + (['t0'] if body else []), 2, False))))
            stmts.append(S('f', ('Br', body)))
            redefs(stmts, names, defined, 1, 2)
            for _ in range(rnd.randint(1, 3)):
                args = [(p, g.const()) for p in params]
                if rnd.random() < 0.6:
                    args.append((rnd.choice(names), g.const()))
                stmts.append(S('r%d' % k, ('Call', 'f', args, False)))
                k += 1
                if rnd.random() < 0.4:
                    redefs(stmts, names, defined, 1, 1)
        return stmts
    return try_build(rnd, build)


CXN = list('xyzwuv')


def fam_cx(rnd):
    """(4) Contexted searches over LATER statements of the same brane: `x&~z`, `x&?z`, `x&#N`, `x&?=v`.  A later
    literal integer is born independent (its value); a later expression is unstepped: the read WAITs (PENDING).
    Anchor and target names differ and values differ (the scan includes the anchor: FOOP-23 open question)."""
    g = G(rnd)

    def build():
        stmts, defined = [], []
        pool = rnd.sample(CXN, rnd.randint(4, 6))
        order = list(pool)
        rcount = 0
        slots = list(order)
        # layout: named statements and reader slots interleaved
        layout = []
        for nm in slots:
            layout.append(('v', nm))
            if rnd.random() < 0.3 and len(layout) >= 2:
                layout.append(('r', None))
        for _ in range(rnd.randint(1, 3)):
            layout.insert(rnd.randint(2, len(layout)), ('r', None))
        seen = []
        for kind, nm in layout:
            if kind == 'v':
                lit = rnd.random() < 0.55
                ex = I(rnd.randint(0, 40)) if lit or not seen else Bn(rnd.choice('+-*'), N(rnd.choice(seen)), g.const())
                stmts.append(S(nm, ex))
                seen.append(nm)
            else:
                if not seen:
                    continue
                anchor = rnd.choice(seen)
                kindop = rnd.choice(['fwd', 'fwd', 'bwd', 'off', 'off', 'bwdv', 'fwd2'])
                others = [x for x in pool if x != anchor]
                if kindop in ('fwd', 'bwd') and others:
                    ctx = [(kindop, rnd.choice(others))]
                elif kindop == 'fwd2' and others:
                    ctx = [('fwd', rnd.choice(others)), ('off', rnd.choice([-1, 1]))]
                elif kindop == 'bwdv':
                    ctx = [('bwdv', rnd.randint(0, 40))]
                else:
                    ctx = [('off', rnd.choice([-3, -2, -1, 1, 2, 3, 4]))]
                stmts.append(S('r%d' % rcount, ('Cx', anchor, ctx)))
                rcount += 1
        # statements after the readers that nobody has read yet are fine; make sure one literal is after
        return stmts
    return try_build(rnd, build)


def fam_i64(rnd):
    """(5) 64-bit edge: arithmetic near i64::MAX / MIN, in plain statements, calls and lookup tables.  Rule
    (README 'NK from arithmetic'): a result outside i64 (and i64::MIN / -1) settles NK 'integer overflow';
    division by zero NK; a literal above 9223372036854775807 NK; an operator over an NK operand is NK; i64::MIN
    cannot be written as a literal (0 - mx - 1)."""
    g = G(rnd)
    MX = 2 ** 63 - 1
    BIG = [MX, MX - 1, MX // 2, MX // 2 + 1, 2 ** 62, 2 ** 31, 2 ** 32, 3037000499, 3037000500, 4611686018427387904 - 1,
           1000000007, 999999999999, 1, 2, 3, 7, 0, 10, 12345678901]

    def lit():
        return I(rnd.choice(BIG))

    def ex(names, depth):
        if depth == 0 or rnd.random() < 0.3:
            if names and rnd.random() < 0.6:
                return N(rnd.choice(names))
            return lit() if rnd.random() < 0.7 else g.const()
        op = rnd.choice(['+', '-', '*', '*', '/', '+', '-'])
        return Bn(op, ex(names, depth - 1), ex(names, depth - 1))

    def build():
        stmts, globs = [], []
        stmts.append(S('mx', I(MX)))
        stmts.append(S('mn', Bn('-', Bn('-', I(0), N('mx')), I(1))))
        globs += ['mx', 'mn']
        for gn in rnd.sample(GN, rnd.randint(1, 2)):
            stmts.append(S(gn, lit() if rnd.random() < 0.8 else Bn('-', I(0), lit())))
            globs.append(gn)
        mode = rnd.choice(['plain', 'plain', 'call', 'table', 'call'])
        if mode == 'call':
            params = PN[:rnd.randint(1, 2)]
            stmts.append(S('f', ('Br', [S('t0', ex(params + globs, 2)), S('r', ex(params + ['t0'] + globs, 2))])))
            for i in range(rnd.randint(2, 4)):
                stmts.append(S('r%d' % i, ('Call', 'f', [(pp, ex(globs, 1)) for pp in params], False)))
        elif mode == 'table':
            rows = []
            for k in range(rnd.randint(2, 4)):
                rows += [S('key', I(k)), S('value', ex(globs, 2))]
            stmts.append(S('tb', ('Br', rows)))
            for i in range(rnd.randint(2, 4)):
                key = rnd.choice([I(rnd.randint(0, 4)), Bn('/', ex(globs, 1), ex(globs, 1))])
                stmts.append(S('r%d' % i, ('Sel', N('tb'), key, False)))
        else:
            for i in range(rnd.randint(3, 6)):
                nm = 't%d' % i
                stmts.append(S(nm, ex(globs, 2)))
                globs.append(nm)
            for i in range(rnd.randint(2, 4)):
                stmts.append(S('r%d' % i, ex(globs, 3)))
        return stmts

    out = try_build(rnd, build)
    if out is None:
        return None
    stmts, exp = out
    if all(v is NK for v in exp.values()) and rnd.random() < 0.8:
        return None          # keep the NK share moderate
    return out


def fam_ix(rnd):
    """(5b) Index literals at the +-2^31 boundaries: in range they address (or miss: NK), out of range is a
    PARSE error (README / the compiler: 'an index must fit in 32 bits')."""
    g = G(rnd)
    edges = [2 ** 31 - 1, 2 ** 31 - 2, -2 ** 31, -2 ** 31 + 1, 0, 1, 2, 3, -1, -3, -4, 4]
    stmts = [S('t', ('Br', [S('a', I(1)), S('b', I(2)), S('c', I(3))]))]
    bad = rnd.random() < 0.2
    for i in range(rnd.randint(2, 4)):
        k = rnd.choice(edges)
        ctx = [] if rnd.random() < 0.6 else [('off', rnd.choice(edges))]
        base = N('t') if not ctx else N('t')
        op = ('Idx', base, 'hash', k, ctx)
        if ctx and rnd.random() < 0.5:
            op = ('Idx', base, 'tilde', 'b', ctx)
        stmts.append(S('r%d' % i, op))
    if bad:
        k = rnd.choice([2 ** 31, 2 ** 31 + 1, -2 ** 31 - 1, 2 ** 32, -2 ** 33])
        stmts.append(S('r9', ('Idx', N('t'), 'hash', k, []) if rnd.random() < 0.5 else ('Idx', N('t'), 'tilde', 'b', [('off', k)])))
        return stmts, {'r9': 'PARSE'}
    try:
        exp = run_program(stmts)
    except (Reject, Unres, RecursionError):
        return None
    return stmts, exp


NXN = list('xyzwuvst')


def fam_nest(rnd, strict=True):
    """(6) Anchored searches over nested branes by a plain list walk: `a.b.c`, `a?b`, `a~b`, `a#N`, `a^`, `a$`, then
    `&#k` `&^` `&$` `&~y` `&?y` `&~=v` `&?=v` on the home brane of the found statement (FOOP-23, A.1 and C.3).
    Names are single letters (a `?` pattern is a regexp: no name contains another), results are integers."""
    g = G(rnd)

    def tree(depth):
        items = []
        nm_used = []
        for i in range(rnd.randint(3, 6)):
            nm = rnd.choice(NXN) if rnd.random() < 0.8 else ''
            if depth < 3 and rnd.random() < 0.3 and nm:
                items.append((nm, tree(depth + 1)))
            else:
                items.append((nm, rnd.randint(0, 30)))
        return items

    def to_ast(items, outer):
        out = []
        for nm, v in items:
            if isinstance(v, list):
                out.append(S(nm, ('Br', to_ast(v, outer))))
            else:
                r = rnd.random()
                if nm and r < 0.12 and outer:
                    out.append(S(nm, ('Pat', rnd.choice(outer)) if rnd.random() < 0.5 else N(rnd.choice(outer))))
                else:
                    out.append(S(nm, I(v)))
        return out

    def one(t, stmts_so_far, i):
        cur = t
        ex = N('a')
        for step in range(rnd.randint(1, 3)):
            nm = [n for n, _ in cur if n]
            branes = [(n, v) for n, v in cur if n and isinstance(v, list)]
            last = step == 2 or rnd.random() < 0.4
            if branes and not last and rnd.random() < 0.8:
                n, v = rnd.choice(branes)
                # `?` and `~` take the rest of the text as their pattern (`a?b.c` is the pattern `b.c`), so
                # only `.` may be followed by another search
                ex = ('D', ex, n)
                cur = v
                continue
            op = rnd.choice(['dot', 'q', 'tilde', 'hash', 'hash', 'head', 'tail', 'veqb', 'veqf'])
            arg = None
            ints = [v for _, v in cur if isinstance(v, int)] or [0]
            if op in ('dot', 'q', 'tilde'):
                arg = rnd.choice(nm) if nm and rnd.random() < 0.92 else 'zz'
            elif op == 'hash':
                arg = rnd.randint(-len(cur), len(cur) - 1)
            elif op in ('veqb', 'veqf'):
                arg = rnd.choice(ints)
            ctx = []
            if rnd.random() < 0.55:
                pick = rnd.choice(['off', 'head', 'tail', 'fwd', 'bwd', 'fwdv', 'bwdv', 'fwd', 'bwd'])
                if pick == 'off':
                    ctx = [('off', rnd.choice([-2, -1, 1, 2]))]
                elif pick in ('head', 'tail'):
                    ctx = [(pick,)]
                elif pick in ('fwd', 'bwd'):
                    ctx = [(pick, rnd.choice(nm))] if nm else []
                else:
                    ctx = [(pick, rnd.choice(ints))]
            if op == 'dot' and not ctx:
                return ('D', ex, arg)
            return ('Idx', ex, op, arg, ctx)
        return ex

    def build():
        stmts = [S('k', I(rnd.randint(40, 60)))]
        t = tree(0)
        stmts.append(S('a', ('Br', to_ast(t, ['k']))))
        want = rnd.randint(3, 7)
        i = 0
        for _ in range(want * 12):
            if i >= want:
                break
            cand = S('r%d' % i, one(t, stmts, i))
            try:
                exp = run_program(stmts + [cand])
            except (Reject, Unres, RecursionError):
                continue
            v = exp['r%d' % i]
            if isinstance(v, (Closure, Lazy)):
                continue
            stmts.append(cand)
            i += 1
        return stmts if i else [S('k', I(1))]
    out = try_build(rnd, build)
    if out is None:
        return None
    stmts, exp = out
    # keep only integer-valued results (a brane would print as a brane)
    if any(isinstance(v, (Closure, Lazy)) for v in exp.values()):
        return None
    return out


def fam_sib(rnd, late=False):
    """(7) Sibling and nested calls 2-3 levels deep, every name defined BEFORE the functions (docs/todo/sibling:
    a nested call whose names are free costs ~5 000 steps per level; with the names defined first it is flat).
    Calls stand in bodies (h calls g calls f), in arguments, and in both."""
    g = G(rnd)

    def build():
        stmts, globs = [], []
        for gn in rnd.sample(GN, rnd.randint(2, 3)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        fns = []
        depth = rnd.randint(2, 3)
        for k in range(depth):
            fname = FN[k]
            params = [fname + 'p%d' % (j + 1) for j in range(rnd.randint(1, 2))]
            names = list(params) + list(globs)
            body = []
            for j in range(rnd.randint(0, 1)):
                body.append(S(fname + 't%d' % j, g.expr(names, 1, False)))
                names.append(fname + 't%d' % j)
            calls = []
            for fn_, fp in rnd.sample(fns, min(len(fns), rnd.randint(0, 2))):
                calls.append(('Call', fn_, gen_args(rnd, g, names, fp), False))
            ex = g.expr(names, 1, False)
            for c in calls:
                ex = Bn(rnd.choice('+-'), ex, c)
            body.append(S('r', ex))
            stmts.append(S(fname, ('Br', body)))
            fns.append((fname, params))
        if late:       # the globals are written AFTER the functions: every name is free where a function is written
            gl = [x for x in stmts if x[0] in globs]
            stmts = [x for x in stmts if x[0] not in globs] + gl
        for i in range(rnd.randint(1, 3)):
            fname, params = rnd.choice(fns[-2:])
            c = mk_call(rnd, g, fname, params, globs, 3, fns)
            stmts.append(S('r%d' % i, c))
        return stmts
    return try_build(rnd, build)


def fam_tbl2(rnd):
    """(8) Lookup tables: duplicate keys (first wins), missing keys (NK), default rows ('True last, 'cond), keys
    computed by comparisons.  Top-level tables and by-reference tables inside a function."""
    g = G(rnd)
    sub = rnd.choice(['dupnum', 'boolsel', 'condtbl', 'fn', 'fncond'])
    META['sub'] = sub

    def build():
        stmts, globs = [], []
        for gn in rnd.sample(GN, rnd.randint(2, 3)):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        cmp_ = lambda names: ('C', g.expr(names, 1, False), g.expr(names, 1, False), rnd.choice(['eq', 'lt', 'gt']))
        if sub == 'dupnum':
            ks = [rnd.randint(0, 4) for _ in range(rnd.randint(3, 6))]
            rows = []
            for k in ks:
                rows += [S('key', I(k)), S('value', g.expr(globs, 2))]
            stmts.append(S('tb', ('Br', rows)))
            for i in range(rnd.randint(2, 5)):
                key = I(rnd.randint(0, 5)) if rnd.random() < 0.5 else g.expr(globs, 1, False)
                stmts.append(S('r%d' % i, ('Sel', N('tb'), key, rnd.random() < 0.5)))
        elif sub == 'boolsel':
            rows = []
            for _ in range(rnd.randint(2, 5)):
                rows += [S('key', ('K', rnd.random() < 0.5)), S('value', g.expr(globs, 2))]
            stmts.append(S('tb', ('Br', rows)))
            for i in range(rnd.randint(2, 4)):
                stmts.append(S('r%d' % i, ('Sel', N('tb'), cmp_(globs), rnd.random() < 0.5)))
        elif sub == 'condtbl':
            rows = []
            for _ in range(rnd.randint(1, 4)):
                rows += [S('key', cmp_(globs)), S('value', g.expr(globs, 2))]
            if rnd.random() < 0.6:
                rows += [S('key', ('K', True)), S('value', g.expr(globs, 2))]      # the default row
            for i in range(rnd.randint(1, 3)):
                stmts.append(S('r%d' % i, ('Cond', rows)))
                if rnd.random() < 0.5:
                    stmts.append(S(rnd.choice(globs), g.const()))                 # redefine: a fresh table reads it
        else:
            names = ['n'] + globs
            rows = []
            for _ in range(rnd.randint(1, 3)):
                rows += [S('key', ('C', g.expr(names, 1, False), g.const(), rnd.choice(['eq', 'lt', 'gt']))),
                         S('value', g.expr(names, 2))]
            if rnd.random() < 0.5:
                rows += [S('key', ('K', True)), S('value', g.expr(names, 2))]
            if sub == 'fn':
                # rows keyed by 'True / 'False (duplicates, a missing one), selected by reference with a
                # comparison of the PARAMETER (the README's own shape)
                rows = []
                for _ in range(rnd.randint(1, 4)):
                    rows += [S('key', ('K', rnd.random() < 0.5)), S('value', g.expr(names, 2))]
                stmts.append(S('rows', ('Br', rows)))
                stmts.append(S('pick', ('Br', [S('r', ('Sel', N('rows'), ('C', g.expr(names, 1, False), g.const(),
                                                                          rnd.choice(['eq', 'lt', 'gt'])), True))])))
            else:
                stmts.append(S('pick', ('Br', [S('r', ('Q', ('Cond', rows)))])))
            for i in range(rnd.randint(2, 5)):
                stmts.append(S('r%d' % i, ('Call', 'pick', [('n', I(rnd.randint(0, 9)))], False)))
        return stmts
    if sub == 'fn':
        return fam_tbl2_fn_check(rnd, build)
    if sub == 'fncond':
        return try_build_cond(rnd, build)
    return try_build_cond(rnd, build)


def fam_tbl2_fn_check(rnd, build):
    return try_build_cond(rnd, build)


def fam_cm(rnd):
    """(4b, rule not explicit) contexted name and value scans that MISS inside the home brane: FOOP-23 says nothing;
    expected NK by analogy with the anchored miss.  Kept apart so a disagreement is not read as a defect."""
    global STRICT_MISS
    STRICT_MISS = False
    return fam_nest(rnd)


FAMILIES = {
    'a': fam_a, 'b': fam_b, 'bp': fam_b_pos, 'br': fam_b_row, 'ct': fam_c_table, 'cc': fam_c_cond,
    'cr': fam_c_rec, 'd': fam_d_loop, 'e': fam_e_marks, 'f': fam_f_recoord,
    'sx': fam_search, 'sh': lambda rnd: fam_search(rnd, True), 'f2': fam_f2, 'lb': fam_lib, 'pa': fam_partial, 'cn': fam_cond_nest, 'r2': fam_rec2, 'dp': fam_deep,
}
FAMILIES2 = {'pp': fam_ppart, 'rd': fam_redef, 'mk': fam_marks, 'cx': fam_cx, 'i64': fam_i64, 'ix': fam_ix,
             'nx': fam_nest, 'sb': fam_sib, 'tb': fam_tbl2, 'cm': fam_cm, 'cs': fam_cx, 'nv': None}


def fam_nkval(rnd):
    """(6b) Value searches (`~=v` `?=v` `&~=v` `&?=v` `~n=v` `?n=v`) over a brane that holds a statement whose value is
    NK (`1 / 0`).  An NK statement is not equal to any pattern, so the scan must pass it (FOOP-23 A: 'value equals
    pattern').  Kept apart from `nx`, which never puts an NK statement in a scan."""
    g = G(rnd)

    def build():
        items = []
        n = rnd.randint(3, 6)
        nkpos = rnd.sample(range(n), rnd.randint(1, 2))
        names = rnd.sample(NXN, n)
        for i in range(n):
            nm = names[i] if rnd.random() < 0.7 else ''
            if i in nkpos:
                items.append(S(nm, Bn('/', I(rnd.randint(1, 9)), I(0))))
            else:
                items.append(S(nm, I(rnd.randint(0, 9))))
        stmts = [S('t', ('Br', items))]
        ints = sorted({it[1][1] for it in items if it[1][0] == 'I'})
        for i in range(rnd.randint(2, 5)):
            v = rnd.choice(ints) if ints else 0
            op = rnd.choice(['veqb', 'veqf'])
            ctx = []
            if rnd.random() < 0.4:
                ctx = [(rnd.choice(['fwdv', 'bwdv']), rnd.choice(ints))]
            stmts.append(S('r%d' % i, ('Idx', N('t'), op, v, ctx)))
        return stmts
    return try_build(rnd, build)


def fam_redef2(rnd):
    """(2b) Redefinition across TWO functions: g's body calls f; names that missed at f's definition are looked up
    where g is written (the call runs in place there, §7), else in g's joined brane, else at g's call site."""
    g = G(rnd)

    def build():
        stmts = []
        names = rnd.sample(GN, 4)
        for nm in names[:1]:
            stmts.append(S(nm, g.const()))
        defined = [names[0]]

        def redef(lo=1, hi=2):
            for _ in range(rnd.randint(lo, hi)):
                nm = rnd.choice(names)
                if nm in defined and rnd.random() < 0.3:
                    stmts.append(S(nm, Bn(rnd.choice('+-'), N(nm), g.const())))
                else:
                    stmts.append(S(nm, g.const()))
                if nm not in defined:
                    defined.append(nm)
        fb = [S('r', Bn('+', Bn('*', N('fp1'), N(names[1])), Bn('-', N(names[0]), N(names[2]))))]
        stmts.append(S('f', ('Br', fb)))
        redef()
        carg = Bn(rnd.choice('+-'), N('gp1'), g.const()) if rnd.random() < 0.6 else g.expr([names[0]], 1, False)
        gx = Bn(rnd.choice('+-'), ('Call', 'f', [('fp1', carg)], False, True), g.const())
        stmts.append(S('g', ('Br', [S('r', gx)])))
        redef()
        k = 0
        for _ in range(rnd.randint(1, 3)):
            args = [('gp1', g.const())]
            if rnd.random() < 0.3:
                args.append((rnd.choice(names), g.const()))
            if rnd.random() < 0.3:
                zn = 'z%d' % k
                stmts.append(S(zn, ('Br', [S(rnd.choice(names), g.const()), S('s', ('Call', 'g', args, False))])))
                stmts.append(S('r%d' % k, ('D', N(zn), 's')))
            else:
                stmts.append(S('r%d' % k, ('Call', 'g', args, False)))
            k += 1
            if rnd.random() < 0.5:
                redef(1, 1)
        return stmts
    return try_build(rnd, build)


def fam_stress(rnd):
    """(9) Size and depth, robustness only: long chains, deep parenthesised sums, deep nesting of branes, a brane
    of thousands of statements, calls f_k that call f_{k-1}.  The model is exact; the limits (step budget 10 000,
    depth 100) legitimately give ALARM; a panic, a stack overflow or a hang is a defect."""
    kind = rnd.choice(['chain', 'chain', 'lsum', 'rsum', 'flat', 'nest', 'wide', 'calls', 'prod'])
    META['kind'] = kind
    n = int(10 ** rnd.uniform(1.0, 3.4))
    stmts = []
    if kind == 'chain':
        stmts.append(S('a0', I(rnd.randint(0, 9))))
        v = stmts[0][1][1]
        for i in range(1, n):
            k = rnd.randint(1, 9)
            stmts.append(S('a%d' % i, Bn('+', N('a%d' % (i - 1)), I(k))))
            v += k
        stmts.append(S('r0', ('Raw', 'a%d' % (n - 1), v)))
    elif kind in ('lsum', 'rsum', 'flat'):
        vs = [rnd.randint(0, 9) for _ in range(n)]
        if kind == 'lsum':
            txt = str(vs[0])
            for x in vs[1:]:
                txt = '(' + txt + ' + ' + str(x) + ')'
        elif kind == 'rsum':
            txt = str(vs[-1])
            for x in reversed(vs[:-1]):
                txt = '(' + str(x) + ' + ' + txt + ')'
        else:
            txt = ' + '.join(map(str, vs))
        stmts.append(S('r0', ('Raw', txt, sum(vs))))
    elif kind == 'nest':
        d = max(2, min(n, 400))
        txt = '{x = %d}' % 7
        for _ in range(d):
            txt = '{y = 1; b = ' + txt + '}'
        path = '.b' * d + '.x'
        stmts.append(S('t', ('Raw', txt, 0)))
        stmts.append(S('r0', ('Raw', 't' + path, 7)))
    elif kind == 'wide':
        m = max(3, n)
        body = []
        for i in range(m):
            body.append(S('s%d' % i, I(i * 3 % 17)))
        stmts.append(S('t', ('Br', body)))
        j = rnd.randint(0, m - 1)
        stmts.append(S('r0', ('Raw', 't#%d' % j, j * 3 % 17)))
        stmts.append(S('r1', ('Raw', 't$', (m - 1) * 3 % 17)))
        stmts.append(S('r2', ('Raw', 't^', 0)))
        stmts.append(S('r3', ('Raw', 't.s%d' % (m // 2), (m // 2) * 3 % 17)))
    elif kind == 'calls':
        d = rnd.randint(2, 14)
        stmts.append(S('c', I(rnd.randint(1, 5))))
        v0 = stmts[0][1][1]
        stmts.append(S('f0', ('Br', [S('r', Bn('+', N('p0'), N('c')))])))
        for k in range(1, d):
            stmts.append(S('f%d' % k, ('Br', [S('r', Bn('+', ('Call', 'f%d' % (k - 1), [('p%d' % (k - 1), N('p%d' % k))], False), I(1)))])))
        x = rnd.randint(0, 9)
        stmts.append(S('r0', ('Call', 'f%d' % (d - 1), [('p%d' % (d - 1), I(x))], False)))
        tr = (x + v0) + (d - 1)
        # the model decides; Raw only for the size cases
        try:
            return stmts, run_program(stmts)
        except (Reject, Unres, RecursionError):
            return None
    else:   # prod: products of small numbers, overflow must be NK
        m = min(n, 60)
        vs = [rnd.randint(2, 9) for _ in range(m)]
        txt = ' * '.join(map(str, vs))
        v = 1
        for x in vs:
            v *= x
        stmts.append(S('r0', ('Raw', txt, v if v <= 2 ** 63 - 1 else NK)))
    return stmts, run_program(stmts)


def fam_fnbrane(rnd):
    """(7b) A function that RETURNS a brane, stored and read afterwards by `.`: `x = ({p = 3} f)$; r = x.ib`.  Names the
    function found where it is written stay bound; a late global and the parameters are read in the joined brane
    or at the call site."""
    g = G(rnd)

    def build():
        stmts, globs = [], []
        for gn in rnd.sample(GN, 2):
            stmts.append(S(gn, g.const()))
            globs.append(gn)
        late = [x for x in GN if x not in globs][0]
        params = ['fp1'] + (['fp2'] if rnd.random() < 0.4 else [])
        names = params + globs + ([late] if rnd.random() < 0.5 else [])
        body = []
        if rnd.random() < 0.5:
            body.append(S('t0', g.expr(names, 1, False)))
            names = names + ['t0']
        inner = [S('ia', g.expr(names, 2, False))]
        inner.append(S('ib', Bn(rnd.choice('+-*'), N('ia'), g.expr(names, 1, False))))
        body.append(S('out', ('Br', inner)))
        stmts.append(S('f', ('Br', body)))
        for _ in range(rnd.randint(1, 2)):
            nm = rnd.choice(globs + [late])
            stmts.append(S(nm, g.const()))
        k = 0
        for _ in range(rnd.randint(1, 3)):
            args = [(p, g.expr(globs, 1, False)) for p in params]
            stmts.append(S('x%d' % k, ('Call', 'f', args, False)))
            for _ in range(rnd.randint(1, 2)):
                stmts.append(S('r%d' % (2 * k + _), ('D', N('x%d' % k), rnd.choice(['ia', 'ib']))))
            k += 1
            if rnd.random() < 0.4:
                stmts.append(S(rnd.choice(globs + [late]), g.const()))
        return stmts
    return try_build(rnd, build)


FAMILIES2['fb'] = fam_fnbrane
FAMILIES2['sbl'] = lambda rnd: fam_sib(rnd, True)
FAMILIES2['rd2'] = fam_redef2
FAMILIES2['st'] = fam_stress
FAMILIES2['nv'] = fam_nkval
FAMILIES.update(FAMILIES2)
NKFAMS = {'i64', 'nv'}

MOD_HELPER = "'mod = <<#-2 - #-2 / #-1 * #-1>>;"
COND_HELPER = "'cond = <<#-1~key=('True)&#1>>;"


def build_program(fam, seed, idx):
    """Returns (text, expected) or None.  Deterministic in (fam, seed, idx)."""
    global NKMODE, STRICT_MISS, SELF_NK
    NKMODE = fam in NKFAMS
    STRICT_MISS = fam != 'cm'
    SELF_NK = fam == 'cs'
    rnd = random.Random('%s/%d/%d' % (fam, seed, idx))
    out = FAMILIES[fam](rnd)
    if out is None:
        return None
    stmts, exp = out
    return stmts, exp


def render(stmts, fam, mini=True):
    # raw 'cond helper and its marker
    txt = emit_program([s for s in stmts if s[0] != "'cond"], mini)
    helpers = ''
    if "'mod}$" in txt:
        helpers += '\t' + MOD_HELPER + '\n'
    if "'cond}$" in txt:
        helpers += '\t' + COND_HELPER + '\n'
    if helpers:
        txt = txt.replace('{\n', '{\n' + helpers, 1)
    return txt


def show(v):
    if v is True:
        return "'True"
    if v is False:
        return "'False"
    if v is NK:
        return 'NK'
    if v is WAIT:
        return 'WAIT'
    if isinstance(v, tuple) and v and v[0] == 'WAIT':
        return 'WAIT' if v[1] is None else 'WAIT:' + show(v[1])
    return str(v)


if __name__ == '__main__':
    import json, os
    seed = int(sys.argv[1])
    count = int(sys.argv[2])
    outdir = sys.argv[3]
    fams = sys.argv[4].split(',') if len(sys.argv) > 4 else list(FAMILIES)
    os.makedirs(outdir, exist_ok=True)
    man = open(os.path.join(outdir, 'manifest.jsonl'), 'w')
    made = 0
    for fam in fams:
        for idx in range(count):
            r = build_program(fam, seed, idx)
            if r is None:
                continue
            stmts, exp = r
            mini = random.Random('m%s%d%d' % (fam, seed, idx)).random() < 0.7
            pid = '%s-%d-%d' % (fam, seed, idx)
            open(os.path.join(outdir, pid + '.foo'), 'w').write(render(stmts, fam, mini))
            man.write(json.dumps({'id': pid, 'fam': fam, 'seed': seed, 'idx': idx, 'mini': mini,
                                  'expected': {k: show(v) for k, v in exp.items()}}) + '\n')
            made += 1
    man.close()
    print('made', made)
