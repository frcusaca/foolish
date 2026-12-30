#!/usr/bin/env python3
"""Mid-run equivalence: stop A and B at the same step budget while the nesting is deep and compare the partial
state they print (the budget ALARM prints the unfinished brane), the step count and the slot count.
usage: midrun.py SEED ITS BUDGETS      e.g.  midrun.py 71 60,150 1000,3000,7777,20000"""
import os, re, subprocess, sys, tempfile, concurrent.futures as cf
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen
CLI = os.environ.get('FOOLISH_CLI', '/yolo/target/foolish/foop-37-deep/release/foolish-cli')
STAT = re.compile(r'STATS steps=(\d+) slots=(\d+) max_path_depth=(\d+)')


def run(path, budget, ref):
    env = dict(os.environ, FOOLISH_STATS='1')
    if ref:
        env.update(FOOLISH_STEPPER='reference', FOOLISH_MAX_DEPTH='1000000')
    p = subprocess.run(['bash', '-c', 'ulimit -s unlimited; exec timeout 300 %s run --max-steps %d %s' % (CLI, budget, path)],
                       capture_output=True, text=True, errors='replace', env=env)
    m = STAT.search(p.stderr)
    err = '\n'.join(l for l in p.stderr.split('\n') if not l.startswith(('STATS', 'CLIMB')))
    return p.returncode, p.stdout + '\n--stderr--\n' + err, m.groups() if m else None


def one(job):
    path, budget = job
    a, b = run(path, budget, False), run(path, budget, True)
    return path, budget, a[0] == b[0] and a[1] == b[1] and a[2][:2] == b[2][:2], a[2], 'ALARM' in a[1]


if __name__ == '__main__':
    seed, its, budgets = int(sys.argv[1]), [int(x) for x in sys.argv[2].split(',')], [int(x) for x in sys.argv[3].split(',')]
    d = tempfile.mkdtemp(prefix='midrun', dir=os.environ.get('MIDRUN_DIR', '/yolo/tmp/deep'))
    jobs = []
    for shape, (f, nv) in gen.SHAPES.items():
        for v in range(nv):
            for it in its:
                r = gen.build(seed, shape, v, it)
                if r is None:
                    continue
                p = os.path.join(d, '%s-v%d-n%d.foo' % (shape, v, it))
                open(p, 'w').write(r[0])
                jobs += [(p, bud) for bud in budgets]
    bad = alarms = deep = 0
    with cf.ThreadPoolExecutor(40) as ex:
        for path, bud, same, st, alarm in ex.map(one, jobs):
            alarms += alarm
            deep += bool(st) and int(st[2]) > 100
            if not same:
                bad += 1
                print('DIFFERENT', path, bud, st)
    print('runs', len(jobs), 'ended in the budget ALARM', alarms, 'with path depth > 100', deep, 'different', bad)
