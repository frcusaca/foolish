"""Run each problem at a ladder of growing bounds; stop a problem's ladder at its first timeout or wrong answer.
Output: scaling/ladder.tsv (problem, bound, expected, got, seconds, peak_kb, steps, slots, climb_branes, pattern_matches)."""
import re, subprocess, sys, threading, time, os
sys.path.insert(0, ".")
import reference as R
B = '/yolo/target/foolish/foop-37-euler3/release/foolish-cli'
TO = int(os.environ.get('LADDER_TIMEOUT', '600'))

def sub(src, pairs):
    s = open(src).read()
    for a, b in pairs:
        assert a in s, (src, a)
        s = s.replace(a, b)
    return s

def run(name, text, tag):
    path = f'scaling/{name}_{tag}.foo'
    open(path, 'w').write(text)
    t0 = time.time()
    p = subprocess.run(f"ulimit -s unlimited; FOOLISH_STATS=1 timeout {TO} /usr/bin/time -f 'TIME %e %M' {B} run --max-steps 100000000000 {path}",
                       shell=True, capture_output=True, text=True, executable='/bin/bash')
    open(path[:-4] + '.out', 'w').write(p.stdout); open(path[:-4] + '.err', 'w').write(p.stderr)
    m = re.search(r'TIME (\S+) (\d+)', p.stderr)
    got = None
    for l in p.stdout.splitlines():
        if 'want' in l: got = l.split('=')[-1].strip().split()[0] if '=' in l else None
    st = dict(re.findall(r'(\w+)=(\d+)', next((l for l in p.stderr.splitlines() if l.startswith('STATS')), '')))
    return got, (m.group(1) if m else f'TIMEOUT>{TO}'), (m.group(2) if m else ''), st

def ladder(name, src, params, make, expect):
    for prm in params:
        text = make(src, prm)
        got, secs, kb, st = run(name, text, str(prm))
        exp = str(expect(prm))
        row = [name, str(prm), exp, str(got), secs, kb, st.get('steps', ''), st.get('slots', ''), st.get('climb_branes', ''), st.get('pattern_matches', '')]
        with LOCK: open('scaling/ladder.tsv', 'a').write('\t'.join(row) + '\n')
        print('\t'.join(row), flush=True)
        if secs.startswith('TIMEOUT') or got != exp: return

LOCK = threading.Lock()
jobs = {
 'p04': ('p04.foo', [20, 30, 45, 60, 99], lambda s, t: sub(s, [("at_low_end = {b, 100, 'eq}", "at_low_end = {b, 10, 'eq}"), ("{a, 100, 'lt}", "{a, 10, 'lt}"), ("a = 999; b = 999", f"a = {t}; b = {t}"), ("want_906609", "want_x")]), lambda t: R.p4(10, t)),
 'p07': ('p07.foo', [10, 30, 100, 300, 1000, 3000], lambda s, n: sub(s, [("n = 10001;", f"n = {n};"), ("want_104743", "want_x")]), R.p7),
 'p10': ('p10.foo', [100, 300, 1000, 3000, 10000, 30000], lambda s, n: sub(s, [("{c, 2000000, 'gt}", f"{{c, {n}, 'gt}}"), ("want_142913828922", "want_x")]), R.p10),
 'p12': ('p12.foo', [3, 5, 10, 20, 40, 80], lambda s, k: sub(s, [("{c, 500, 'gt}", f"{{c, {k}, 'gt}}"), ("want_76576500", "want_x")]), R.p12),
 'p14': ('p14.foo', [10, 30, 100, 300, 1000, 3000], lambda s, n: sub(s, [("{s, 1000000, 'eq}", f"{{s, {n}, 'eq}}"), ("want_837799", "want_x")]), R.p14),
 'p21': ('p21.foo', [100, 300, 1000, 3000, 10000], lambda s, n: sub(s, [("{a, 10000, 'eq}", f"{{a, {n}, 'eq}}"), ("want_31626", "want_x")]), R.p21),
}
# arguments: `name` (the whole ladder) or `name=v1,v2,...` (just those rungs)
ts = []
for a in (sys.argv[1:] or list(jobs)):
    n, _, rungs = a.partition('=')
    ps = [int(x) for x in rungs.split(',')] if rungs else jobs[n][1]
    ts.append(threading.Thread(target=ladder, args=(n, jobs[n][0], ps, jobs[n][2], jobs[n][3])))
for t in ts: t.start()
for t in ts: t.join()
