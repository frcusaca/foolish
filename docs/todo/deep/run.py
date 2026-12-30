#!/usr/bin/env python3
"""Run every program of a manifest under three configurations and classify.

usage: run.py DIR [--workers N] [--timeout S] [--btimeout S] [--noref] [--only SUBSTR] [--maxits N] [--minits N]
Config A  : the new stepper, DEFAULT 8 MB stack (`ulimit -s 8192`), what users run.
Config A0 : only when A died: the new stepper with `ulimit -s unlimited` (tells a native-stack overflow from a bug).
Config B  : FOOLISH_STEPPER=reference FOOLISH_MAX_DEPTH=1000000 under `ulimit -s unlimited` (old descent, cap lifted).
Writes DIR/results.jsonl (one line per program).  FOOLISH_CLI selects the binary.
"""
import json, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

CLI = os.environ.get('FOOLISH_CLI', '/yolo/target/foolish/foop-37-deep/release/foolish-cli')
MAXSTEPS = '100000000'
STAT = re.compile(r'STATS steps=(\d+) slots=(\d+) max_path_depth=(\d+) descent_visits=(\d+)')
LINE = re.compile(r'^  (r\d+) =[$^@]? (.*?);?\s*$')


def run(path, stack, env_extra, timeout):
    env = dict(os.environ, FOOLISH_STATS='1', **env_extra)
    cmd = 'ulimit -s %s; exec timeout %d %s run --max-steps %s %s' % (stack, timeout, CLI, MAXSTEPS, path)
    t = time.time()
    p = subprocess.run(['bash', '-c', cmd], capture_output=True, text=True, errors='replace', env=env)
    el = time.time() - t
    m = STAT.search(p.stderr)
    stats = dict(zip(('steps', 'slots', 'path', 'visits'), map(int, m.groups()))) if m else {}
    return {'rc': p.returncode, 'out': p.stdout, 'err_head': '\n'.join(
        l for l in p.stderr.split('\n') if not l.startswith(('STATS', 'CLIMB')))[:600], 'stats': stats,
        'secs': round(el, 2)}


def values(out):
    res = {}
    for ln in out.split('\n'):
        m = LINE.match(ln)
        if m:
            v = re.sub(r'\s*!!.*$', '', m.group(2)).strip()
            res[m.group(1)] = 'NK' if ('!! NK' in m.group(2) or v == '???') else v
    res['nest'] = str(sum(1 for ln in out.split('\n') if ln.strip() == 'x = {'))
    return res


def status(r):
    low = (r['out'] + r['err_head']).lower()
    if r['rc'] == 124:
        return 'TIMEOUT'
    if r['rc'] != 0 or 'panicked' in low or 'overflow' in low:
        return 'CRASH'
    if 'ALARM' in r['out'] or 'ALARM' in r['err_head']:
        return 'ALARM'
    return 'OK'


def one(args):
    d, rec, timeout, btimeout, noref = args
    path = os.path.join(d, rec['id'] + '.foo')
    A = run(path, '8192', {}, timeout)
    res = {'id': rec['id']}
    A0 = None
    if status(A) in ('CRASH', 'TIMEOUT'):
        A0 = run(path, 'unlimited', {}, timeout)
    if noref:
        res['A'] = {k: A[k] for k in ('rc', 'stats', 'secs', 'err_head')}
        res['A']['status'] = status(A)
        res['A']['vals'] = values(A['out'])
        res['A']['outhash'] = hash(A['out'])
        if A0:
            res['A0'] = {k: A0[k] for k in ('rc', 'stats', 'secs', 'err_head')}
            res['A0']['status'] = status(A0)
            res['A0']['vals'] = values(A0['out'])
            res['A0']['outhash'] = hash(A0['out'])
        res['B'] = {'rc': None, 'stats': {}, 'secs': 0, 'err_head': '', 'status': 'SKIPPED', 'vals': {}, 'outhash': 0}
        return res
    B = run(path, 'unlimited', {'FOOLISH_STEPPER': 'reference', 'FOOLISH_MAX_DEPTH': '1000000'}, btimeout)
    res['A'] = {k: A[k] for k in ('rc', 'stats', 'secs', 'err_head')}
    res['A']['status'] = status(A)
    res['A']['vals'] = values(A['out'])
    res['A']['outhash'] = hash(A['out'])
    if A0:
        res['A0'] = {k: A0[k] for k in ('rc', 'stats', 'secs', 'err_head')}
        res['A0']['status'] = status(A0)
        res['A0']['vals'] = values(A0['out'])
        res['A0']['outhash'] = hash(A0['out'])
    res['B'] = {k: B[k] for k in ('rc', 'stats', 'secs', 'err_head')}
    res['B']['status'] = status(B)
    res['B']['vals'] = values(B['out'])
    res['B']['outhash'] = hash(B['out'])
    return res


def _unordered(ex, items):
    import concurrent.futures as cf
    futs = [ex.submit(one, it) for it in items]
    for f in cf.as_completed(futs):
        yield f.result()


def main():
    d = sys.argv[1]
    workers, timeout, btimeout, noref, only, lo, hi = 24, 60, None, False, None, 0, 10 ** 9
    a = sys.argv[2:]
    while a:
        k = a.pop(0)
        if k == '--workers': workers = int(a.pop(0))
        elif k == '--timeout': timeout = int(a.pop(0))
        elif k == '--btimeout': btimeout = int(a.pop(0))
        elif k == '--noref': noref = True
        elif k == '--only': only = a.pop(0)
        elif k == '--maxits': hi = int(a.pop(0))
        elif k == '--minits': lo = int(a.pop(0))
    recs = [json.loads(l) for l in open(os.path.join(d, 'manifest.jsonl'))]
    recs = [r for r in recs if (only is None or only in r['id']) and lo <= r['its'] <= hi]
    done = set()
    rp = os.path.join(d, 'results.jsonl')
    if os.path.exists(rp):
        done = {json.loads(l)['id'] for l in open(rp)}
    recs = [r for r in recs if r['id'] not in done]
    with open(rp, 'a') as out, ThreadPoolExecutor(workers) as ex:
        for res in ex.map(one, [(d, r, timeout, btimeout or timeout, noref) for r in recs]) if False else _unordered(ex, [(d, r, timeout, btimeout or timeout, noref) for r in recs]):
            out.write(json.dumps(res) + '\n')
            out.flush()


if __name__ == '__main__':
    main()
