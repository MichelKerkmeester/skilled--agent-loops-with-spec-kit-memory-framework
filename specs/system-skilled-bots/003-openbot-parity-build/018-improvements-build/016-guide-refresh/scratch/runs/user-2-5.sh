#!/usr/bin/env bash
# Runs the user guide's bash blocks in throwaway worlds and leaves one transcript per block.
# Every world is a mktemp folder removed at the end, so a rerun starts from nothing and
# overwrites the transcripts it wrote last time.

set -uo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
. "$HERE/../world.sh"
TX="$HERE/../../evidence/transcripts"

# The host fakes let a world's own stub run only when its path sits under the temp
# root they read from os.tmpdir(). On macOS that is the /var form while mktemp
# reports the /private/var form, so the physical path is exported once here.
TMPDIR="$(cd "${TMPDIR:-/tmp}" && pwd -P)"
export TMPDIR

RECIPE="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs"

# Runs the recipe helper against the world's checkout, with the world's home.
recipe() { _benv "$NODE" "$RECIPE" "$@"; }

# Prints the id of the newest needs-you item still waiting for an answer, so a block
# can name the item the run before it parked.
item_id() {
  "$NODE" -e '
    const fs = require("node:fs");
    const path = require("node:path");
    const root = process.argv[1];
    const found = [];
    for (const key of fs.readdirSync(root)) {
      const folder = path.join(root, key, "needs-you");
      if (!fs.existsSync(folder)) continue;
      for (const name of fs.readdirSync(folder)) {
        const item = JSON.parse(fs.readFileSync(path.join(folder, name), "utf8"));
        if (item.answer === null || item.answer === undefined) found.push([item.createdAt, item.id]);
      }
    }
    found.sort();
    if (found.length === 0) process.exit(1);
    process.stdout.write(found[found.length - 1][1]);
  ' "$W/state"
}

# ── 2. QUICK START ──────────────────────────────────────────────────
mkworld

tx_begin "$TX/user-mkdir.txt"
tx "$TX/user-mkdir.txt" "mkdir -p bots/digest" "mkdir -p bots/digest"

tx_begin "$TX/user-check.txt"
txo "$TX/user-check.txt" "printf -- '---\nid: digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nSummarize the commits merged since the last run in five bullet points.\n' > bots/digest/BOT.md"
txo "$TX/user-check.txt" "cat bots/digest/BOT.md"
tx "$TX/user-check.txt" "node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs ." "check"

tx_begin "$TX/user-run.txt"
tx "$TX/user-run.txt" "bots run digest" "pbots run digest"

tx_begin "$TX/user-status.txt"
tx "$TX/user-status.txt" "bots status" "pbots status"

# ── 3. WRITE A BOT ──────────────────────────────────────────────────
tx_begin "$TX/user-routine-check.txt"
txo "$TX/user-routine-check.txt" "printf -- \"---\nid: digest\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\nroutine:\n  what: the nightly report\n  starts:\n    - {kind: cron, expression: \\\"0 2 * * *\\\"}\n  does: act\n  until: the report is filed\n  until_check: test -f reports/nightly.md\n---\nWrite tonight's report to reports/nightly.md.\n\" > bots/digest/BOT.md"
txo "$TX/user-routine-check.txt" "cat bots/digest/BOT.md"
tx "$TX/user-routine-check.txt" "node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs ." "check"

tx_begin "$TX/user-floor-check.txt"
txo "$TX/user-floor-check.txt" "sed -i '' -e 's|0 2 \\* \\* \\*|*/5 * * * *|' bots/digest/BOT.md"
txo "$TX/user-floor-check.txt" "cat bots/digest/BOT.md"
tx "$TX/user-floor-check.txt" "node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs ." "check"

rmworld

# ── 4. RUN AND ANSWER ───────────────────────────────────────────────
mkworld

tx_begin "$TX/user-park-run.txt"
txo "$TX/user-park-run.txt" "mkdir -p bots/digest"
txo "$TX/user-park-run.txt" "printf -- '---\nid: digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nSummarize the commits merged since the last run.\nAsk me before you send the summary to the team.\nSTUB:park-edit=summary-draft.txt\n' > bots/digest/BOT.md"
txo "$TX/user-park-run.txt" "cat bots/digest/BOT.md"
tx "$TX/user-park-run.txt" "bots run digest" "pbots run digest"
ITEM="$(item_id)"

tx_begin "$TX/user-inbox.txt"
tx "$TX/user-inbox.txt" "bots inbox" "pbots inbox"

tx_begin "$TX/user-answer.txt"
tx "$TX/user-answer.txt" "bots answer <item-id> yes" "pbots answer $ITEM yes"

tx_begin "$TX/user-drain.txt"
tx "$TX/user-drain.txt" "bots drain" "pbots drain"

# The scope-always block asks for a stored rule, so it needs an open item of its own.
tx_begin "$TX/user-scope-always.txt"
txo "$TX/user-scope-always.txt" "pbots run digest"
ITEM="$(item_id)"
tx "$TX/user-scope-always.txt" "bots answer <item-id> yes --scope always 2>&1 | head -n 1" "pbots answer $ITEM yes --scope always 2>&1 | head -n 1"

# The chat block talks to a bot that finishes rather than parks, so the item the refused
# grant left open is answered first, the body loses its park line and the run before the
# message leaves a completed record.
tx_begin "$TX/user-chat.txt"
txo "$TX/user-chat.txt" "pbots answer $ITEM yes"
txo "$TX/user-chat.txt" "pbots drain"
txo "$TX/user-chat.txt" "printf -- '---\nid: digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nSummarize the commits merged since the last run.\n' > bots/digest/BOT.md"
txo "$TX/user-chat.txt" "cat bots/digest/BOT.md"
txo "$TX/user-chat.txt" "pbots run digest"
tx "$TX/user-chat.txt" "bots chat digest --message \"What changed today?\"" "pbots chat digest --message \"What changed today?\""

tx_begin "$TX/user-transcript.txt"
tx "$TX/user-transcript.txt" "bots chat digest --transcript" "pbots chat digest --transcript"

rmworld

# ── 5. SCHEDULE AND STOP ────────────────────────────────────────────
mkworld

tx_begin "$TX/user-schedule-install.txt"
txo "$TX/user-schedule-install.txt" "mkdir -p bots/digest"
txo "$TX/user-schedule-install.txt" "printf -- '---\nid: digest\ntrigger: {kind: cron, expression: \"0 2 * * *\"}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nSummarize the commits merged since the last run.\n' > bots/digest/BOT.md"
txo "$TX/user-schedule-install.txt" "cat bots/digest/BOT.md"
txo "$TX/user-schedule-install.txt" "pbots run digest"
tx "$TX/user-schedule-install.txt" "bots schedule install digest" "sbots schedule install digest"

tx_begin "$TX/user-enable.txt"
tx "$TX/user-enable.txt" "bots enable digest" "sbots enable digest"

tx_begin "$TX/user-pause-resume.txt"
tx "$TX/user-pause-resume.txt" "bots pause digest" "sbots pause digest"
tx "$TX/user-pause-resume.txt" "bots resume digest" "sbots resume digest"

tx_begin "$TX/user-schedule-uninstall.txt"
tx "$TX/user-schedule-uninstall.txt" "bots schedule uninstall digest" "sbots schedule uninstall digest"

rmworld

# ── A STANDING GRANT, WITH ITS EXPIRY ───────────────────────────────
# The question names one kind, so the answer can write a grant for it.
mkworld

tx_begin "$TX/user-scope-expires.txt"
txo "$TX/user-scope-expires.txt" "mkdir -p bots/digest"
txo "$TX/user-scope-expires.txt" "printf -- '---\nid: digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nSummarize the commits merged since the last run.\nAsk me before you send the summary to the team.\nSTUB:decide=Send the report to the team?\n' > bots/digest/BOT.md"
txo "$TX/user-scope-expires.txt" "cat bots/digest/BOT.md"
txo "$TX/user-scope-expires.txt" "pbots run digest"
ITEM="$(item_id)"
tx "$TX/user-scope-expires.txt" "bots answer <item-id> yes --scope always --expires 8" "pbots answer $ITEM yes --scope always --expires 8"
tx "$TX/user-scope-expires.txt" "bots grants list" "pbots grants list"
tx "$TX/user-scope-expires.txt" "bots grants revoke <grant-id>" "pbots grants revoke digest.send"
tx "$TX/user-scope-expires.txt" "bots grants list" "pbots grants list"

rmworld

# ── THE RUN HISTORY ─────────────────────────────────────────────────
mkworld

tx_begin "$TX/user-runs.txt"
txo "$TX/user-runs.txt" "mkdir -p bots/digest"
txo "$TX/user-runs.txt" "printf -- '---\nid: digest\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nSummarize the commits merged since the last run.\n' > bots/digest/BOT.md"
txo "$TX/user-runs.txt" "pbots run digest"
tx "$TX/user-runs.txt" "bots runs" "pbots runs"

rmworld

# ── THE NEXT FIRE TIMES ─────────────────────────────────────────────
mkworld

tx_begin "$TX/user-schedule-preview.txt"
txo "$TX/user-schedule-preview.txt" "mkdir -p bots/digest"
txo "$TX/user-schedule-preview.txt" "printf -- '---\nid: digest\ntrigger: {kind: cron, expression: \"0 2 * * *\"}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nSummarize the commits merged since the last run.\n' > bots/digest/BOT.md"
tx "$TX/user-schedule-preview.txt" "bots schedule preview digest" "sbots schedule preview digest"

rmworld

# ── THE QUEUE DRAIN JOB ─────────────────────────────────────────────
mkworld

tx_begin "$TX/user-drain-job.txt"
tx "$TX/user-drain-job.txt" "bots schedule install drain" "sbots schedule install drain"
tx "$TX/user-drain-job.txt" "bots enable drain" "sbots enable drain"

rmworld

# ── A SHIPPED RECIPE ────────────────────────────────────────────────
mkworld

tx_begin "$TX/user-recipe.txt"
tx "$TX/user-recipe.txt" "node .skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs nightly-report . --param bot_id=nightly-report" "recipe nightly-report . --param bot_id=nightly-report"
txo "$TX/user-recipe.txt" "cat bots/nightly-report/BOT.md"
tx "$TX/user-recipe.txt" "node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs ." "check"

rmworld

echo "transcripts: $TX"
ls "$TX"/user-*.txt
