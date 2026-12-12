#!/usr/bin/env bash
# ───────────────────────────────────────────────────────────────
# PROBE: Loop frontmatter
# ───────────────────────────────────────────────────────────────
# Proves a loop packet whose loop.md opens with the contract's own
# frontmatter example passes strict validation's grep convention
# rule, and that the same packet passes the loop runner's check.
# The block is read from the loop contract, so the probe fails when
# that example drifts from what the rule accepts.
# --negative strips the block and proves the rule then fails.

set -euo pipefail

cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"

MODE="positive"
if [[ "${1:-}" == "--negative" ]]; then
    MODE="negative"
elif [[ $# -gt 0 ]]; then
    echo "usage: $0 [--negative]" >&2
    exit 2
fi

RUNTIME_CLI_DIR=".skilled/skills/system-spec-kit/runtime/cli"
RULE_SCRIPT="$RUNTIME_CLI_DIR/rules/check-grep-convention.sh"
LOOP_RUNNER=".skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs"
CONTRACT=".skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md"

tmp_dir="$(mktemp -d)"
trap 'rm -rf -- "$tmp_dir"' EXIT

loop_md="$tmp_dir/loop.md"
goal_md="$tmp_dir/goal.md"

# The first fenced markdown block in the loop.md table section that opens
# with a frontmatter delimiter is the contract's example. Take it as is, so
# the probe checks the block a reader is told to copy.
extract_contract_example() {
    awk '
        /^## 3\. THE LOOP\.MD TABLE[[:space:]]*$/ { in_section = 1; next }
        in_section && /^## / { exit }
        !in_section { next }
        /^```markdown[[:space:]]*$/ { in_block = 1; count = 0; next }
        in_block && /^```[[:space:]]*$/ {
            in_block = 0
            if (count > 0 && lines[1] == "---") {
                for (i = 1; i <= count; i++) print lines[i]
                exit
            }
            next
        }
        in_block { lines[++count] = $0 }
    ' "$CONTRACT"
}

contract_example="$(extract_contract_example)"
if [[ -z "$contract_example" || "$contract_example" != "---"$'\n'* || "$contract_example" != *$'\n'"---" ]]; then
    echo "- CONTRACT_EXAMPLE not found"
    exit 1
fi

# Every angle-bracket placeholder becomes a plain value, so the example
# reads as a real loop file rather than a template.
contract_example="$(printf '%s\n' "$contract_example" | sed -E 's/<[^>]+>/loop frontmatter probe/g')"

{
    printf '%s\n\n' "$contract_example"
    cat <<'TABLE'
| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| a | | local agent | no | row a leaves its evidence | true |
| b | a | local agent | no | row b leaves its evidence after a | true |
TABLE
} > "$loop_md"

# Dropping the leading block leaves the table byte-identical, so the
# negative run differs from the positive one in the frontmatter alone.
if [[ "$MODE" == "negative" ]]; then
    awk '
        NR == 1 && $0 == "---" { in_block = 1; next }
        in_block && $0 == "---" { in_block = 0; next }
        !in_block
    ' "$loop_md" > "$loop_md.stripped"
    mv "$loop_md.stripped" "$loop_md"
fi

# The orchestrator runs a shell rule by sourcing it beside shell-common.sh
# and calling run_check, then relaying the tab-separated fields. Reproducing
# that bridge here checks the rule itself rather than a second interpretation
# of it.
run_grep_convention() {
    local folder="$1"
    local level="1"

    (
        set -euo pipefail
        RULES_DIR="$RUNTIME_CLI_DIR/rules"
        VALIDATOR_REGISTRY_JSON="$RUNTIME_CLI_DIR/lib/validator-registry.json"
        JSON_MODE=false
        QUIET_MODE=false
        VERBOSE=false
        LEVEL_METHOD="inferred"
        DETECTED_LEVEL="$level"
        RULE_NAME=""
        RULE_STATUS="pass"
        RULE_MESSAGE=""
        RULE_DETAILS=()
        RULE_REMEDIATION=""

        # shellcheck source=/dev/null
        source "$RUNTIME_CLI_DIR/lib/shell-common.sh"
        # shellcheck source=/dev/null
        source "$RULE_SCRIPT"

        run_check "$folder" "$level"

        printf 'status\t%s\n' "${RULE_STATUS:-pass}"
        printf 'message\t%s\n' "${RULE_MESSAGE:-OK}"
        for detail in "${RULE_DETAILS[@]-}"; do
            [[ -n "$detail" ]] || continue
            printf 'detail\t%s\n' "$detail"
        done
    )
}

rule_output="$(run_grep_convention "$tmp_dir")"
rule_status="$(printf '%s\n' "$rule_output" | awk -F '\t' '$1 == "status" { print $2; exit }')"

grep_passed=false
if [[ "$rule_status" == "pass" ]]; then
    grep_passed=true
fi

if $grep_passed; then
    echo "+ GREP_CONVENTION"
else
    echo "- GREP_CONVENTION"
    printf '%s\n' "$rule_output"
fi

if [[ "$MODE" == "negative" && "$grep_passed" == "true" ]]; then
    echo "ERROR: the rule passed after loop.md lost its frontmatter" >&2
    exit 1
fi
if [[ "$MODE" == "positive" && "$grep_passed" == "false" ]]; then
    exit 1
fi

cat > "$goal_md" <<'GOAL_MD'
---
title: "Goal: loop frontmatter probe"
description: "Minimal goal that declares the loop this probe's loop.md implements."
trigger_phrases:
  - "loop frontmatter probe goal"
importance_tier: "normal"
contextType: "general"
---

# Goal: loop frontmatter probe

## Decisions

| ID | Decision |
|----|----------|
| Loop | Loop: list. Cap: at most 2 rounds. No-progress exit: stop after one round with no fix. |
GOAL_MD

loop_rc=0
loop_output="$(node "$LOOP_RUNNER" check --packet "$tmp_dir" 2>&1)" || loop_rc=$?

loop_checked=false
if [[ "$loop_rc" -eq 0 && "$loop_output" != *'"ok":false'* ]]; then
    loop_checked=true
    echo "+ LOOP_CHECK"
else
    echo "- LOOP_CHECK"
    printf '%s\n' "$loop_output"
fi

if [[ "$MODE" == "negative" ]]; then
    exit 0
fi

$loop_checked || exit 1
exit 0
