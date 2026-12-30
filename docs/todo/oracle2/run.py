#!/usr/bin/env python3
"""Run every program of a manifest with `timeout 20`, classify, write results.jsonl.

usage: run.py DIR [CLI]   (DIR holds manifest.jsonl and the .foo files)
Classes: MATCH, WRONG (silent wrong value), NK, ALARM, PANIC (nonzero exit / panicked / overflow / timeout),
PENDING (a result printed back unevaluated).  Per-program class priority: PANIC > WRONG > ALARM > NK > PENDING > MATCH.
"""
import json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

CLI = os.environ.get('FOOLISH_CLI', '/yolo/target/foolish/foop-37-oracle2/debug/foolish-cli')
LINE = re.compile(r'^  (r\d+) =[$^@]? (.*)$')


def classify_output(text, expected):
    res = {}
    for ln in text.split('\n'):
        m = LINE.match(ln)
        if m:
            val = m.group(2)
            nk = '!! NK' in val
            val = re.sub(r'\s*!!.*$', '', val).rstrip(';').strip()
            res[m.group(1)] = ('NK' if (nk or val == '???') else val)
    cls = {}
    for k, ev in expected.items():
        got = res.get(k)
        if ev == 'PARSE':        # an index literal out of 32 bits is a compile error, not a panic
            cls[k] = 'MATCH' if 'index literal out of range' in text else 'WRONG'
            continue
        if ev.startswith('WAIT:'):   # waits, or finally shows the value its target has: neither is a defect
            if got is None or not re.fullmatch(r"-?\d+|'True|'False|NK", got):
                cls[k] = 'MATCH'
            elif got == ev[5:]:
                cls[k] = 'RESOLVED'
            else:
                cls[k] = 'WRONG' if got != 'NK' else 'NK'
            continue
        if ev == 'WAIT':         # a read over a not-yet-stepped statement waits; a concrete value is reported apart
            if got is None or not re.fullmatch(r"-?\d+|'True|'False|NK", got):
                cls[k] = 'MATCH'
            else:
                cls[k] = 'WAITVAL' if got != 'NK' else 'NK'
            continue
        if got is None:
            cls[k] = 'PENDING'
        elif got == ev:
            cls[k] = 'MATCH'
        elif got == 'NK':
            cls[k] = 'NK'
        elif re.fullmatch(r"-?\d+|'True|'False", got):
            cls[k] = 'WRONG'
        else:
            cls[k] = 'PENDING'
    return res, cls


def run_one(cli, path, timeout=20):
    try:
        p = subprocess.run(['timeout', str(timeout), cli, 'run', path], capture_output=True, text=True,
                           errors='replace')
    except Exception as e:  # noqa
        return 99, '', str(e)
    return p.returncode, p.stdout, p.stderr


def program_class(rc, out, err, cls):
    low = (out + err).lower()
    if any(v == 'MATCH' for v in cls.values()) and 'index literal out of range' in low and 'panicked' not in low:
        return 'MATCH'
    if rc != 0 or 'panicked' in low or 'stack overflow' in low or 'sigabrt' in low or 'overflowed its stack' in low:
        return 'PANIC' if rc != 124 else 'HANG'
    if 'ALARM' in out or 'ALARM' in err:
        return 'ALARM'
    vals = set(cls.values())
    if 'WRONG' in vals:
        return 'WRONG'
    if 'WAITVAL' in vals:
        return 'WAITVAL'
    if 'RESOLVED' in vals and not (vals - {'MATCH', 'RESOLVED'}):
        return 'RESOLVED'
    if 'NK' in vals and not all(v in ('MATCH', 'NK') for v in vals):
        return 'NK'
    if 'NK' in vals and 'MATCH' not in vals:
        return 'NK'
    if 'PENDING' in vals:
        return 'PENDING'
    if 'NK' in vals:
        return 'NK'
    return 'MATCH'


def main():
    d = sys.argv[1]
    cli = sys.argv[2] if len(sys.argv) > 2 else CLI
    items = [json.loads(l) for l in open(os.path.join(d, 'manifest.jsonl'))]
    outp = os.path.join(d, 'results.jsonl')
    done = set()
    if os.path.exists(outp):
        done = {json.loads(l)['id'] for l in open(outp)}
    f = open(outp, 'a')

    def work(it):
        path = os.path.join(d, it['id'] + '.foo')
        rc, out, err = run_one(cli, path)
        res, cls = classify_output(out + "\n" + err, it["expected"])
        # an ALARM / panic invalidates per-result classes
        pc = program_class(rc, out, err, cls)
        return {'id': it['id'], 'fam': it['fam'], 'class': pc, 'rc': rc, 'got': res, 'exp': it['expected'],
                'cls': cls, 'err': err[-300:] if rc != 0 else ''}
    todo = [it for it in items if it['id'] not in done]
    with ThreadPoolExecutor(max_workers=6) as ex:
        for r in ex.map(work, todo):
            f.write(json.dumps(r) + '\n')
            f.flush()


if __name__ == '__main__':
    main()
