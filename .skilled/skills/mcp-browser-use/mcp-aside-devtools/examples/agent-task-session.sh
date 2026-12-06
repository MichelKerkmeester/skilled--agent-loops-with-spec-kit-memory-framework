#!/usr/bin/env bash
# WHY: the agent-task lane in one runnable file — run a natural-language task
# under the selected account, or continue a prior session. Tasks can
# pause on approvals, MFA, CAPTCHA, or vault unlock; those pauses are
# human-only boundaries, so this script reports them instead of retrying.

set -euo pipefail

command -v aside >/dev/null 2>&1 || { echo "aside not found — see INSTALL-GUIDE.md" >&2; exit 1; }

usage() {
  cat <<'EOF'
Usage: agent-task-session.sh "<task prompt>" [--session <id>] [--account <id>] [--agent <id>]

Examples:
  agent-task-session.sh "Open https://example.com and summarize the page"
  agent-task-session.sh "Continue: download the report we found" --session <id>
  agent-task-session.sh "Check my dashboard" --account <id>

Notes:
  - --session continues a prior agent session through `aside session resume`.
    Aside 2.x has no global --session flag.
  - --account selects an account (u0, or u0:<PROFILE_ID>) for a new task.
  - --agent names the calling runtime for a new task, shown to the user in
    Aside. Default: other. A resumed session keeps the caller it started with.
EOF
}

[ $# -ge 1 ] || { usage; exit 1; }
TASK_PROMPT="$1"; shift
# A leading -h or --help asks for this script's usage, it is not a prompt.
case "$TASK_PROMPT" in
  -h|--help) usage; exit 0 ;;
esac
# aside would parse a prompt that starts with a dash as one of its own flags,
# and "--update" would start an update the operator never asked for.
case "$TASK_PROMPT" in
  -*) echo "The task prompt must not start with '-' (got '$TASK_PROMPT')." >&2; usage; exit 1 ;;
esac

SESSION_ID=""
ACCOUNT_ID=""
AGENT_ID="other"
while [ $# -gt 0 ]; do
  case "$1" in
    --session) SESSION_ID="${2:?--session needs an id}"; shift ;;
    --account) ACCOUNT_ID="${2:?--account needs an id}"; shift ;;
    --agent)   AGENT_ID="${2:?--agent needs an id}"; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown option: $1" >&2; usage; exit 1 ;;
  esac
  shift
done

# Preflight: version fixture plus read-only account state. Built-in models
# fail closed when signed out, so surface that before burning a task run.
echo "== Preflight =="
aside --version 2>&1
if ! aside account status 2>&1; then
  echo "WARN: account status failed — built-in models fail closed when signed out." >&2
  echo "Recover with 'aside account use <id>' or pass --account." >&2
fi

# A new task names its caller so the user sees who is using their browser.
# A resumed session keeps the account and profile it started with.
if [ -n "$SESSION_ID" ]; then
  cmd=(aside session resume "$SESSION_ID" "$TASK_PROMPT")
else
  cmd=(aside exec --agent "$AGENT_ID" --title "${TASK_PROMPT:0:60}")
  [ -n "$ACCOUNT_ID" ] && cmd+=(--account "$ACCOUNT_ID")
  cmd+=("$TASK_PROMPT")
fi

echo ""
echo "== Running agent task =="
printf 'Command: %q ' "${cmd[@]}"; echo ""
echo ""

# Capture stderr with stdout: pause/approval notices arrive there too.
if "${cmd[@]}" 2>&1; then
  echo ""
  echo "Task run returned. Verify the user-visible outcome yourself — a clean"
  echo "exit is not proof the goal was met."
else
  rc=$?
  echo "" >&2
  if [ "$rc" -eq 2 ]; then
    echo "aside rejected the command as invalid usage (exit 2). Check the" >&2
    echo "--agent and --account values against 'aside --help'." >&2
    exit "$rc"
  fi
  echo "Task exited non-zero ($rc). If output mentions an approval, MFA," >&2
  echo "CAPTCHA, identity check, or vault unlock, a human must act in the" >&2
  echo "Aside app and then resume. A timed-out task is still running:" >&2
  echo "run 'aside session inspect <id>' before any retry." >&2
  exit "$rc"
fi
exit 0
