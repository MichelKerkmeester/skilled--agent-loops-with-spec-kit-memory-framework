---
title: "BOT-181 -- A schedule installed through the Linux seams writes a persistent systemd timer, fires its service command and is removed"
description: "This scenario proves that the installer's systemd seams hold a first install with no unit written, write a service and a timer with Persistent=true on enable through systemctl --user, run the bot when the service's command is started as systemd would start it, and remove the units on disable and the job file on uninstall, all against a fake systemctl so nothing reaches the host."
version: 1.0.3.0
---

# BOT-181 -- A schedule installed through the Linux seams writes a persistent systemd timer, fires its service command and is removed

This document is the execution contract for `BOT-181`. It names the verb, the files and the behaviour it proves, and it gives one bash block an operator runs from a plain terminal, once with the stub executor and once with a real external executor.

---

## 1. OVERVIEW

The operator installs a cron bot's schedule through the installer with the Linux seams, the ones `defaultSeams('linux')` picks, and a stand-in `systemctl` that records each call. A first install is held and writes no unit. Enabling it writes a service and a timer and runs `systemctl --user enable --now` on the timer. The block then starts the service's command with the service's environment, as systemd would at a fire, and the bot runs. Disable removes the units and uninstall removes the job file.

### Why This Matters

Schedules were macOS only. A Linux host now gets systemd user timers behind the installer's one seam, so the same transaction, holds and read-back apply. The stand-in `systemctl` keeps the scenario from installing anything on the machine that runs it.

---

## 2. SCENARIO CONTRACT

- Objective: Prove the held install, the units and the persistent timer on enable, a fire of the service command, and the removal, all through `systemctl --user`.
- Real user request: `Run my bot on a schedule on my Linux box.`
- Prompt: `Run my bot on a schedule on my Linux box.`
- Expected execution process: build one cron bot, write a stand-in `systemctl`, drive install, enable, a fire, disable and uninstall through the Linux seams, print the units and the recorded `systemctl` calls, then remove the world.
- Expected signals: `install: ok` with `hold: first-install loaded: false units: none`, `enable: ok` with the `.service` and `.timer` listed, a timer holding four `OnCalendar=` lines and `Persistent=true`, a fire that prints `bots: pb-timer run <run id> completed`, `units: none` after disable, `job file: gone` after uninstall, and only `--user` calls in the log.
- Desired user-visible outcome: a Linux schedule fires the bot and comes off cleanly, and nothing outside the throwaway world changes.
- Pass/fail: PASS if every step reads `ok`, the units appear only between enable and disable, the timer is persistent, the fire completes and every recorded call starts with `--user`. FAIL otherwise.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Run my bot on a schedule on my Linux box.`

> **Recursion guard.** The command line of `bots run`, `bots drain` and `bots chat` must never contain an executor word: `claude`, `codex`, `opencode` or `vibe`. The runner's recursion guard reads the command lines of every ancestor process and fails the run on a match; `bots run` reports that with exit 3, while `bots drain` and `bots chat` report it as a failed run and never exit 3. Start the block in bash from a plain terminal or a detached tmux session with a clean environment, never from inside an AI runtime session, and record a refusal as a SKIP with its blocker.

> **Two executors.** Run the block once as it stands (`VARIANT=stub`), where the shipped test executor is first on PATH, so the install pins it and the fired `runtime: {kind: cli-codex}` run answers `stub done` without a model, and once with `VARIANT=external`, where the bot is `runtime: {kind: cli-pi, model: glm-5.3-flash}` with `sandbox: read-only`, the install pins the `pi` it finds and the fired run is one short model call. The external run keeps `HOME` as the job's home, because `pi` reads its llmgateway login from there. Its two checks must print a path and `1`, or the external run is a SKIP naming the missing login. Judge a live run by its output text, never by an exit code alone, and never grade the wording of a model's reply.

> **Nothing reaches the host.** The seams get a stand-in `systemctl` by absolute path, the unit folder and the job folder sit under the world, and no `launchctl` or real `systemctl` is called.

### Commands

Run from the repository root in bash, once with the default `VARIANT=stub` and once with `VARIANT=external`. One block.

```bash
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
STUB_DIR="$RT/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(d="$(mktemp -d)" && cd "$d" && pwd -P)" && test -n "$W" && echo "world: $W" || { echo "mktemp failed, no world made" >&2; exit 1; }
mkdir -p "$W/checkout/bots/pb-timer" "$W/checkout/.skilled/bin" "$W/acct" "$W/state" "$W/cfg" "$W/fake-bin" "$W/enabled" "$W/skilled/.skilled/skills/.state"
git -C "$W/checkout" init -q && git -C "$W/skilled" init -q
printf '.skilled/skills/.state/*/*\n' > "$W/skilled/.gitignore"
# The install preflight resolves the runner at <checkout>/.skilled/bin/bots.cjs, so the world links it.
ln -s "$REPO_ROOT/.skilled/bin/bots.cjs" "$W/checkout/.skilled/bin/bots.cjs"
printf '{"identity": "local/bots-playbook", "stateRoot": "%s"}\n' "$W/state" > "$W/checkout/bots/config.json"
if [ "$VARIANT" = external ]; then
  command -v pi; echo "pi: exit=$?"
  pi --list-models glm-5.3-flash 2>/dev/null | grep -c '^llmgateway'; echo "models: exit=$?"
  printf -- '---\nid: pb-timer\ntrigger: {kind: cron, expression: "*/15 * * * *"}\nruntime: {kind: cli-pi, model: glm-5.3-flash}\nsandbox: read-only\nisolation: shared\ndelivery: local-only\nbudget: {timeoutSeconds: 120}\n---\nReply with the single word ready and nothing else. Do not ask a question, run tools or edit files.\n' > "$W/checkout/bots/pb-timer/BOT.md"
  RUN_PATH="$(dirname "$NODE"):$(dirname "$(command -v pi)"):/usr/bin:/bin"; JOB_HOME="$HOME"
else
  printf -- '---\nid: pb-timer\ntrigger: {kind: cron, expression: "*/15 * * * *"}\nruntime: {kind: cli-codex}\nisolation: shared\ndelivery: local-only\n---\nAnswer in one line.\n' > "$W/checkout/bots/pb-timer/BOT.md"
  RUN_PATH="$STUB_DIR:$(dirname "$NODE"):/usr/bin:/bin"; JOB_HOME="$W/acct"
fi
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook add -A
git -C "$W/checkout" -c user.email=playbook@example.invalid -c user.name=playbook commit -q --no-verify -m "bot world"
# The stand-in systemctl: it logs each call and keeps the enabled units as files under the world.
cat > "$W/fake-bin/systemctl" <<'FAKE'
#!/bin/bash
echo "$*" >> "$SYSTEMCTL_LOG"
unit="${@: -1}"
case "$2" in
  daemon-reload) exit 0 ;;
  enable) touch "$SYSTEMCTL_ENABLED/$unit" ;;
  disable) rm -f "$SYSTEMCTL_ENABLED/$unit" ;;
  is-enabled) test -e "$SYSTEMCTL_ENABLED/$unit" ;;
  show) printf 'ActiveState=inactive\nExecMainStartTimestampMonotonic=0\nExecMainStatus=0\n' ;;
  *) exit 64 ;;
esac
FAKE
chmod +x "$W/fake-bin/systemctl"
# The driver: the installer's transaction through the Linux seams, then a fire of the rendered service command.
cat > "$W/drive.mts" <<'DRIVE'
import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const { RT, W, JOB_HOME, RUN_PATH } = process.env as Record<string, string>;
const installer = await import(`${RT}/lib/installer.ts`);
const { systemdSeams } = await import(`${RT}/lib/systemd-seams.ts`);
const unitDir = `${W}/cfg/.config/systemd/user`;
const systemctl = (args: string[]) => {
  const run = spawnSync(`${W}/fake-bin/systemctl`, ['--user', ...args], { encoding: 'utf8', env: { ...process.env, SYSTEMCTL_LOG: `${W}/systemctl.log`, SYSTEMCTL_ENABLED: `${W}/enabled` } });
  return { status: run.status, stdout: run.stdout ?? '', stderr: run.stderr ?? '' };
};
const checker = (root: string, env: NodeJS.ProcessEnv) => {
  const run = spawnSync(process.execPath, [`${RT}/../scripts/bot-check.cjs`, root], { env, encoding: 'utf8' });
  return { exitCode: run.status ?? 2, lines: (run.stdout ?? '').split('\n').filter(Boolean) };
};
const seams = { ...systemdSeams({ accountHome: JOB_HOME, configHome: `${W}/cfg/.config`, systemctl }), checker };
const input = { checkoutRoot: `${W}/checkout`, skilledTree: `${W}/skilled`, botId: 'pb-timer', env: { ...process.env, PATH: RUN_PATH }, seams };
const units = () => (existsSync(unitDir) && readdirSync(unitDir).length > 0 ? readdirSync(unitDir).sort().join(',') : 'none');
const say = (name: string, result: { ok: boolean; reason?: string; detail?: string }) => console.log(`${name}: ${result.ok ? 'ok' : `${result.reason}: ${result.detail ?? ''}`}`);
const installed = installer.installSchedule(input);
say('install', installed);
if (!installed.ok) process.exit(1);
console.log(`hold: ${installed.value.hold} loaded: ${installed.value.loaded} units: ${units()}`);
const label = installed.value.labels[0];
say('enable', installer.enableSchedule(input));
console.log(`units: ${units()}`);
const timer = readFileSync(`${unitDir}/${label}.timer`, 'utf8');
console.log(`timer: ${timer.split('\n').filter((line) => /^(OnCalendar|Persistent|Unit)=/.test(line)).join(' / ')}`);
// Three rendering rules the bot above does not exercise: cron's either-day rule, an interval timer, a control character.
const { translateCron } = await import(`${RT}/lib/cron-translator.ts`);
const { systemdOnCalendar, renderSystemdUnits } = await import(`${RT}/lib/systemd-render.ts`);
const both = translateCron('0 9 1 * 1');
console.log(`both days: ${both.ok && both.value.kind === 'calendar' ? both.value.entries.flatMap(systemdOnCalendar).join(' / ') : 'not a calendar'}`);
const every = renderSystemdUnits({ Label: 'com.skilled.bots.x.y.0', ProgramArguments: ['/bin/true'], StartInterval: 900 });
console.log(`interval timer persistent: ${every.ok && /Persistent=/.test(every.value.timer ?? '') ? 'yes' : 'no'}`);
const broken = renderSystemdUnits({ Label: 'com.skilled.bots.x.y.0', ProgramArguments: ['/bin/true'], StartInterval: 900, WorkingDirectory: '/srv/repo\n[Service]' });
console.log(`newline in a path: ${broken.ok ? 'rendered' : `${broken.reason} ${broken.detail}`}`);
// Start the service's command with the service's environment, as systemd would at a fire.
const service = readFileSync(`${unitDir}/${label}.service`, 'utf8').split('\n');
const unquote = (word: string) => word.replace(/\\(["\\])/g, '$1').replace(/%%/g, '%').replace(/\$\$/g, '$');
const words = (text: string) => [...text.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((match) => unquote(match[1] as string));
const env: Record<string, string> = { HOME: JOB_HOME, PATH: RUN_PATH };
for (const line of service.filter((entry) => entry.startsWith('Environment='))) {
  const pair = words(line.slice('Environment='.length))[0] as string;
  env[pair.slice(0, pair.indexOf('='))] = pair.slice(pair.indexOf('=') + 1);
}
const argv = words((service.find((line) => line.startsWith('ExecStart=')) as string).slice('ExecStart='.length));
const cwd = (service.find((line) => line.startsWith('WorkingDirectory=')) as string).slice('WorkingDirectory='.length).replace(/%%/g, '%');
const fired = spawnSync(argv[0] as string, argv.slice(1), { cwd, env, encoding: 'utf8', timeout: 300_000 });
console.log(`fire: ${`${fired.stdout}\n${fired.stderr}`.split('\n').filter((line) => line.startsWith('bots: pb-timer')).join(' / ')} exit=${fired.status}`);
say('disable', installer.disableSchedule(input));
console.log(`units: ${units()}`);
say('uninstall', installer.uninstallSchedule(input));
console.log(`job file: ${existsSync(installed.value.plistPaths[0]) ? 'present' : 'gone'}`);
DRIVE
(cd "$RT" && RT="$RT" W="$W" JOB_HOME="$JOB_HOME" RUN_PATH="$RUN_PATH" "$NODE" --import tsx "$W/drive.mts"); echo "drive: exit=$?"
echo "systemctl calls:"; sed 's/^/  /' "$W/systemctl.log"
grep -vc '^--user ' "$W/systemctl.log"; echo "non-user calls: exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W"
```

### Expected

- `install: ok` then `hold: first-install loaded: false units: none`.
- `enable: ok` then `units: com.skilled.bots.local_2fbots-playbook.pb-timer.0.service,com.skilled.bots.local_2fbots-playbook.pb-timer.0.timer`, the identity `local/bots-playbook` encoded as the label grammar writes it.
- `timer: OnCalendar=*-*-* *:00:00 / OnCalendar=*-*-* *:15:00 / OnCalendar=*-*-* *:30:00 / OnCalendar=*-*-* *:45:00 / Persistent=true / Unit=<label>.service`.
- `both days: Mon *-*-* 09:00:00 / *-*-01 09:00:00`: cron `0 9 1 * 1` fires on the 1st or on a Monday, so it renders as two lines, not one that needs both.
- `interval timer persistent: no`, since systemd ignores `Persistent=` on an interval timer.
- `newline in a path: systemd-job-invalid WorkingDirectory`.
- `fire: bots: pb-timer run <run id> completed exit=0`.
- `disable: ok` then `units: none`, and `uninstall: ok` then `job file: gone`, and `drive: exit=0`.
- The `systemctl calls:` list holds `--user daemon-reload`, `--user enable --now <label>.timer`, `--user is-enabled --quiet <label>.timer` and `--user disable --now <label>.timer`, and then `0` with `non-user calls: exit=1`.
- External: the same lines, with the fire one short model call.

### Evidence

The install, enable, disable and uninstall lines, the units before and after, the timer line, the fire line and the recorded `systemctl` calls.

### Pass / Fail

- **Pass**: every step reads `ok`, the held install writes no unit, the timer carries four calendars and `Persistent=true`, the fire completes and every recorded call starts with `--user`.
- **Fail**: `both days` prints one line holding both `Mon` and `01`, the interval timer carries `Persistent=`, a newline renders, a step refuses, a unit exists after a held install or after disable, the timer lacks `Persistent=true`, the fire does not complete, or a call lacks `--user`.
- **Skip**: only when `node` or `git` is missing, or for `VARIANT=external` when `pi` is not on `PATH` or lists no `llmgateway` row for `glm-5.3-flash`, or when the recursion guard refuses the fired run, naming the blocker.

### Failure Triage

1. `install: lint` refusal: the seams' `plutil` reads the job file through `parsePlistXml` in `runtime/lib/systemd-render.ts`.
2. Units after a held install: `bootstrap` in `runtime/lib/systemd-seams.ts` must return the held status before it writes a unit.
3. The fire refuses or exits 2: the service's `Environment=` lines must carry the pinned state root, identity and the scheduled-fire marker the job file holds.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| [manual-testing-playbook.md](../manual-testing-playbook.md) | Root directory page and scenario summary |
| `schedule-lifecycle/systemd-timer-backend.md` | Canonical per-feature execution contract |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/systemd-seams.ts` | The Linux seams the scenario drives |
| `.skilled/skills/system-skilled-bots/runtime/lib/systemd-render.ts` | The service, timer and path units |
| `.skilled/skills/system-skilled-bots/runtime/lib/installer.ts` | `defaultSeams` and the one transaction |
| `.skilled/skills/system-skilled-bots/runtime/tests/systemd-backend.vitest.ts` | The golden units and the automated twin of this scenario |

---

## 5. SOURCE METADATA

- Group: Schedule Lifecycle
- Playbook ID: BOT-181
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `schedule-lifecycle/systemd-timer-backend.md`
