import json, re, collections, sys
import gen
d = sys.argv[1]
rs = [json.loads(l) for l in open(d + '/results.jsonl')]
c = collections.Counter(); ex = {}
for r in rs:
    if r['fam'] != 'sx' or r['class'] in ('MATCH',): continue
    fam, seed, idx = r['id'].rsplit('-', 2)
    stmts, exp = gen.build_program(fam, int(seed), int(idx))
    by = {s[0]: s for s in stmts}
    for k, cl in r['cls'].items():
        if cl == 'MATCH': continue
        e = by[k][1]
        text = gen.em(e)
        sig = re.sub(r'[A-Za-z_][A-Za-z_0-9]*', 'n', text)
        sig = re.sub(r'-?\d+', 'N', sig)
        c[(cl, e[2], tuple(x[0] if x[0] != 'off' else 'off%+d' % x[1] for x in e[4]))] += 1
        ex.setdefault((cl, e[2], tuple(x[0] if x[0] != 'off' else 'off%+d' % x[1] for x in e[4])), (r['id'], k, text, r['exp'][k], r['got'].get(k)))
for k, v in sorted(c.items(), key=lambda x: -x[1]):
    print(v, k, ex[k])
