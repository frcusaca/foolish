#!/usr/bin/env python3
"""Differential-fuzzing generator for Foolish (FOOP-37 work branch).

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
    __slots__ = ('stmts', 'defchain', 'pre')

    def __init__(self, stmts, defchain, pre=None):
        self.stmts = stmts
        self.defchain = defchain
        self.pre = pre or {}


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
        return e[1]
    if t == 'K':
        return e[1]
    if t == 'N':
        v = look(chain, e[1])
        return v
    if t == 'B':
        a = ev(e[2], chain, depth + 1)
        b = ev(e[3], chain, depth + 1)
        if not (type(a) is int and type(b) is int):
            raise Reject('type')
        r = a + b if e[1] == '+' else a - b if e[1] == '-' else a * b if e[1] == '*' else tdiv(a, b)
        if abs(r) > LIMIT:
            raise Reject('big')
        return r
    if t == 'C':
        a = ev(e[1], chain, depth + 1)
        b = ev(e[2], chain, depth + 1)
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
        return body[e[2]]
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
        return search_items(items, e[2], e[3], e[4])
    if t == 'Part':
        f = look(chain, e[1]) if isinstance(e[1], str) else ev(e[1], chain, depth + 1)
        if not isinstance(f, Closure):
            raise Reject('callee')
        A0 = {}
        for (n, a) in e[2]:
            A0[n] = ev(a, [A0] + chain, depth + 1)
        pre = dict(f.pre)
        pre.update(A0)
        return Closure(f.stmts, f.defchain, pre)
    if t == 'Mod':
        a = ev(e[1], chain, depth + 1)
        b = ev(e[2], chain, depth + 1)
        if not (type(a) is int and type(b) is int) or a < 0 or b <= 0:
            raise Reject('mod')
        return a - a // b * b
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
        body = {}
        last = None
        for s in f.stmts:
            ex = s[1]
            if ex[0] == 'Pos':
                if ex[1] >= len(posargs):
                    raise Reject('arity')
                v = posargs[ex[1]]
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
        return select(tb, chain, lambda kv: same(kv, k), depth)
    if t == 'Cond':
        tb = Closure(e[1], snap(chain))
        return select(tb, chain, lambda kv: kv is True, depth)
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
    return items[pos][1]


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
    for s in stmts:
        v = ev(s[1], [top])
        top[s[0]] = v
        if s[0][0] == 'r' and s[0][1:].isdigit():
            out[s[0]] = v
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
    if t == 'Q':
        return '<<' + em(e[1], ind, mini) + '>>'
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
        cx = ''.join('&#%d' % c[1] if c[0] == 'off' else '&^' if c[0] == 'head' else '&$' for c in e[4])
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


FAMILIES = {
    'a': fam_a, 'b': fam_b, 'bp': fam_b_pos, 'br': fam_b_row, 'ct': fam_c_table, 'cc': fam_c_cond,
    'cr': fam_c_rec, 'd': fam_d_loop, 'e': fam_e_marks, 'f': fam_f_recoord,
    'sx': fam_search, 'sh': lambda rnd: fam_search(rnd, True), 'f2': fam_f2, 'lb': fam_lib, 'pa': fam_partial, 'cn': fam_cond_nest, 'r2': fam_rec2, 'dp': fam_deep,
}

MOD_HELPER = "'mod = <<#-2 - #-2 / #-1 * #-1>>;"
COND_HELPER = "'cond = <<#-1~key=('True)&#1>>;"


def build_program(fam, seed, idx):
    """Returns (text, expected) or None.  Deterministic in (fam, seed, idx)."""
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
