# Stage 3 CLI re-run: BOT-153, BOT-103, BOT-023, BOT-025

## 1. Run context

- Checkout: `/private/tmp/claude-501/s/216155293241/scratchpad/live-check`, HEAD `78cc20c682b`, branch `worktrees/671-bots-refinement-research`.
- Toolchain: node `v26.13.0`, cargo `~/.cargo/bin/cargo`, tmux `/opt/homebrew/bin/tmux`, perl `/usr/bin/perl`, script `/usr/bin/script`.
- Every bots CLI call used as evidence ran with `AI_SESSION_CHILD` unset (`env -u AI_SESSION_CHILD`). One discarded BOT-103 setup attempt had the tmux server inherit the variable and was refused with `child-write-refused`; it was re-run from a clean server and is not part of the evidence below.
- Each scenario used its own fresh `SKILLED_BOTS_STATE_ROOT` inside the checkout.
- No file under `.skilled` was created, modified or deleted. `git status --porcelain -- .skilled` is empty after the run.
- No commit, add, push, stash, checkout, reset or restore was run.

### Substitutions applied to the playbook blocks

The four blocks were run as written except for the following, each of which changes only where a thing lives, never what is under test:

1. `W` is a fixed fresh directory under `.stage3-worlds/<scenario>` instead of `mktemp -d`, so the per-scenario state root is fresh and inside the checkout as the dispatch requires.
2. The trailing `rm -rf "$W"` was not run, so the state root, run logs and recorded screen bytes survive as evidence.
3. `VARIANT=external` was not run for BOT-153 and BOT-103, because the dispatch forbids invoking any AI CLI (`pi`).
4. BOT-103: the release binary was built with `CARGO_TARGET_DIR=$PWD/.stage3-bots-tui-target`, because a build under `.skilled` is not allowed here. Same manifest, same `--release --locked` flags; only `target/` moved.
5. BOT-103: the screen ran in a detached tmux session at 120x30 with `TMUX` unset for the screen process (so OSC 9 is not DCS-wrapped) and `focus-events off` (so the screen never receives a focus report and rings, as the scenario's own note describes).

---

## 2. BOT-023 — Status and the inbox agree on an open needs-you item

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/status-and-inbox/status-json-open-item.md`

Pass rule (the scenario's own): the same item id in text status, JSON status and the inbox, and the JSON parses.

### Commands

The block, with `W` fixed under the checkout instead of `mktemp -d`:

```bash
cd /private/tmp/claude-501/s/216155293241/scratchpad/live-check
REPO_ROOT="$PWD"; NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
W="$REPO_ROOT/.stage3-worlds/bot-023"; rm -rf "$W"; mkdir -p "$W"; echo "world: $W"
mkdir -p "$W/checkout/bots/pb-query" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
printf -- '---\nid: pb-query\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: {targets: [slack:team]}\n---\nPrepare the release notes.\nSTUB:decide=Publish the notes today?\n' > "$W/checkout/bots/pb-query/BOT.md"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
pbots() { SKILLED_BOTS_STATE_ROOT="$W/state" HOME="$W/acct" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
OUT="$(pbots run pb-query)"; echo "$OUT exit=$?"
ITEM="$(printf '%s\n' "$OUT" | sed -n 's/.*decision: item \([^ ]*\)\. See bots inbox\./\1/p')"; echo "item: $ITEM"
pbots status; echo "exit=$?"
pbots status --json > "$W/status.json"; echo "exit=$?"
"$NODE" -e 'const s=require("fs").readFileSync(process.argv[1],"utf8");JSON.parse(s);console.log("json ok, item present:",s.includes(process.argv[2]))' "$W/status.json" "$ITEM"
pbots inbox; echo "exit=$?"
```

Run as: `env -u AI_SESSION_CHILD bash .stage3-worlds/run-bot-023.sh 2>&1` — exit `0`.

### Full output

```text
world: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-023
commit exit=0
[executor-audit] child stdout 63 bytes, not echoed
bots: pb-query run 20261210T205026Z-6642a5cc is waiting on a decision: item 20261210T205026Z-6642a5cc. See bots inbox. exit=5
item: 20261210T205026Z-6642a5cc
index built 2026-12-10T20:50:27.249Z (/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-023/state/index/status.sqlite)
held	local/bots-playbook	pb-query	/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-023/checkout	last 20261210T205026Z-6642a5cc awaiting-decision	delivery slack:queued	held by 20261210T205026Z-6642a5cc	branch main	duration 0m
needs-you	local/bots-playbook	pb-query	item 20261210T205026Z-6642a5cc	run 20261210T205026Z-6642a5cc	expires 2026-12-17T20:50:26.603Z	see bots inbox	delivery slack:queued
exit=0
exit=0
json ok, item present: true
open	20261210T205026Z-6642a5cc	pb-query	post	kind	-	created 2026-12-10T20:50:26.603Z	expires 2026-12-17T20:50:26.603Z
	Publish the notes today?
exit=0
BLOCK_EXIT=0
```

(The `index built ...` line and `[executor-audit] ...` line are stderr; the merged capture above shows both streams. Verified separately: `status --json` writes 1932 bytes of JSON to stdout and 0 bytes to stderr, exit 0.)

### Verdict: PASS

- `exit=5` and the item id `20261210T205026Z-6642a5cc` from the park.
- Text status row: `needs-you` / `local/bots-playbook` / `pb-query` / `item 20261210T205026Z-6642a5cc` / `run 20261210T205026Z-6642a5cc` / `expires ...` / `see bots inbox` / `delivery slack:queued`, exit 0 — exactly the expected row, including the `delivery slack:queued` final field this dispatch asked about.
- `status --json` exits 0 and `JSON.parse` succeeds with the item id present.
- Inbox prints `open	20261210T205026Z-6642a5cc	pb-query	...` with `Publish the notes today?`, exit 0.

No disagreement with the scenario text.

---

## 3. BOT-025 — A commit in an opted-in repository queues one request and never runs a bot

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/commit-enqueues-request.md`

Pass rule (the scenario's own): the first commit queues one `git-commit` request keyed on its sha, the two later commits queue nothing, every commit exits 0, no run record exists and the no-identity commit prints exactly one refusal line with the off switch.

### Commands

The block as written, with `W` fixed under the checkout instead of `mktemp -d`:

```bash
cd /private/tmp/claude-501/s/216155293241/scratchpad/live-check
REPO_ROOT="$PWD"
W="$REPO_ROOT/.stage3-worlds/bot-025"; rm -rf "$W"; mkdir -p "$W"; echo "world: $W"
mkdir -p "$W/acct" "$W/state" "$W/hooks"
ln -s "$REPO_ROOT/.skilled/scripts/git-hooks/post-commit" "$W/hooks/post-commit"
C="$W/checkout" && git init -q "$C"
mkdir -p "$C/.skilled/skills/system-spec-kit" "$C/.skilled/bin" "$C/.skilled/hooks/shared" "$C/.skilled/scripts/git-hooks/lib" "$C/bots/pb-commit"
printf -- '---\nname: system-spec-kit\n---\n' > "$C/.skilled/skills/system-spec-kit/SKILL.md"
ln -s "$REPO_ROOT/.skilled/bin/bots.cjs" "$C/.skilled/bin/bots.cjs"
ln -s "$REPO_ROOT/.skilled/hooks/shared/hook-flags.sh" "$C/.skilled/hooks/shared/hook-flags.sh"
ln -s "$REPO_ROOT/.skilled/scripts/git-hooks/lib/autostash-orphan-guard.sh" "$C/.skilled/scripts/git-hooks/lib/autostash-orphan-guard.sh"
printf '{"identity": "local/bots-playbook", "gitHookTrigger": true}\n' > "$C/bots/config.json"
printf -- '---\nid: pb-commit\ntrigger: {kind: git-hook}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nReview the commit.\n' > "$C/bots/pb-commit/BOT.md"
printf 'seed\n' > "$C/file.txt"
git -C "$C" add -A && git -C "$C" -c core.hooksPath=/dev/null -c user.email=playbook@example.invalid -c user.name=playbook commit -q -m seed
git -C "$C" config --local skilled.trustRepoHooks true
pcommit() { printf '%s\n' "$RANDOM" >> "$C/file.txt"; git -C "$C" add file.txt; env -u SKILLED_BOT_RUN_ID -u SYSTEM_BOTS_ENQUEUE_DISABLED HOME="$W/acct" XDG_STATE_HOME="$W/state" GIT_CONFIG_NOSYSTEM=1 "$@" git -C "$C" -c core.hooksPath="$W/hooks" -c user.email=playbook@example.invalid -c user.name=playbook commit -q -m change; echo "exit=$?"; }
INBOX="$W/state/system-skilled-bots/local%2Fbots-playbook/requests/inbox"
export SKILLED_BOTS_STATE_ROOT="$W/state"
pcommit
ls "$INBOX" | wc -l
grep -h '"source"\|"idempotencyKey"' "$INBOX"/*.json; git -C "$C" rev-parse HEAD
pcommit SKILLED_BOT_RUN_ID=run-1
pcommit SYSTEM_BOTS_ENQUEUE_DISABLED=1
ls "$INBOX" | wc -l
find "$W/state" -path '*/records/*' -type f | wc -l
R="$W/refused"
git init -q "$R"
mkdir -p "$R/.skilled/skills/system-spec-kit" "$R/.skilled/bin" "$R/.skilled/hooks/shared" "$R/.skilled/scripts/git-hooks/lib" "$R/bots"
printf -- '---\nname: system-spec-kit\n---\n' > "$R/.skilled/skills/system-spec-kit/SKILL.md"
ln -s "$REPO_ROOT/.skilled/bin/bots.cjs" "$R/.skilled/bin/bots.cjs"
ln -s "$REPO_ROOT/.skilled/hooks/shared/hook-flags.sh" "$R/.skilled/hooks/shared/hook-flags.sh"
ln -s "$REPO_ROOT/.skilled/scripts/git-hooks/lib/autostash-orphan-guard.sh" "$R/.skilled/scripts/git-hooks/lib/autostash-orphan-guard.sh"
printf '{"gitHookTrigger": true}\n' > "$R/bots/config.json"
printf 'seed\n' > "$R/file.txt"
git -C "$R" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$R" -c user.email=playbook@example.invalid -c user.name=playbook -c core.hooksPath=/dev/null commit -q -m seed
git -C "$R" config --local skilled.trustRepoHooks true
printf 'refused\n' >> "$R/file.txt"
git -C "$R" add file.txt
env HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/refused-state" GIT_CONFIG_NOSYSTEM=1 git -C "$R" -c core.hooksPath="$W/hooks" -c user.email=playbook@example.invalid -c user.name=playbook commit -m refused > "$W/refused.stdout" 2> "$W/refused.stderr"
echo "exit=$?"
cat "$W/refused.stderr"
grep -c '^bots:' "$W/refused.stderr"
```

Run as: `env -u AI_SESSION_CHILD bash .stage3-worlds/run-bot-025.sh 2>&1` — exit `0`.

### Full output (scenario as written)

```text
world: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-025
seed commit exit=0
--- 3. one commit through the hook
exit=0
ls: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-025/state/system-skilled-bots/local%2Fbots-playbook/requests/inbox: No such file or directory
       0
grep: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-025/state/system-skilled-bots/local%2Fbots-playbook/requests/inbox/*.json: No such file or directory
5be257d7a7651071bd8aec760baf73e9de5d4a2c
--- 4. a commit inside a bot run, then one with the leg off
exit=0
exit=0
ls: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-025/state/system-skilled-bots/local%2Fbots-playbook/requests/inbox: No such file or directory
       0
--- 5. nothing ran
       0
--- 6. second trusted opted-in checkout with no identity
exit=0
--- stderr:
--- grep -c ^bots:
0
--- stdout:
[main b491a32] refused
 1 file changed, 1 insertion(+)
BLOCK_EXIT=0
```

### Where it diverges, and why

Two steps disagree with the shipped behavior. Both were reproduced and both are fixable in the scenario text alone; the leg itself works.

**Defect 1 — step 3 (`ls "$INBOX" | wc -l`) prints `0`, not `1`.**

The hook fires and calls the CLI (verified with `GIT_TRACE=1`: `run_command: .../.stage3-worlds/bot-025/hooks/post-commit`), and the CLI enqueues the request. The request lands at `$W/system-skilled-bots/local%2Fbots-playbook/requests/inbox/`, not at the asserted `$W/state/system-skilled-bots/...`:

```text
/private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-025/system-skilled-bots/local%2Fbots-playbook/requests/inbox/rq-470a5e13505d7ddf1bbe97e5a76dc9e6.json
  "source": "git-commit",
  "origin": "commit 5be257d7a7651071bd8aec760baf73e9de5d4a2c",
  "idempotencyKey": "git-commit:5be257d7a7651071bd8aec760baf73e9de5d4a2c"
```

Cause, read from the code: `bots enqueue` resolves its environment through `installer.jobEnv()` (`bots.cjs:3990`), which rebuilds the environment a launchd job would get — `jobEnvironmentVariables` (`installer.ts:515-518`) returns `XDG_STATE_HOME: dirname(stateRoot)`. With `SKILLED_BOTS_STATE_ROOT="$W/state"` exported in step 2, `dirname` is `$W`, so the CLI then resolves `$W/system-skilled-bots`. The pin only round-trips when it already ends in `/system-skilled-bots`. Minimal reproduction, no hook involved:

```bash
$ SKILLED_BOTS_STATE_ROOT=$D/pinned node .skilled/bin/bots.cjs enqueue --git-commit <sha> --repo <checkout>
bots: pb-commit enqueued rq-...
$ find $D -maxdepth 2 -type d
$D/system-skilled-bots        # not $D/pinned/...
```

One-line fix for the scenario text: delete `export SKILLED_BOTS_STATE_ROOT="$W/state"` — every `pcommit` already exports `XDG_STATE_HOME="$W/state"`, which is the root the hook leg resolves — or pin `SKILLED_BOTS_STATE_ROOT="$W/state/system-skilled-bots"`.

Note for the runtime owner, separate from the text fix: the queue verbs take their root only from `resolveEnv` (`bots.cjs:3990-4004`), which is the launchd job environment, so a shell pin is rewritten to `XDG_STATE_HOME=dirname(pin)` plus `/system-skilled-bots` and only round-trips when the pin already ends in that folder. `bots run` is passed both the shell environment and `resolveEnv` (`bots.cjs:4008-4018`), so a pinned world can end up with its queue in one root and its runs reading another. The behaviour is consistent with the comment that says every verb but `run` resolves under the job's environment; the sharp edge is that a pin which is not the XDG-shaped root is silently relocated rather than rejected.

**Defect 2 — step 6 prints no refusal line (`grep -c '^bots:'` is `0`, expected `1`).**

`$R` is built with `mkdir -p ... "$R/bots"` and a `bots/config.json`, but no bot definition. `enqueueCommit` (`request-queue.ts`) returns before it ever asks for an identity:

```ts
const bots = commitTriggeredBots(checkoutRoot);
if (bots.length === 0) return { ok: true, value: [] };
const context = queueContext(checkoutRoot, env);   // identity asked only here
```

So with an empty `bots/` folder the CLI exits 0 silently and the hook has nothing to report. Adding one git-hook bot makes the same commit print exactly the expected line:

```text
bots: enqueue refused for this commit (exit 4): identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote. Set SYSTEM_BOTS_ENQUEUE_DISABLED=1 to switch this leg off.
exit=0
grep -c '^bots:' = 1
```

One-line fix for the scenario text: in step 6, write a git-hook bot into `$R/bots/pb-refuse/BOT.md` before the refused commit (for example `printf -- '---\nid: pb-refuse\ntrigger: {kind: git-hook}\nruntime: {kind: cli-codex}\nisolation: shared\n---\nReview the commit.\n' > "$R/bots/pb-refuse/BOT.md"`).

### Corrected run (both one-line fixes applied)

Run as: `env -u AI_SESSION_CHILD bash .stage3-worlds/run-bot-025c.sh 2>&1` — exit `0`.

```text
world: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-025c
seed commit exit=0
--- 3. one commit through the hook
exit=0
       1
  "source": "git-commit",
  "idempotencyKey": "git-commit:521487780b5a4469b5dd29715683ddc795eeb5df",
521487780b5a4469b5dd29715683ddc795eeb5df
--- 4. a commit inside a bot run, then one with the leg off
exit=0
exit=0
       1
--- 5. nothing ran
       0
--- 6. second trusted opted-in checkout with no identity
exit=0
--- stderr:
bots: enqueue refused for this commit (exit 4): identity-unknown: this repository has no identity; set "identity": "owner/name" in bots/config.json, or add an origin remote. Set SYSTEM_BOTS_ENQUEUE_DISABLED=1 to switch this leg off.
--- grep -c ^bots:
1
--- stdout:
[main 2e56754] refused
 1 file changed, 1 insertion(+)
BLOCK_EXIT=0
```

### Verdict: FAIL

Against its own pass rule, as written: the first inbox count is `0` (expected `1`), so the key-on-sha check never runs, and the refusal line is absent (`grep -c` prints `0`). This is a scenario-text defect, not an observed failure of the post-commit leg: with the two one-line text fixes above, every expected signal in the block appears and every commit exits 0.

---

## 4. BOT-153 — A chat message to a busy bot says it waits instead of ending with no reply

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/run-control/chat-to-busy-bot-waits.md`

Pass rule (the scenario's own): the notice prints with exit 6 while the bot is busy and the later drain answers the message.

### Commands

The `VARIANT=stub` block, with `W` fixed under the checkout instead of `mktemp -d` (the `VARIANT=external` half of the same block was not run: it calls `pi`, which this dispatch forbids):

```bash
cd /private/tmp/claude-501/s/216155293241/scratchpad/live-check
REPO_ROOT="$PWD"; NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$REPO_ROOT/.stage3-worlds/bot-153"; rm -rf "$W"
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"; echo "world: $W"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
mkbot() { mkdir -p "$W/checkout/bots/$1"; printf -- '---\nid: %s\nruntime: {kind: cli-codex}\ndelivery: local-only\n%s\n---\n%s\n' "$1" "$2" "$3" > "$W/checkout/bots/$1/BOT.md"; }
commit() { git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A && git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "${1:-bot world}"; }
pbots() { HOME="$W/acct" SKILLED_BOTS_STATE_ROOT="$W/state" PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin" "$NODE" "$BOTS_CLI" "$@" --repo "$W/checkout" --skilled-tree "$W/skilled"; }
mkbot pb-chat 'trigger: {kind: manual}
isolation: shared' $'Answer the newest chat message in one short sentence.\nSTUB:sleep-unless-flag=90'
commit
pbots enable pb-chat >/dev/null 2>&1
pbots run pb-chat > "$W/run.log" 2>&1 &
RUN=$!
for _ in $(seq 1 60); do ls "$W"/state/*/leases/*.lock.run.json >/dev/null 2>&1 && break; sleep 0.5; done
printf 'Are you free yet?\n' > "$W/conversation.txt"
while IFS= read -r line; do pbots chat pb-chat --message "$line"; echo "chat: exit=$?"; done < "$W/conversation.txt"
kill -0 "$RUN" 2>/dev/null && echo "first run still working"
touch "$W/acct/fast-flag"
wait "$RUN"
rm -f "$W/acct/fast-flag"
sleep 35
pbots drain; echo "exit=$?"
CONV="$(pbots chat pb-chat --list --json | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const j=JSON.parse(s);const c=(j.conversations||j)[0];console.log(c.id||c.conversationId)})')"
pbots chat pb-chat --transcript --json --conversation "$CONV" | "$NODE" -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const t=JSON.parse(s);console.log("roles: "+t.messages.map(m=>m.role).join(","))})'
```

Run as: `env -u AI_SESSION_CHILD bash .stage3-worlds/run-bot-153.sh 2>&1` — exit `0`.

### Full output

```text
variant: stub
world: /private/tmp/claude-501/s/216155293241/scratchpad/live-check/.stage3-worlds/bot-153
commit exit=0
--- leases:
1e9a0c1d63286aaa82a182e0d215d1bc.lock
1e9a0c1d63286aaa82a182e0d215d1bc.lock.run.json
· pb-chat · working…
bots: pb-chat is busy with another run; your message waits and runs when it is free
chat: exit=6
first run still working
first run exit=0
[executor-audit] child stdout 10 bytes, not echoed
rq-e298b493f1eeac53a12b0912e1471459 ran
exit=0
conv: pb-chat
roles: human,bot
BLOCK_EXIT=0
```

### Verdict: PASS (stub variant)

- Notice text matches character for character and `chat: exit=6`.
- `first run still working` printed, so the bot really was holding its lease.
- The later `drain` printed `rq-e298b493f1eeac53a12b0912e1471459 ran` with `exit=0`.
- Transcript roles `human,bot`.
- `VARIANT=external` was not run, so the pi/llmgateway half of the scenario has no evidence here.

---

## 5. BOT-103 — A notice names the bot and the question that waits, and a failed run posts its own under `--bell-failed`

File: `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/notices-by-item.md`

Pass rule (the scenario's own): the count line prints `asks=1 failed=1 count=0`.

### Commands

World and launchers: the block's step 1, with `W` fixed under the checkout and `UI` pointing at the redirected build.

```bash
cd /private/tmp/claude-501/s/216155293241/scratchpad/live-check
CARGO_TARGET_DIR="$PWD/.stage3-bots-tui-target" cargo build --release --locked \
  --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml; echo "exit=$?"
VARIANT=stub; REPO_ROOT="$PWD"; NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
STUB_DIR="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/tests/fixtures/stub-executor"
UI="$REPO_ROOT/.stage3-bots-tui-target/release/bots-ui"
W="$REPO_ROOT/.stage3-worlds/bot-103"; rm -rf "$W"; mkdir -p "$W"; echo "world: $W"
mkdir -p "$W/checkout/bots" "$W/acct" "$W/state" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s", "skilledTree": "%s"}\n' "$W/state" "$W/skilled" > "$W/checkout/bots/config.json"
bot() { mkdir -p "$W/checkout/bots/$1"; printf -- '---\nid: %s\ntrigger: {kind: manual}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\n%b\n' "$1" "$2" > "$W/checkout/bots/$1/BOT.md"; }
bot pb-ask "Prepare the notes.\nSTUB:decide=Ship the release notes now?"
bot pb-fail "Fail on purpose.\nSTUB:exit=1"
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "playbook bots"
WENV="HOME=$W/acct SKILLED_BOTS_STATE_ROOT=$W/state PATH=$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"
printf '#!/bin/sh\nexec env %s "%s" "%s" "$@" --repo "%s"\n' "$WENV" "$NODE" "$BOTS_CLI" "$W/checkout" > "$W/pbots" && chmod +x "$W/pbots"
printf '#!/bin/sh\nexec env %s TERM="${TERM:-xterm-256color}" "%s" --repo "%s" --skilled-tree "%s" "$@"\n' "$WENV" "$UI" "$W/checkout" "$REPO_ROOT" > "$W/pui" && chmod +x "$W/pui"
for b in pb-ask pb-fail; do "$W/pbots" enable "$b" >/dev/null 2>&1; done
```

Screen (the block's step 2), in a detached tmux session with `focus-events off` and `TMUX` unset for the screen:

```bash
env -u AI_SESSION_CHILD tmux -L s3bot103 -f /dev/null start-server \; set-option -g focus-events off \; \
  new-session -d -s bot103 -x 120 -y 30 \
  "env -u TMUX TERM_PROGRAM=iTerm.app script -q '$W/screen.bytes' '$W/pui' --bell-failed"
sleep 10                                    # turn 1: the screen opens with nothing waiting
tmux -L s3bot103 capture-pane -p -t bot103  # evidence for turn 1
```

Second shell (the block's turn 2), then leaving and counting (the block's turn 3):

```bash
cat > "$W/second.sh" <<EOF
"$W/pbots" run pb-ask; echo "exit=\$?"
"$W/pbots" run pb-fail; echo "exit=\$?"
EOF
tmux -L s3bot103 new-window -t bot103 -n runs "sh '$W/second.sh' > '$W/second.log' 2>&1"
sleep 30
cat "$W/second.log"
tmux -L s3bot103 send-keys -t bot103:0.0 C-d; sleep 1; tmux -L s3bot103 send-keys -t bot103:0.0 C-d; sleep 4
perl -0777 -ne '$a = () = /\e\]9;bots: pb-ask asks: /g; $f = () = /\e\]9;bots: pb-fail run failed/g; $c = () = /\e\]9;bots: \d+ waiting/g; printf "asks=%d failed=%d count=%d\n", $a, $f, $c' "$W/screen.bytes"; echo "exit=$?"
```

### Full output

Build:

```text
   Compiling ratatui-macros v0.7.2
   Compiling ratatui v0.30.2
   Compiling bots-tui v0.1.0 (.../runtime/bots-tui)
    Finished `release` profile [optimized] target(s) in 12.02s
exit=0
```

Turn 1 (pane capture, and the count over the bytes recorded so far):

```text
 bots   1 Activity   2 Inbox   3 Routines   4 Chat                                                          read 4s ago
      │   pb-ask · 0 messages
  PA ○│
  PF ○│
asks=0 failed=0 count=0
```

(A full-pane capture of the same screen, read while it was up, also shows the hint rows `type + Enter   send to pb-ask` and `Alt+1 2 3      Activity Inbox Routines` — see the text-drift note below.)

Turn 2 (second shell) — exit statuses are the block's own:

```text
[executor-audit] child stdout 66 bytes, not echoed
bots: pb-ask run 20261210T205833Z-259aceae is waiting on a decision: item 20261210T205833Z-259aceae. See bots inbox.
exit=5
[executor-audit] child stdout 10 bytes, not echoed
bots: pb-fail run 20261210T205834Z-7354da78 failed: crash (class environment)
exit=1
```

Turn 3 (after `Ctrl+D` twice, from the completed `screen.bytes`, 9895 bytes):

```text
asks=1 failed=1 count=0
exit=0
```

The two sequences the screen wrote, verbatim:

```text
OSC9: bots: pb-ask asks: Ship the release notes now?
OSC9: bots: pb-fail run failed
```

### Verdict: PASS (stub variant)

- `asks=1 failed=1 count=0` with exit 0, from the bytes recorded by `script` after the screen exited.
- The park printed `exit=5` and the failing run a non-zero exit (`exit=1`).
- The notices name the bot and the question, and carry no `waiting` count wording.
- `VARIANT=external` was not run, so the pi/llmgateway half of the scenario has no evidence here.

### Text drift observed while running it

- Turn 1 expects the composer row to read `❯   Message pb-ask` or `❯   Message pb-fail`. The shipped screen shows a `›`-style input line and the hint row `type + Enter   send to pb-ask` instead. One-line fix: change that expectation to `type + Enter   send to <bot>`.
- Failure Triage item 1 says a screen run inside tmux wraps the sequence and counts `asks=0`. That is only true while `TMUX` is set: with `env -u TMUX` the screen writes plain OSC 9 and the count is exact, which is how this run passed. One-line fix: append "unless `TMUX` is unset for the screen".
- The screen rings only while it does not believe it has focus, so a tmux server with `focus-events on` sends a focus report and suppresses the notice entirely (observed: 2 BELs, 0 OSC 9, before the flags were set). The scenario's own note covers this; the triage list does not. One-line fix: add "or `tmux set -g focus-events off` before the screen starts" to Triage item 4.

---

## 6. What this run did not cover

- `VARIANT=external` for BOT-153 and BOT-103 (needs `pi`, forbidden here).
- The `records()` helper in the BOT-153 block is inert (defined, never called); it was left as written.
- BOT-025's post-commit leg was not exercised against a real installed hooks folder; the block uses `-c core.hooksPath` with a symlink, as written.

## 7. Verdicts

> **Scenario-text fixes for BOT-025** (both are one line each): delete `export SKILLED_BOTS_STATE_ROOT="$W/state"` from step 2 — the per-commit `XDG_STATE_HOME="$W/state"` is the root the hook resolves — or pin `"$W/state/system-skilled-bots"`; and write a git-hook bot into `$R/bots` before the refused commit in step 6, so `bots enqueue --git-commit` gets as far as asking for an identity.

| Scenario | Behavior | Verdict |
|---|---|---|
| BOT-023 (`status-and-inbox/status-json-open-item.md`) | A parked run's item id is the same in text status (with `delivery slack:queued`), in `status --json` and in `inbox`; the JSON parses | PASS |
| BOT-025 (`request-queue/commit-enqueues-request.md`) | One `git-commit` request per commit keyed on the sha, nothing from a run-marked or switched-off commit, no run records, one refusal line for a no-identity checkout | FAIL (scenario text: pinned-root export relocates the inbox; `$R` has no git-hook bot so the refusal never prints. Both fixed in text, the corrected run passes every expectation) |
| BOT-153 (`run-control/chat-to-busy-bot-waits.md`) | `bots chat` to a busy bot prints the waiting notice and exits 6, and a later `drain` runs the message (`roles: human,bot`) | PASS (stub variant; external not run) |
| BOT-103 (`terminal-screen/notices-by-item.md`) | Under `--bell-failed` the screen posts one OSC 9 per new waiting item naming the bot and question, and one per failed run | PASS (stub variant; external not run) |
