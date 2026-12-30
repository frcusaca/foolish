#!/usr/bin/env python3
"""Delta-debug a generated program: shrink the AST while the discrepancy persists.

usage: reduce.py ID [CLI]       ID like b-101-286   (regenerated from the seed; nothing is stored)
Discrepancy kinds: WRONG (a result prints a concrete value different from the model's), PANIC, PENDING, ALARM.
The kind is taken from the original program's class and must persist (same kind) in every accepted step.
Prints the reduced program, the model's values and the observed output.
"""
import os, subprocess, sys, tempfile, copy
import gen
from run import run_one, classify_output, program_class, CLI


def model(stmts):
    try:
        return gen.run_program(stmts)
    except (gen.Reject, gen.Unres, RecursionError):
        return None


def judge(cli, stmts, fam, scratch):
    exp = model(stmts)
    if not exp:
        return None, None, None
    path = os.path.join(scratch, 'cand.foo')
    open(path, 'w').write(gen.render(stmts, fam, True))
    rc, out, err = run_one(cli, path, 6)
    e = {k: gen.show(v) for k, v in exp.items()}
    res, cls = classify_output(out, e)
    return program_class(rc, out, err, cls), (rc, out, err), (e, res)


def expr_variants(e):
    t = e[0]
    if t == 'I':
        if e[1] > 1:
            yield ('I', 1)
            yield ('I', e[1] // 2)
        elif e[1] == 1:
            yield ('I', 0)
        return
    if t in ('K', 'N', 'R', 'Pos', 'Pat', 'Val', 'Cx'):
        if t == 'Cx' and e[2]:
            yield ('Cx', e[1], [])
        return
    if t not in ('Q', 'S', 'QL', 'U'):
        yield ('I', 0)
        yield ('I', 1)
    if t == 'B':
        yield e[2]
        yield e[3]
        for v in expr_variants(e[2]):
            yield ('B', e[1], v, e[3])
        for v in expr_variants(e[3]):
            yield ('B', e[1], e[2], v)
    elif t == 'C':
        for v in expr_variants(e[1]):
            yield ('C', v, e[2], e[3])
        for v in expr_variants(e[2]):
            yield ('C', e[1], v, e[3])
    elif t in ('Q', 'S', 'QL', 'U'):
        # never remove a mark: it would change the program's meaning, not just its size
        for v in expr_variants(e[1]):
            yield (t, v)
    elif t == 'Idx':
        if e[4]:
            yield ('Idx', e[1], e[2], e[3], [])
            yield ('Idx', e[1], e[2], e[3], e[4][:-1])
        for v in expr_variants(e[1]):
            yield ('Idx', v, e[2], e[3], e[4])
    elif t == 'Part':
        for i in range(len(e[2])):
            for v in expr_variants(e[2][i][1]):
                yield ('Part', e[1], e[2][:i] + [(e[2][i][0], v)] + e[2][i + 1:]) + tuple(e[3:])
    elif t == 'D':
        for v in expr_variants(e[1]):
            yield ('D', v, e[2])
    elif t == 'Call':
        args = e[2]
        for i in range(len(args)):
            yield args[i][1]
        if len(args) > 1:
            for i in range(len(args)):
                yield ('Call', e[1], args[:i] + args[i + 1:], e[3])
        for i, (n, a) in enumerate(args):
            for v in expr_variants(a):
                yield ('Call', e[1], args[:i] + [(n, v)] + args[i + 1:], e[3])
    elif t == 'Sel':
        for v in expr_variants(e[2]):
            yield ('Sel', e[1], v, e[3])
        for v in expr_variants(e[1]):
            yield ('Sel', v, e[2], e[3])
    elif t == 'Cond':
        for v in stmts_variants(e[1]):
            yield ('Cond', v)
    elif t == 'Br':
        for v in stmts_variants(e[1]):
            yield ('Br', v)


def stmts_variants(stmts):
    n = len(stmts)
    for i in range(n):
        s = stmts[i]
        if s[0] == 'key' and i + 1 < n:
            yield stmts[:i] + stmts[i + 2:]
        elif s[0] == 'value':
            pass
        else:
            yield stmts[:i] + stmts[i + 1:]
    for i in range(n):
        s = stmts[i]
        if s[2]:
            yield stmts[:i] + [[s[0], s[1], '']] + stmts[i + 1:]
        for v in expr_variants(s[1]):
            yield stmts[:i] + [[s[0], v, s[2]]] + stmts[i + 1:]


def reduce(cli, stmts, fam, kind, scratch):
    cur = stmts
    changed = True
    steps = 0
    while changed:
        changed = False
        for cand in stmts_variants(cur):
            c, _, _ = judge(cli, cand, fam, scratch)
            steps += 1
            if c == kind:
                print('accepted step, candidate runs so far', steps, file=sys.stderr, flush=True)
                cur = cand
                changed = True
                break
    return cur, steps


def main():
    pid = sys.argv[1]
    cli = sys.argv[2] if len(sys.argv) > 2 else CLI
    fam, seed, idx = pid.rsplit('-', 2)
    r = gen.build_program(fam, int(seed), int(idx))
    stmts, exp = r
    scratch = tempfile.mkdtemp(dir=os.environ.get('ORACLE_TMP', '/yolo/tmp/oracle2'))
    kind, _, _ = judge(cli, stmts, fam, scratch)
    print('original class:', kind)
    if kind in (None, 'MATCH'):
        return
    red, steps = reduce(cli, stmts, fam, kind, scratch)
    kind2, raw, (e, res) = judge(cli, red, fam, scratch)
    print('--- reduced (%d candidate runs), class %s' % (steps, kind2))
    print(gen.render(red, fam, True))
    print('model   :', e)
    print('observed:', res)
    print('--- raw output')
    print(raw[1][:1500], raw[2][:300])


if __name__ == '__main__':
    main()
