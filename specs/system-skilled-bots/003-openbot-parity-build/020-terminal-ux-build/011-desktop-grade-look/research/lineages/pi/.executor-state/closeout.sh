#!/usr/bin/env bash
# Runs the deep-research synthesis close-out exactly as the workflow's
# step_convergence_report does, then hands each staged event to the append
# gateway. Kept as a script so the command is one direct executor call.
set -u
cd /Users/michelkerkmeester/worktrees/public/646-openbot-020-011-desktop-grade-look

ART="specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/011-desktop-grade-look/research/lineages/pi"
EVENT_DIR="$ART/.executor-state/closeout"
mkdir -p "$EVENT_DIR"

node .skilled/skills/system-deep-loop/runtime/scripts/synthesis-closeout.cjs \
  --mode research \
  --event-dir "$EVENT_DIR" \
  --artifact-dir "$ART" \
  --state-log "$ART/deep-research-state.jsonl" \
  --registry "$ART/findings-registry.json" \
  --output "$ART/research.md" \
  --dashboard "$ART/deep-research-dashboard.md" \
  --stop-reason maxIterationsReached \
  --answered-count 6 \
  --total-questions 6
NODE_STATUS=$?
echo "CLOSEOUT_EXIT=$NODE_STATUS"

for eventFile in "$EVENT_DIR"/*.json; do
  [ -e "$eventFile" ] || continue
  echo "event: $eventFile"
  node .skilled/skills/system-deep-loop/runtime/scripts/append-mode-event.cjs \
    --mode research \
    --run-directory "$ART" \
    --event-json "$eventFile"
  GATEWAY_STATUS=$?
  echo "GATEWAY_EXIT=$GATEWAY_STATUS"
  if [ "$GATEWAY_STATUS" -ne 0 ]; then
    exit "$GATEWAY_STATUS"
  fi
done

exit "$NODE_STATUS"
