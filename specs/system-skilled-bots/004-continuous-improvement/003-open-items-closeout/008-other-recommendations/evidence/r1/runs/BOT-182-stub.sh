REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
RELEASE="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bots-ui-release.cjs"
STUB_DIR="$RT/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
uname -s; command -v expect; echo "expect: exit=$?"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/rel" "$W/skilled/.skilled/skills/.state" "$W/skilled/.skilled/skills/system-skilled-bots/runtime/bots-tui"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
# A release folder as the workflow writes it: one binary for this Mac and the manifest.
CONTRACT="$(cd "$RT" && "$NODE" --import tsx -e 'import("./lib/contract.ts").then(m=>console.log(m.PAYLOAD_CONTRACT))')"; echo "contract: $CONTRACT"
case "$(uname -m)" in arm64) TARGET=aarch64-apple-darwin ;; *) TARGET=x86_64-apple-darwin ;; esac; echo "target: $TARGET"
printf '#!/bin/sh\necho "bots-ui 0.1.0 contract %s"\n' "$CONTRACT" > "$W/rel/bots-ui-$TARGET"
"$NODE" "$RELEASE" manifest --version 0.1.0 --contract "$CONTRACT" --commit playbook --out "$W/rel" "$TARGET=$W/rel/bots-ui-$TARGET"; echo "manifest: exit=$?"
# Stand-ins for gh: a real verify asks GitHub for the attestation, and this block reaches no network.
# gh-pass logs its arguments and exits 0, gh-fail says what gh says when nothing matches and exits 1,
# and no-gh is an empty folder, so the download finds no gh at all.
mkdir -p "$W/gh-pass" "$W/gh-fail" "$W/no-gh"
printf '#!/bin/sh\nprintf "%%s\\n" "$*" >> "%s/gh-calls.txt"\nexit 0\n' "$W" > "$W/gh-pass/gh"
printf '#!/bin/sh\necho "X Failed to verify: no attestations matched the signer workflow" >&2\nexit 1\n' > "$W/gh-fail/gh"
chmod +x "$W/gh-pass/gh" "$W/gh-fail/gh"
echo "gh without a stand-in: $(PATH="$W/no-gh:$(dirname "$NODE"):/usr/bin:/bin" command -v gh || echo none)"
# One download at a pseudo-terminal, with the given gh folder first on PATH: expect types yes at the prompt.
download() {
  PATH="$3:$(dirname "$NODE"):/usr/bin:/bin" BOTS_UI_RELEASE_URL="$1" expect -c "set timeout 60; log_user 1; spawn $NODE $BOTS_CLI ui --download --repo $W/checkout --skilled-tree $2; expect \"Type yes to run them: \"; send \"yes\r\"; expect eof; catch wait result; puts \"exit=[lindex \$result 3]\"" | tr -d '\r' | grep -E '^(  |bots: |exit=)'
}
tree() { mkdir -p "$W/$1/.skilled/skills/system-skilled-bots/runtime/bots-tui"; echo "$W/$1"; }
landed() { test -e "$W/$1/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui" && echo "$1 target: present" || echo "$1 target: absent"; }
download "$W/rel" "$W/skilled" "$W/gh-pass"
echo "gh called with: $(sed -E 's#verify [^ ]*/bots-ui-verify-[^/]*/#verify <private copy>/#' "$W/gh-calls.txt")"
BIN="$W/skilled/.skilled/skills/system-skilled-bots/runtime/bots-tui/target/release/bots-ui"
echo "installed: $("$BIN" --version)"
# The same release with one byte changed: refused by the checksum before gh is ever asked.
mkdir -p "$W/rel2"
cp "$W/rel/bots-ui-manifest.json" "$W/rel2/" && cp "$W/rel/bots-ui-$TARGET" "$W/rel2/" && printf 'x' >> "$W/rel2/bots-ui-$TARGET"
download "$W/rel2" "$(tree skilled2)" "$W/gh-pass"
landed skilled2
echo "gh calls so far: $(wc -l < "$W/gh-calls.txt" | tr -d ' ')"
# A release gh does not verify: refused, nothing installed.
download "$W/rel" "$(tree skilled3)" "$W/gh-fail"
landed skilled3
# No gh at all: refused, nothing installed, no flag skips the check.
download "$W/rel" "$(tree skilled4)" "$W/no-gh"
landed skilled4
# No terminal: refused before any download.
BOTS_UI_RELEASE_URL="$W/rel" "$NODE" "$BOTS_CLI" ui --download --repo "$W/checkout" --skilled-tree "$W/skilled2" < /dev/null; echo "no terminal: exit=$?"
# The CLI still runs a bot on the variant's executor.
mkdir -p "$W/checkout/bots/pb-ui"
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  printf -- '---\nid: pb-ui\ntrigger: {kind: manual}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nReply with the single word ready and nothing else. Do not ask a question, run tools or edit files.\n' > "$W/checkout/bots/pb-ui/BOT.md"
  pbots() { PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
else
  printf -- '---\nid: pb-ui\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer in one line.\n' > "$W/checkout/bots/pb-ui/BOT.md"
  pbots() { HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots run pb-ui; echo "run: exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W" && unset -f pbots download tree landed
