cd /yolo/foolish/.claude/worktrees/foop-37-perf/docs/todo/euler-real2
export LADDER_TIMEOUT=600
for a in p07=100,300,500 p10=1000,3000 p14=100,300,1000 p21=300,1000 p04=45,60,75 p12=20,40; do python3 -I ladder.py $a; done
