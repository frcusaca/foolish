#!/usr/bin/env python3
"""Markdown tables over several result directories.  usage: summall.py DIR [DIR ...]"""
import sys, collections
import summ

rs = []
for d in sys.argv[1:]:
    rs += summ.load(d)
classes = ['MATCH', 'EQUIV', 'WRONG', 'NK', 'ALARM', 'CRASH-A', 'CRASH-BOTH', 'HANG', 'BTIMEOUT']
tot = collections.Counter(c for _, _, c in rs)
print('| class | programs |\n|---|---|')
for c in classes:
    print('| %s | %d |' % (c, tot.get(c, 0)))
print('| **all** | **%d** |\n' % len(rs))
by = collections.defaultdict(collections.Counter)
for _, m, c in rs:
    by[m['shape']][c] += 1
print('| shape | programs | ' + ' | '.join(classes) + ' |\n|---|---|' + '---|' * len(classes))
for s in sorted(by):
    cn = by[s]
    print('| %s | %d | ' % (s, sum(cn.values())) + ' | '.join(str(cn.get(c, 0)) for c in classes) + ' |')
bands = [(0, 100), (101, 1000), (1001, 5000), (5001, 10 ** 9)]
print('\n| max path depth (A) | programs | compared with B (A = B) | B timed out |\n|---|---|---|---|')
for lo, hi in bands:
    sel = [(r, m, c) for r, m, c in rs if lo <= r['A']['stats'].get('path', 0) <= hi]
    print('| %d..%s | %d | %d | %d |' % (lo, hi if hi < 10 ** 9 else 'more', len(sel),
          sum(1 for _, _, c in sel if c == 'MATCH'), sum(1 for _, _, c in sel if c == 'BTIMEOUT')))
print('\nmax path depth %d, max steps %d, total steps %d' % (max(r['A']['stats'].get('path', 0) for r, _, _ in rs),
      max(r['A']['stats'].get('steps', 0) for r, _, _ in rs), sum(r['A']['stats'].get('steps', 0) for r, _, _ in rs)))
first = {}
for r, m, c in rs:
    p = r['A']['stats'].get('path', 0)
    if p > 100:
        k = (m['shape'], m['variant'])
        first[k] = min(first.get(k, 10 ** 9), m['model_its'])
print('first model iteration count with path depth > 100, per shape/variant:',
      ', '.join('%s-v%d:%d' % (k[0], k[1], v) for k, v in sorted(first.items())))
