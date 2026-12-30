cd /yolo/foolish/.claude/worktrees/foop-37-perf/docs/todo/euler-real2
export LADDER_TIMEOUT=900
for a in p04=99 p07=700 p10=10000 p12=60; do python3 -I ladder.py $a; done
