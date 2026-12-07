#!/bin/bash
S=/Users/michelkerkmeester/MEGA/Development/Skilled/.skilled/skills/.state/openbot-build/pi-worker.sh
W=/Users/michelkerkmeester/worktrees/public/656-openbot-closeout-crate
B=/Users/michelkerkmeester/worktrees/public/656-openbot-closeout-crate/specs/system-skilled-bots/004-continuous-improvement/003-open-items-closeout/007-terminal-visual-recommendations/scratch/doc-briefs
running() { local n=0; for f in $B/outcome-*.txt; do grep -q OUTCOME "$f" || n=$((n+1)); done; echo $n; }
while read rel; do n=$(basename $rel)
  while [ $(running) -ge 8 ]; do sleep 10; done
  : > $B/outcome-$n.txt
  (bash $S $W x c007 doc-$n $B/brief-$n.md > $B/outcome-$n.txt 2>&1 &)
  sleep 1
done < $B/wave2.txt
while [ $(running) -gt 0 ]; do sleep 15; done
grep -h OUTCOME $B/outcome-*.txt | grep -c finished
grep -h OUTCOME $B/outcome-*.txt | grep -v "outcome=finished"
