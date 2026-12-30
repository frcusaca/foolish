#!/bin/bash
# usage: run.sh file.foo [max-steps] [box-seconds] [rss-kill-kb]
# Writes <file>.out/.err/.sum. A watcher samples the child's peak RSS (VmHWM) every 2 s, enforces the box and a
# memory cap, so a timed-out run still has a peak. Wall time is taken the moment the child exits.
B=/yolo/target/foolish/foop-37-euler3/release/foolish-cli
f=$1; ms=${2:-100000000000}; to=${3:-1200}; cap=${4:-34000000}
ulimit -s unlimited
start=$(date +%s%N)
FOOLISH_STATS=1 /usr/bin/time -f "%e %M" -o ${f%.foo}.time $B run --max-steps $ms $f > ${f%.foo}.out 2> ${f%.foo}.err &
pid=$!
w=${f%.foo}.watch; echo "peak=0 status=done" > $w
( peak=0; status=done
  while kill -0 $pid 2>/dev/null; do
    c=$(pgrep -P $pid | head -1); h=$(awk '/VmHWM/{print $2}' /proc/${c:-0}/status 2>/dev/null); [ -n "$h" ] && peak=$h
    now=$(date +%s%N)
    if (( (now - start) / 1000000000 > to )); then status=TIMEOUT; kill -9 $c $pid; fi
    if [ "$peak" -gt "$cap" ]; then status=MEMKILL; kill -9 $c $pid; fi
    echo "peak=$peak status=$status" > $w
    sleep 2
  done ) &
wt=$!
wait $pid; rc=$?
end=$(date +%s%N); ms_=$(( (end - start) / 1000000 ))
sleep 0.1; kill $wt 2>/dev/null; wait $wt 2>/dev/null
[ -s ${f%.foo}.time ] && read tsec tkb < ${f%.foo}.time
. <(tr ' ' '\n' < $w)
{ echo "file=$f status=$status rc=$rc secs=$((ms_/1000)).$(printf %03d $((ms_%1000))) peak_kb=$peak time_says="$tsec s $tkb KB""
  grep -E 'want' ${f%.foo}.out | tail -2; grep -E 'STATS' ${f%.foo}.err; } > ${f%.foo}.sum
cat ${f%.foo}.sum
