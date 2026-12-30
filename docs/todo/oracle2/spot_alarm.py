"""Spot-check ALARM: shrink every integer literal in the result calls until the program concludes; report the
largest depth that concludes per (kind, table placement)."""
import os, sys, json, collections, tempfile, random
import gen, reduce as R
from run import CLI
d = sys.argv[1]; famsel = sys.argv[2].split(','); limit = int(sys.argv[3])
rs = [json.loads(l) for l in open(d + '/results.jsonl')]
al = [r for r in rs if r['class'] == 'ALARM' and r['fam'] in famsel][:limit]
sc = tempfile.mkdtemp(dir=os.environ.get('ORACLE_TMP', '/yolo/tmp/oracle2'))
tab = collections.defaultdict(list)
def shrink_results(stmts):
    out = []
    for s in stmts:
        if s[0][0] == 'r' and s[0][1:].isdigit() and s[1][0] == 'Call':
            e = s[1]
            args = [(n, ('I', max(0, a[1] - 1)) if a[0] == 'I' else a) for n, a in e[2]]
            out.append([s[0], ('Call', e[1], args, e[3]), s[2]])
        else:
            out.append(s)
    return out
for r in al:
    fam, seed, idx = r['id'].rsplit('-', 2)
    gen.META.clear()
    stmts, exp = gen.build_program(fam, int(seed), int(idx))
    meta = dict(gen.META)
    cur = stmts; steps = 0
    while True:
        k = R.judge(CLI, cur, fam, sc)[0]
        if k == 'MATCH' or k is None:
            break
        nxt = shrink_results(cur)
        if nxt == cur or steps > 12:
            k = 'STUCK'; break
        cur = nxt; steps += 1
    mx = [a[1] for s in cur if s[0][0] == 'r' and s[0][1:].isdigit() for n, a in s[1][2] if a[0] == 'I' and n == 'n']
    orig = [a[1] for s in stmts if s[0][0] == 'r' and s[0][1:].isdigit() for n, a in s[1][2] if a[0] == 'I' and n == 'n']
    tab[(fam, meta.get('kind'), meta.get('byref'))].append((k, max(orig or [0]), max(mx or [0])))
for key, v in sorted(tab.items(), key=str):
    ok = [x for x in v if x[0] == 'MATCH']
    print(key, 'n=%d' % len(v), 'concluded after shrink: %d' % len(ok), 'stuck: %d' % (len(v) - len(ok)),
          'orig max n range', (min(x[1] for x in v), max(x[1] for x in v)),
          'largest n that concluded', max([x[2] for x in ok] or [None]))
