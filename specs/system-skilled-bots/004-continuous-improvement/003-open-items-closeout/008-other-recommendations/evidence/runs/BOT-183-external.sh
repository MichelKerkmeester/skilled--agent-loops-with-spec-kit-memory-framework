REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
REPORT="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/capability-report.cjs"
STUB_DIR="$RT/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/checkout/bots/pb-cap" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
# Six runtime test files, reported as JSON: the capability report's own suite and the five the request queue lists.
(cd "$RT" && PATH="$(dirname "$NODE"):/usr/bin:/bin" "$NODE" node_modules/.bin/vitest run tests/capability-report.vitest.ts tests/request-record.vitest.ts tests/injection-scan.vitest.ts tests/request-queue.vitest.ts tests/dedupe.vitest.ts tests/identity-refusal.vitest.ts --reporter=json --outputFile="$W/vitest.json" > "$W/vitest.out" 2>&1); echo "vitest: exit=$?"
# A cargo test log in which the PTY smoke target failed and the pane target passed.
printf '%s\n' '     Running tests/panes.rs (target/debug/deps/panes-1a2b)' 'test result: ok. 12 passed; 0 failed; 0 ignored' '     Running tests/pty_smoke.rs (target/debug/deps/pty_smoke-3c4d)' 'test approve_one_item ... FAILED' 'test result: FAILED. 0 passed; 1 failed; 0 ignored' > "$W/cargo.txt"
"$NODE" "$REPORT" --vitest "$W/vitest.json" --cargo "$W/cargo.txt" > "$W/report.txt"; echo "report: exit=$?"
grep -E '^(foundations/capability-report|requests/request-queue|terminal-screen/terminal-screen|definition/bot-definition-contract|features) ' "$W/report.txt"
# With no results, nothing may read as a pass.
"$NODE" "$REPORT" --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);console.log("no results: "+j.features.filter(f=>f.status==="not run").length+" not run of "+j.features.length)})'; echo "no results: exit=${PIPESTATUS[0]}"
# The CLI still runs a bot on the variant's executor.
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  printf -- '---\nid: pb-cap\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nReply with the single word ready and nothing else. Do not ask a question, run tools or edit files.\n' > "$W/checkout/bots/pb-cap/BOT.md"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  printf -- '---\nid: pb-cap\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer in one line.\n' > "$W/checkout/bots/pb-cap/BOT.md"
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots run pb-cap; echo "run: exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots
