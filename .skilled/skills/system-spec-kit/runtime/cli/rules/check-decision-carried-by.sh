#!/usr/bin/env bash
# ───────────────────────────────────────────────────────────────
# COMPONENT: CHECK-DECISION-CARRIED-BY
# ───────────────────────────────────────────────────────────────

# Sourced by validate.sh and compatible with strict mode.
set -euo pipefail

# Rule: DECISION_CARRIED_BY
# Severity: warn
# Description: Checks the Carried by cell of every row in the operator-decisions
#   table of decision-record.md. A row warns when the cell is the unlinked
#   marker, names no task id, requirement id, doc path, pull request or commit,
#   or names one that does not exist. A pass means each referent exists, not
#   that it carries the decision. The rule never errors, so a strict run stays
#   green on old records. A record with many open rows shows the first ten, and
#   the decision worklist lists them all.

run_check() {
    local folder="$1"
    local _level="$2"
    local rule_dir
    rule_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

    RULE_NAME="DECISION_CARRIED_BY"
    RULE_STATUS="pass"
    RULE_MESSAGE=""
    RULE_DETAILS=()
    RULE_REMEDIATION=""

    local -r max_details=10
    local output
    if ! output=$(node "$rule_dir/check-decision-carried-by-helper.mjs" "$folder" 2>&1); then
        RULE_STATUS="warn"
        RULE_MESSAGE="Carried by check skipped: the helper could not read the packet"
        RULE_DETAILS=("$output")
        return 0
    fi

    local -a warnings=()
    local checked=0 skip_reason="" kind field2 field3 field4
    while IFS=$'\t' read -r kind field2 field3 field4; do
        case "${kind:-}" in
            SKIP) skip_reason="$field2" ;;
            CHECKED) checked="$field2" ;;
            ROW)
                case "$field3" in
                    unlinked) warnings+=("$field2 unlinked: the cell still reads '$field4'") ;;
                    no-referent) warnings+=("$field2 no-referent: '$field4' names no task id, requirement id, doc path, pull request or commit") ;;
                    unresolved) warnings+=("$field2 unresolved: $field4 is not a task, requirement, file or merged pull request this packet can find") ;;
                esac
                ;;
        esac
    done <<< "$output"

    if [[ -n "$skip_reason" ]]; then
        RULE_MESSAGE="Not applicable: $skip_reason"
        return 0
    fi

    if [[ ${#warnings[@]} -gt 0 ]]; then
        RULE_STATUS="warn"
        RULE_MESSAGE="${#warnings[@]} of $checked operator decision(s) have no Carried by referent that resolves"
        RULE_DETAILS=("${warnings[@]:0:max_details}")
        if [[ ${#warnings[@]} -gt $max_details ]]; then
            RULE_DETAILS+=("$(( ${#warnings[@]} - max_details )) more not shown: node .skilled/skills/system-spec-kit/runtime/cli/spec/decision-worklist.mjs $folder lists every open row")
        fi
        RULE_REMEDIATION="Name what carries each decision in its Carried by cell: a task id from tasks.md, a REQ, SC, AC or ADR id, a doc path that exists, PR #N for a merged pull request or a commit hash. The unlinked marker is honest until a task or doc takes the decision."
        return 0
    fi

    RULE_MESSAGE="$checked operator decision(s) name a task, requirement or doc that exists, which says nothing about whether it carries the decision"
}
