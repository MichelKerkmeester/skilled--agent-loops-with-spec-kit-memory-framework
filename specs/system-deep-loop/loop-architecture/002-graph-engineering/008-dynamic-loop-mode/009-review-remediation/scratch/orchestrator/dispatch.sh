#!/usr/bin/env bash
# usage: dispatch.sh <name> <brief-file> <allowed-path>...
set -u
W=/Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode
S=/private/tmp/claude-501/s/756183413330/scratchpad
SPEC=specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/009-review-remediation
MODEL=${MODEL:-opencode-go/deepseek-v4.1-flash#max}
name=$1; brief=$2; shift 2
allowed=$(printf -- '- %s\n' "$@")
prompt="REPOSITORY ROOT: $W
Every read, write and command uses this root. Your environment block may name a different
\"Workspace root folder\": ignore it, it is another checkout of the same repository.

GATE 3 IS PRE-RESOLVED. DO NOT ASK THE DOCUMENTATION-SCOPE QUESTION.

You are a non-interactive dispatched worker. \`AI_SESSION_CHILD=1\` and
\`SYSTEM_SPEC_GATE_ENFORCE=0\` are set in your environment, which this repository's AGENTS.md
defines as the autonomous child-dispatch exemption: the spec-folder question is pre-resolved
and MUST NOT be asked. No answer can reach you, because nobody is at a prompt.

Your write authority is already bound. The spec folder is:
  $SPEC

Proceed directly to the work. Do not print A/B/C/D options. Do not stop to confirm anything.
A failed edit match means a stale anchor: re-read the file and retry; halt only after three
failures on the same file.
Your task is complete only when files exist on disk and the verification command has been run.

ROLE: You are a careful implementation agent. Read each file before editing it. Follow the
file's existing style. Make the smallest change that meets the task. Never put task ids,
finding ids or spec paths in code comments.

BANNED OPERATIONS: any git command that writes (commit, push, stash, checkout, reset, restore,
clean, add, rm, mv, rebase, merge); rm -rf; deleting any file; installing packages; network access;
editing any file not listed under ALLOWED WRITE PATHS.

ALLOWED WRITE PATHS:
$allowed

TASK:
$(cat "$brief")

When done, reply with: the files you changed, the verify command you ran and its last lines."
cd "$W" || exit 9
start=$(date +%s)
PWD="$W" SYSTEM_SPEC_GATE_ENFORCE=0 AI_SESSION_CHILD=1 opencode run -m "$MODEL" --format json --standalone --auto "$prompt" </dev/null > "$S/logs/$name.jsonl" 2> "$S/logs/$name.err"
rc=$?
echo "EXIT $rc after $(( $(date +%s) - start ))s"
echo "--- stderr tail"; tail -5 "$S/logs/$name.err"
echo "--- final text"
node -e '
const fs=require("fs");const lines=fs.readFileSync(process.argv[1],"utf8").split("\n").filter(Boolean);
let texts=[];let types={};
for(const l of lines){let e;try{e=JSON.parse(l)}catch{continue};types[e.type]=(types[e.type]||0)+1;
 const t=e.part&&e.part.text||e.text||(e.properties&&e.properties.part&&e.properties.part.text);
 if(t&&(e.type==="text"||(e.part&&e.part.type==="text")))texts.push(t);}
console.log("event types:",JSON.stringify(types));console.log(texts.slice(-2).join("\n---\n").slice(-3000));
' "$S/logs/$name.jsonl"
