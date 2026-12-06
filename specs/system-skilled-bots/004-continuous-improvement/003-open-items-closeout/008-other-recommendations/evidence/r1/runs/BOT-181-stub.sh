REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
RT="$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime"
STUB_DIR="$RT/tests/fixtures/stub-executor"
VARIANT="${VARIANT:-stub}"; echo "variant: $VARIANT"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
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
