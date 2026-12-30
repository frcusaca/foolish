#!/usr/bin/env python3
"""Classify results.jsonl against the manifest.

usage: summ.py DIR [CLASS]      counts by class (and by shape); with CLASS, list the ids of that class.
Classes (first match wins):
  CRASH-A     A (default 8 MB stack) died or timed out and A0 (unlimited stack) did not: a NATIVE STACK overflow
  CRASH-BOTH  A and A0 both died: a crash that is not the default stack
  HANG        A timed out (A0 too, if run)
  EQUIV       A and B differ in output values, steps or slots (an equivalence bug), both finished
  BTIMEOUT    B timed out or died (the reference is O(depth) per step) while A finished: not compared
  ALARM       A (and B) alarmed: the step budget; nothing to compare with the oracle
  WRONG       A = B but A differs from the oracle
  NK          A = B and A prints NK where the oracle has a value
  MATCH       A = B = oracle, same steps and slots
  MATCH-A / WRONG-A / NK-A   B was not run (--noref): A against the oracle only
"""
import json, sys, os, collections


def classify(r, m):
    A, B, A0 = r['A'], r['B'], r.get('A0')
    if A['status'] in ('CRASH', 'TIMEOUT'):
        if A['status'] == 'TIMEOUT' and (A0 is None or A0['status'] == 'TIMEOUT'):
            return 'HANG'
        if A0 is not None and A0['status'] in ('OK', 'ALARM'):
            return 'CRASH-A'
        return 'CRASH-BOTH'
    if B['status'] in ('CRASH', 'TIMEOUT'):
        return 'BTIMEOUT'
    if B['status'] == 'SKIPPED':
        got = A['vals']
        if A['status'] == 'ALARM':
            return 'ALARM'
        if all(got.get(k) == v for k, v in m['expected'].items()):
            return 'MATCH-A'
        return 'NK-A' if any(got.get(k) == 'NK' for k in m['expected']) else 'WRONG-A'
    if A['status'] != B['status'] or A['vals'] != B['vals'] or A['stats'] != B['stats'] and not (
            A['stats'].get('steps') == B['stats'].get('steps') and A['stats'].get('slots') == B['stats'].get('slots')):
        return 'EQUIV'
    if A['stats'].get('steps') != B['stats'].get('steps') or A['stats'].get('slots') != B['stats'].get('slots'):
        return 'EQUIV'
    if A['outhash'] != B['outhash']:
        return 'EQUIV'
    if A['status'] == 'ALARM':
        return 'ALARM'
    got = A['vals']
    if all(got.get(k) == v for k, v in m['expected'].items()):
        return 'MATCH'
    if any(got.get(k) == 'NK' for k in m['expected']):
        return 'NK'
    return 'WRONG'


def load(d):
    man = {}
    for l in open(os.path.join(d, 'manifest.jsonl')):
        m = json.loads(l)
        man[m['id']] = m
    res = []
    for l in open(os.path.join(d, 'results.jsonl')):
        r = json.loads(l)
        res.append((r, man[r['id']], classify(r, man[r['id']])))
    return res


if __name__ == '__main__':
    d = sys.argv[1]
    rs = load(d)
    if len(sys.argv) > 2:
        for r, m, c in sorted(rs, key=lambda t: (t[1]['shape'], t[1]['variant'], t[1]['its'])):
            if c == sys.argv[2]:
                print(r['id'], 'exp', m['expected'], 'A', r['A']['status'], r['A']['vals'], 'B', r['B']['status'],
                      r['B']['vals'], r['A']['stats'].get('steps'), r['B']['stats'].get('steps'), r['A']['err_head'][:80].replace('\n', ' '))
    else:
        tot = collections.Counter(c for _, _, c in rs)
        print(dict(tot), len(rs))
        by = collections.defaultdict(collections.Counter)
        for _, m, c in rs:
            by[m['shape']][c] += 1
        for s, cn in sorted(by.items()):
            print(s, dict(cn))
