---
title: "BOT-182 -- bots ui --download installs a verified release binary after a typed yes, and refuses a tampered one with nothing installed"
description: "This scenario proves that bots ui --download, at a real terminal, names what it will download, check and install, reads a typed yes, installs the binary only when the release speaks the CLI's contract, its SHA-256 matches the release manifest and gh attestation verify ties it to the release workflow, refuses a tampered binary, a failed attestation and a missing gh with nothing installed, and refuses without a terminal."
version: 1.0.5.0
---

# BOT-182 -- bots ui --download installs a verified release binary after a typed yes, and refuses a tampered one with nothing installed

This document is the execution contract for `BOT-182`. It names the verb, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator builds a release folder the way the release workflow does: a stand-in screen binary for this Mac and the manifest `bots-ui-release.cjs manifest` writes beside it. `bots ui --download` then runs at a pseudo-terminal driven by `expect`, which types `yes` at the prompt. The binary lands and answers `--version`. gh is a stand-in on PATH, since a real verify asks GitHub: a passing one is asked with the repository and the release workflow. A release folder with one changed byte is refused by the checksum before gh is asked, a failing gh and a missing gh each refuse with nothing installed, and a run with no terminal is refused before it downloads. A last bot run checks the CLI still runs a bot on the variant's executor.

### Why This Matters

A host without cargo could not run the screen. The download is a supply chain step, so it must install only bytes whose checksum the release names for this machine, and the typed yes must work at a real terminal, whose input Node makes non-blocking.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the typed yes at a terminal, the verified install, the checksum refusal with nothing installed and the terminal refusal.
- Real user request: `Get me the terminal screen without installing Rust.`
- Prompt: `Get me the terminal screen without installing Rust.`
- Expected execution process: build a release folder and a throwaway Skilled tree, run the download under `expect`, check the installed binary, tamper with the release and run it again, run it with no terminal, run one bot, then remove the world.
- Expected signals: the four offer lines, `bots: bots-ui 0.1.0 (contract 1, <target>) verified sha256 <hex>, installed at <path>`, `installed: bots-ui 0.1.0 contract 1`, `bots: ui-checksum-mismatch: ... nothing installed`, `tampered target: absent`, `bots: ui-download-needs-terminal` with `exit=4`, and a completed bot run.
- Desired user-visible outcome: one yes gives a working screen binary, and a changed byte never lands.
- Pass/fail: PASS if the verified binary installs and runs, the tampered one is refused with nothing written and the no-terminal run is refused. FAIL otherwise.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Get me the terminal screen without installing Rust.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where `pbots` puts the shipped test executor first on PATH so `runtime: {kind: cli-codex}` answers `stub done` without a model, and once with `VARIANT=external`, where `mkbot` gives the bot `runtime: {kind: cli-pi, model: glm-5.3-flash}` and `sandbox: read-only` and the last run is one short model call. The download steps are the same in both. The external run keeps `HOME`, because `pi` reads its llmgateway login from there. Its two checks must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply.

> **macOS only.** A release carries macOS binaries, and the block types the yes through `/usr/bin/expect`. On another host, or with no `expect`, record a SKIP naming the blocker.

### Commands

Run from the repository root in bash, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
RELEASE="$REPO_ROOT/.skilled/skills/system-skilled-bots/scripts/bots-ui-release.cjs"
STUB_DIR="$RT/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
uname -s; command -v expect; echo "expect: exit=$?"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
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
```

### Expected

- `Darwin`, an `expect` path with `expect: exit=0`, `contract: 1`, `target: <target>`, `manifest: exit=0` and `gh without a stand-in: none`.
- The first download prints four offer lines: `  download <rel>/bots-ui-manifest.json and <rel>/bots-ui-<target>`, `  check its SHA-256 against the manifest and its contract against 1`, `  check its build attestation with gh attestation verify --repo MichelKerkmeester/skilled-agent-harness_spec-driven-loops --signer-workflow MichelKerkmeester/skilled-agent-harness_spec-driven-loops/.github/workflows/bots-ui-release.yml --source-ref refs/heads/main` and `  install it at <tree>/.../bots-tui/target/release/bots-ui`, then `bots: bots-ui 0.1.0 (contract 1, <target>) verified sha256 <64 hex>, installed at <path>` and `exit=0`.
- `gh called with: attestation verify <private copy>/bots-ui-<target> --repo MichelKerkmeester/skilled-agent-harness_spec-driven-loops --signer-workflow MichelKerkmeester/skilled-agent-harness_spec-driven-loops/.github/workflows/bots-ui-release.yml --source-ref refs/heads/main`.
- `installed: bots-ui 0.1.0 contract 1`.
- The tampered download prints the four offer lines, then `bots: ui-checksum-mismatch: <target> hashes to <hex>, the manifest says <hex>; nothing installed` and `exit=4`, `skilled2 target: absent` and `gh calls so far: 1`, since the checksum refuses before gh is asked.
- The failing attestation prints the four offer lines, then `bots: ui-attestation-failed: gh attestation verify did not verify the binary against <signer workflow>: X Failed to verify: no attestations matched the signer workflow; nothing installed`, `exit=4` and `skilled3 target: absent`.
- The missing gh prints the four offer lines, then `bots: ui-attestation-unavailable: gh is not on PATH, so the build attestation cannot be checked; install the GitHub CLI and sign in with gh auth login; nothing installed`, `exit=4` and `skilled4 target: absent`.
- `bots: ui-download-needs-terminal: run bots ui --download at a terminal, where you can type yes; nothing downloaded` and `no terminal: exit=4`.
- `bots: pb-ui run <run id> completed` and `run: exit=0`.
- External: the same lines, the last run one short model call.

### Evidence

The offer lines, the verified line with its exit, the gh call, the installed version line, the checksum refusal with the unchanged gh count, both attestation refusals with their absent targets, the terminal refusal and the bot run line.

### Pass / Fail

- **Pass**: the verified and attested binary installs and answers its version, gh is asked with the repository, the release workflow and `refs/heads/main`, the tampered binary, the failed attestation and the missing gh each refuse with exit 4 and nothing written, the no-terminal run is refused, and the bot run completes.
- **Fail**: a typed yes reads as no or fails with `EAGAIN`, a binary installs without gh verifying it, a refusal writes a file, gh is asked about a tampered binary, or the bot run fails.
- **Skip**: only when `node`, `git` or `expect` is missing or the host is not macOS, when a real `gh` sits in `/usr/bin` or `/bin` so the missing-gh step cannot run, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the run, naming the blocker.

### Failure Triage

1. `bots: EAGAIN: resource temporarily unavailable, read` after the yes: `readTerminalLine` in `.skilled/bin/bots.cjs` must wait and retry on `EAGAIN`.
2. A tampered binary installs: `downloadAndVerify` in `scripts/bots-ui-release.cjs` must verify before the rename.
3. `ui-release-target-missing` on a Mac: `releaseTarget` must map `darwin arm64` and `darwin x64`.
4. A binary installs while gh-fail is first on PATH: `downloadAndVerify` must refuse unless the attestation check returns ok, and `uiDownloadOffer` must pass `ghAttestationVerifier`.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `terminal-screen/ui-download-verified-release.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/bin/bots.cjs` | `uiDownloadOffer`, the `--download` flag and the typed-yes reader |
| `.skilled/skills/system-skilled-bots/scripts/bots-ui-release.cjs` | The manifest, the verify call and the verified download |
| `.github/workflows/bots-ui-release.yml` | The release step that writes and verifies the same manifest |
| `.skilled/skills/system-skilled-bots/runtime/tests/ui-release.vitest.ts` | The automated twin of this scenario |

---

## 5. SOURCE METADATA

- Group: Terminal Screen
- Playbook ID: BOT-182
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `terminal-screen/ui-download-verified-release.md`
