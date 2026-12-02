#!/usr/bin/env bash
# Runs the user guide's loop and workflow blocks in throwaway worlds and leaves one transcript per block.
# Every world is a mktemp folder removed at the end, so a rerun starts from nothing and
# overwrites the transcripts it wrote last time.

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
. "$HERE/../world.sh"
TX="$HERE/../../evidence/transcripts"

set -uo pipefail

# The host fakes let a world's own stub run only when its path sits under the temp
# root they read from os.tmpdir(). On macOS that is the /var form while mktemp
# reports the /private/var form, so the physical path is exported once here.
TMPDIR="$(cd "${TMPDIR:-/tmp}" && pwd -P)"
export TMPDIR

# Runs the bots CLI with the run marker set, so the child-write bar answers.
refbots() {
  _benv SKILLED_BOT_RUN_ID=demo PATH="$W/fakebin:$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" \
    "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"
}

# Prints the id of the first open needs-you item.
first_item() { pbots inbox | head -n 1 | cut -f2; }

# Writes one BOT.md through the transcript, so the file the block reads is in the record.
write_bot() {
  local t="$1" id="$2" text="$3"
  txo "$t" "mkdir -p bots/$id"
  txo "$t" "cat > bots/$id/BOT.md <<'BOT'
$text
BOT"
}

# ── RECIPE 1: A NIGHTLY JOB THAT ENDS ITSELF ────────────────────────
read -r -d '' DIGEST_BOT <<'BOT' || true
---
id: digest
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
routine:
  what: the nightly report
  starts:
    - {kind: cron, expression: "0 2 * * *"}
  does: act
  until: the report is filed
  until_check: test -f reports/nightly.md
---
Write tonight's report to reports/nightly.md.
BOT

mkworld
T="$TX/recipe-1.txt"
tx_begin "$T"
write_bot "$T" digest "$DIGEST_BOT"
tx "$T" "node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs ." "check"
tx "$T" "bots schedule install digest" "sbots schedule install digest"
tx "$T" "bots enable digest" "sbots enable digest"
tx "$T" "bots routines" "pbots routines"

# ── RECIPE 1, THE END CONDITION ─────────────────────────────────────
T="$TX/recipe-1-end.txt"
tx_begin "$T"
txs "$T" "the report is made by hand, standing in for what the run writes, because the stub executor writes no files"
txo "$T" "mkdir -p reports && printf '# Nightly report\n' > reports/nightly.md"
tx "$T" "bots run digest" "pbots run digest"
tx "$T" "bots run digest" "pbots run digest"
tx "$T" "bots schedule uninstall digest" "sbots schedule uninstall digest"
rmworld

# ── RECIPE 2: A QUEUE WORKER FED BY A SCRIPT OR CI ──────────────────
read -r -d '' TRIAGE_QUEUE_BOT <<'BOT' || true
---
id: triage
trigger: {kind: queue, name: events}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Read the event in the prompt and write a one-line triage note.
BOT

mkworld
T="$TX/recipe-2.txt"
tx_begin "$T"
write_bot "$T" triage "$TRIAGE_QUEUE_BOT"
tx "$T" "bots run triage" "pbots run triage"
tx "$T" 'bots enqueue triage --source ci --event-id build-4812 --prompt "Build 4812 failed on main."' \
  'pbots enqueue triage --source ci --event-id build-4812 --prompt "Build 4812 failed on main."'
tx "$T" 'bots enqueue triage --source ci --event-id build-4812 --prompt "Build 4812 failed on main."' \
  'pbots enqueue triage --source ci --event-id build-4812 --prompt "Build 4812 failed on main."'
tx "$T" "bots drain" "pbots drain"
rmworld

# ── RECIPE 2, THE COMMIT INSTEAD OF AN EVENT ID ─────────────────────
read -r -d '' TRIAGE_HOOK_BOT <<'BOT' || true
---
id: triage
trigger: {kind: git-hook}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Read the event in the prompt and write a one-line triage note.
BOT

mkworld
T="$TX/recipe-2-git.txt"
tx_begin "$T"
txs "$T" "the operator sets gitHookTrigger in bots/config.json, as the paragraph above the block says"
txo "$T" "cat > bots/config.json <<JSON
{\"identity\": \"local/bots-guide\", \"stateRoot\": \"$PINNED_STATE_ROOT\", \"gitHookTrigger\": true}
JSON"
txo "$T" "cat bots/config.json"
check_state_root
write_bot "$T" triage "$TRIAGE_HOOK_BOT"
txs "$T" "the commit the block reads its sha from"
txo "$T" "gitc add -A && gitc commit -q --no-verify --allow-empty -m 'git-hook trigger'"
tx "$T" "bots run triage" "pbots run triage"
tx "$T" 'bots enqueue --git-commit "$(git rev-parse HEAD)"' 'pbots enqueue --git-commit "$(git rev-parse HEAD)"'
tx "$T" "bots drain" "pbots drain"
rmworld

# ── RECIPE 3: AN APPROVAL LOOP ──────────────────────────────────────
read -r -d '' REVIEWER_BOT <<'BOT' || true
---
id: reviewer
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Check the release notes in notes/release.md.
Before you send them, ask me with a [NEEDS-DECISION] line and wait for my answer.
STUB:park-edit=release-draft.txt
BOT

mkworld
T="$TX/recipe-3.txt"
tx_begin "$T"
txs "$T" "the last body line is a stub directive, so the stand-in executor parks the run and asks"
write_bot "$T" reviewer "$REVIEWER_BOT"
tx "$T" "bots run reviewer" "pbots run reviewer"
tx "$T" "bots inbox" "pbots inbox"
ITEM="$(first_item)"
tx "$T" "bots answer <item-id> yes --scope once" "pbots answer ${ITEM:-<item-id>} yes --scope once"
tx "$T" "bots drain" "pbots drain"
rmworld

# ── RECIPE 4: A CONVERSATION THAT LEARNS ────────────────────────────
read -r -d '' WRITER_MEMORY_BOT <<'BOT' || true
---
id: writer
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
memory: true
---
Draft the text you are asked for. When you learn a lasting fact about the team, print it on one line as [REMEMBER] <type> <fact>, where the type is user, general, feedback or reference.
BOT

mkworld
T="$TX/recipe-4.txt"
tx_begin "$T"
txs "$T" "a three-line stand-in executor prints one [REMEMBER] line, because the shipped stub prints none"
txo "$T" "cat > \"$W/fakebin/codex\" <<'SH'
#!/bin/sh
cat > /dev/null
printf \"[REMEMBER] reference The release notes ship on Friday.\\n\"
SH"
txo "$T" "chmod 755 \"$W/fakebin/codex\""
write_bot "$T" writer "$WRITER_MEMORY_BOT"
txs "$T" "the definition is approved first, because a chat message queues a run and a queued run uses only an approved definition"
txo "$T" "pbots enable writer"
tx "$T" 'bots chat writer --message "Draft the Friday update."' 'pbots chat writer --message "Draft the Friday update."'
tx "$T" 'bots chat writer --message "Make it shorter."' 'pbots chat writer --message "Make it shorter."'
tx "$T" 'bots remember "The Friday update goes to the whole team." --bot writer' \
  'pbots remember "The Friday update goes to the whole team." --bot writer'
tx "$T" "bots remember --list --bot writer" "pbots remember --list --bot writer"
tx "$T" "bots inbox" "pbots inbox"
ITEM="$(first_item)"
tx "$T" "bots answer <item-id> confirm" "pbots answer ${ITEM:-<item-id>} confirm"
rmworld

# ── RECIPE 5: TWO BOTS IN A ROW, CHAINED BY YOUR SCRIPT ─────────────
read -r -d '' COLLECT_BOT <<'BOT' || true
---
id: collect
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Collect this week's merged pull requests into notes/collected.md.
BOT

read -r -d '' WRITER_PIPELINE_BOT <<'BOT' || true
---
id: writer
trigger: {kind: queue, name: pipeline}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
precheck: test -f notes/collected.md
---
Turn notes/collected.md into the weekly update.
BOT

mkworld
T="$TX/recipe-5.txt"
tx_begin "$T"
write_bot "$T" collect "$COLLECT_BOT"
write_bot "$T" writer "$WRITER_PIPELINE_BOT"
tx "$T" "bots run writer" "pbots run writer"
txs "$T" "the notes file is made by hand, standing in for what collect writes, because the stub executor writes no files"
txo "$T" "mkdir -p notes && printf '# Collected\n' > notes/collected.md"
tx "$T" 'bots run collect && bots enqueue writer --source pipeline --key "$(date +%F)" && bots drain' \
  'pbots run collect && pbots enqueue writer --source pipeline --key "$(date +%F)" && pbots drain'

# ── RECIPE 5, THE CHAIN REFUSED INSIDE A RUN ────────────────────────
T="$TX/recipe-5-refused.txt"
tx_begin "$T"
tx "$T" "SKILLED_BOT_RUN_ID=demo bots enqueue writer --source pipeline --key x" \
  "refbots enqueue writer --source pipeline --key x"
rmworld

# ── THE CHAIN RECIPE: A WORKFLOW FILE AND ITS APPROVAL ──────────────
read -r -d '' TRIAGE_MANUAL_BOT <<'BOT' || true
---
id: triage
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Sort the open issues into notes/sorted.md.
BOT

read -r -d '' REVIEW_MANUAL_BOT <<'BOT' || true
---
id: review
trigger: {kind: manual}
runtime: {kind: cli-codex}
isolation: shared
delivery: local-only
---
Review the issues in notes/sorted.md and write notes/review.md.
BOT

read -r -d '' REVIEW_CHAIN <<'YAML' || true
what: sort the open issues, then review them
steps:
  - id: sort
    bot: triage
  - id: check
    bot: review
    needs: [sort]
YAML

# Writes the two bots and the workflow file beside them, the shape both chain blocks read.
write_chain_world() {
  local t="$1"
  write_bot "$t" triage "$TRIAGE_MANUAL_BOT"
  write_bot "$t" review "$REVIEW_MANUAL_BOT"
  txo "$t" "cat > bots/review-chain.workflow.yaml <<'YAML'
$REVIEW_CHAIN
YAML"
  txo "$t" "cat bots/review-chain.workflow.yaml"
}

mkworld
T="$TX/workflow-check.txt"
tx_begin "$T"
write_chain_world "$T"
tx "$T" "bots workflow check" "pbots workflow check"
tx "$T" "bots workflow approve review-chain" "pbots workflow approve review-chain"
rmworld

# ── THE CHAIN RECIPE: THE DRAIN FOLLOWS IT ──────────────────────────
mkworld
T="$TX/workflow-chain.txt"
tx_begin "$T"
write_chain_world "$T"
txs "$T" "the file is approved first, because the drain follows a chain only while its sha256 matches the approved one"
txo "$T" "pbots workflow approve review-chain"
txs "$T" "each bot is run once first, because a queued run uses only an approved definition"
txo "$T" "pbots run triage"
txo "$T" "pbots run review"
tx "$T" "bots enqueue triage --source ci --event-id chain-1" "pbots enqueue triage --source ci --event-id chain-1"
tx "$T" "bots drain" "pbots drain"
tx "$T" "bots drain" "pbots drain"
tx "$T" "bots runs" "pbots runs"
rmworld

# ── THE SHIPPED CLICKUP RECIPE ──────────────────────────────────────
mkworld
T="$TX/recipe-clickup.txt"
tx_begin "$T"
tx "$T" 'node .skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs clickup-code-review . --param bot_id=clickup-code-review --param review_status="code review"' \
  "\"$NODE\" \"$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs\" clickup-code-review . --param bot_id=clickup-code-review --param review_status=\"code review\""
txo "$T" "cat bots/clickup-code-review/BOT.md"
tx "$T" "node .skilled/skills/system-skilled-bots/scripts/bot-check.cjs ." "check"
rmworld

echo "transcripts: $TX"
ls "$TX"/recipe-*.txt "$TX"/workflow-*.txt
