#!/usr/bin/env bash
# Restores the advisor files this phase modified, the tune's phrase boosts and the
# explainer write verbs with their tests, and rebuilds the advisor dist.
set -euo pipefail
cd "$(git -c core.fsmonitor=false rev-parse --show-toplevel)"
git -c core.fsmonitor=false restore --source=HEAD -- .skilled/skills/system-skilled-advisor/runtime/lib/scorer/lanes/explicit.ts \
  .skilled/skills/system-skilled-advisor/runtime/lib/scorer/text.ts \
  .skilled/skills/system-skilled-advisor/runtime/tests/scorer/read-only-explainer.vitest.ts
npm --prefix .skilled/skills/system-skilled-advisor/runtime run build
