// ───────────────────────────────────────────────────────────────────
// MODULE: Process Environment Dump Rule Tests
// ───────────────────────────────────────────────────────────────────

// Dependency-free tests for the process-environment dump rule. Run: node --test <this file>
// Every command below is a literal string judged by the rule or fed to an adapter as a payload.
// None of them is ever run.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { evaluateDispatch, evaluateProcessEnvDump } from './dispatch-rule-checks.mjs';
import {
  PROCESS_ENV_DUMP_GUARD,
  PROCESS_ENV_DUMP_RULE_ID,
  processEnvDumpMessage,
  processEnvDumpTarget,
} from './process-env-dump.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, '../../../..');
const SKILLS_ROOT = path.join(REPO_ROOT, '.skilled', 'skills');
const CLAUDE_ADAPTER = path.join(HERE, '../claude/dispatch-preflight-lint.mjs');

const BLOCKED = {
  'ps with an environment flag': [
    'ps e', 'ps eww', 'ps auxe', 'ps axeww', 'ps -E', 'ps -Ep 1', 'ps -AE', 'ps -p 1 -E', 'ps eww -p 123', 'sudo ps eww',
    '/bin/ps ewwx', 'ps eww 2>&1',
  ],
  'pgrep and pkill with -l and -f in any order': [
    'pgrep -fl pi', 'pgrep -lf pi', 'pgrep -f -l pi', 'pgrep -l -f pi', 'pgrep -fil pi', 'pgrep -u root -fl pi', 'pkill -fl pi',
    'pkill -9 -fl pi', 'pkill -TERM -l -f pi', 'pgrep -fl "pi" 2>/dev/null',
  ],
  'env and printenv with no program to run, piped or not': [
    'env', 'env | grep X', 'env|sort', 'printenv', 'printenv HOME', 'printenv | grep KEY', '/usr/bin/env', '/usr/bin/printenv',
    'sudo env', 'env -0', 'env -u FOO', 'env FOO=bar', 'env -i', 'FOO=1 env', 'command env', 'nohup env', 'env -S "env"',
  ],
  'the variable listings of the shell': [
    'export -p', 'export', 'export -p | grep K', 'declare -x', 'declare -p', 'declare -p FOO', 'declare -px', 'typeset -x',
    'typeset -p', 'declare', 'set', 'set | grep KEY', 'set;ls',
  ],
  'the kernel environment file': [
    'cat /proc/self/environ', 'cat /proc/1234/environ', 'tr "\\0" "\\n" < /proc/self/environ', 'strings /proc/*/environ',
    'cat "/proc/$$/environ"', 'xargs -0 -n1 < /proc/self/environ', 'cat /proc/self/task/1/environ',
  ],
  'a chain, a group, a substitution, a quote trick or a nested shell': [
    'ls && env', 'ls || printenv', 'ls\nenv', 'echo $(printenv)', 'echo "$(env)"', 'cat <(env)', 'echo `printenv`', '(env)',
    '{ env; }', 'if true; then env; fi', '"en"v', "e''nv", 'pr""intenv', 'ps "e"ww', 'eval "env"', 'x=$(env)',
    'bash -c "env | grep x"', "sh -lc 'printenv'", 'bash -c "ps eww"', 'bash <<EOF\nenv\nEOF',
  ],
};

const ALLOWED = [
  // A program follows the wrapper, so the environment goes to it and not to the output.
  'env VAR=x cmd', 'env -u X cmd', 'env -i PATH=/bin cmd', 'env NODE_ENV=test node app.js', 'env -S "FOO=1 pi -p hi"', 'env -C /tmp ls',
  '/usr/bin/env bash script.sh', 'sudo env FOO=1 ls',
  // Process ids and liveness, without the long listing.
  'pgrep -f pi', 'pgrep -l pi', 'pgrep -x pi', 'pgrep -fx pi', 'pgrep -u root -f pi', 'pgrep -P 12 -f x', 'pkill -f pi', 'pkill -9 -f pi',
  'pkill -l pi', 'pgrep -f x | head -1', 'kill -0 123', 'kill -0 $pid && echo alive',
  'ps -p 123 -o pid=', 'ps -p 123 -o etime=', 'ps -o command= -p 5', 'ps -o pid=,etime= -p 99', 'ps aux', 'ps -ef', 'ps -eo pid,args',
  'ps ax', 'ps -axo etime,pid', 'ps axo etime', 'ps -p $$ -o pid= 2>/dev/null', 'ps aux > report', 'ps -A -o pid=,pgid=,stat=', 'ps -e',
  'ps aux | grep foo',
  // Changing the shell, or defining a variable, prints nothing.
  'set -e', 'set -euo pipefail', 'set +x', 'set -- a b', 'set -o pipefail', 'export FOO=bar', 'export FOO', 'export -n FOO', 'export -f fn',
  'declare -x FOO=bar', 'declare FOO=1', 'declare -r X=1', 'declare -a arr=(1 2)', 'typeset -i n=3', 'declare -f', 'local x=1',
  // A lookup or a mention is not a run.
  'command -v env', 'command -v printenv', 'command -v pi', 'which env', 'type printenv', 'echo env', 'echo "printenv"',
  'grep -n "export -p" README.md', 'grep -rn "pgrep -fl" docs', 'git commit -m "block env and set"', 'git log --grep env', 'cat env.txt',
  'cat /proc/self/status', 'cat /proc/cpuinfo', 'docker compose up', 'npm test', 'node --test file.test.mjs',
  // The replacement forms the skills and playbooks now teach, which print names or counts and never a value.
  "awk 'BEGIN{for(k in ENVIRON) print k}' | grep -v '^OPENCODE_API_KEY$' | grep -q '^OPENCODE_' && echo IN || echo OK",
  "awk 'BEGIN{for(k in ENVIRON) print k}' | grep -E '(^|_)DEVIN_'",
  "awk 'BEGIN{for(k in ENVIRON) print k}' | grep -c notion_NOTION_TOKEN",
  "! awk 'BEGIN{for(k in ENVIRON) if (k ~ /_API_KEY$/ && ENVIRON[k] ~ /./) f=1; exit !f}'",
  '[ -n "${OBSIDIAN_API_KEY+x}" ] && echo "set" || echo "UNSET"',
  'pgrep -f "aside mcp" || echo "no leaked process"',
  'pgrep -f chrome | wc -l',
  'ps -ww -o pid=,command= -p "$(pgrep -f chrome | paste -sd, -)"',
  'ps -ww -o pid=,command= -p "$(pgrep -f "chrome.*--user-data-dir" | paste -sd, -)"',
  // A here-document body is data for the program that reads it, not a command line.
  "cat > f.md <<'EOF'\nenv\nprintenv\nexport -p\nset\npgrep -fl x\nEOF",
  "git commit -m \"$(cat <<'EOF'\nfix\nenv\nset\nEOF\n)\"",
  "python3 - <<'PY'\nprint(1)\nenv\nPY",
];

test('every form that prints a process environment is named by the rule', () => {
  for (const [group, commands] of Object.entries(BLOCKED)) {
    for (const command of commands) {
      assert.ok(processEnvDumpTarget(command), `${group}: ${JSON.stringify(command)}`);
    }
  }
});

test('a command that runs a program, checks liveness or only names these words is not named', () => {
  for (const command of ALLOWED) {
    assert.equal(processEnvDumpTarget(command), null, JSON.stringify(command));
  }
});

test('input that is not a command line is never named', () => {
  for (const input of [undefined, null, '', 42, {}]) {
    assert.equal(processEnvDumpTarget(input), null);
  }
});

test('the refusal names the three safe replacements', () => {
  const message = processEnvDumpMessage('pgrep -fl');
  assert.match(message, /pgrep -f <pattern> without -l/);
  assert.match(message, /kill -0 <pid>/);
  assert.match(message, /\[ -n "\$\{NAME-\}" \] && echo set/);
  assert.match(message, /awk 'BEGIN\{for\(k in ENVIRON\) print k\}' \| grep <pattern>/);
});

test('evaluateDispatch carries the verdict as one blocking violation, with no dispatch in the command', () => {
  const verdicts = evaluateDispatch('pgrep -fl pi', SKILLS_ROOT);
  assert.equal(verdicts.length, 1);
  assert.equal(verdicts[0].skill, PROCESS_ENV_DUMP_GUARD);
  assert.equal(verdicts[0].violations.length, 1);
  assert.equal(verdicts[0].violations[0].id, PROCESS_ENV_DUMP_RULE_ID);
  assert.equal(verdicts[0].violations[0].severity, 'block');
  assert.deepEqual(evaluateDispatch('pgrep -f pi', SKILLS_ROOT), []);
  assert.deepEqual(evaluateDispatch('kill -0 123', SKILLS_ROOT), []);
});

test('evaluateProcessEnvDump answers alone for an adapter that skips non-dispatch commands', () => {
  assert.equal(evaluateProcessEnvDump('env | sort').skill, PROCESS_ENV_DUMP_GUARD);
  assert.equal(evaluateProcessEnvDump('env FOO=1 node app.js'), null);
  assert.equal(evaluateProcessEnvDump(undefined), null);
});

function runClaudeAdapter(command, env = {}) {
  return spawnSync(process.execPath, [CLAUDE_ADAPTER], {
    input: JSON.stringify({ tool_name: 'Bash', tool_input: { command } }),
    encoding: 'utf8',
    env: {
      ...process.env,
      CLAUDE_PROJECT_DIR: REPO_ROOT,
      SYSTEM_HOOKS_DISABLED: '',
      SYSTEM_DISPATCH_GUARD_DISABLED: '',
      SYSTEM_DISPATCH_DISABLED: '',
      ...env,
    },
  });
}

test('the Claude preflight denies a process-environment dump, passes a pid lookup and honors the switch', () => {
  const denied = runClaudeAdapter('pgrep -fl pi');
  assert.equal(denied.status, 0);
  const decision = JSON.parse(denied.stdout).hookSpecificOutput;
  assert.equal(decision.permissionDecision, 'deny');
  assert.match(decision.permissionDecisionReason, /\[process-env-dump\]/);
  assert.match(decision.permissionDecisionReason, /kill -0 <pid>/);

  const allowed = runClaudeAdapter('pgrep -f pi');
  assert.equal(allowed.status, 0);
  assert.equal(allowed.stdout, '');

  const switchedOff = runClaudeAdapter('pgrep -fl pi', { SYSTEM_DISPATCH_GUARD_DISABLED: '1' });
  assert.equal(switchedOff.status, 0);
  assert.equal(switchedOff.stdout, '');
});
