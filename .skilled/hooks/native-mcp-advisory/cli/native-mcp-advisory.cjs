#!/usr/bin/env node
// ╔══════════════════════════════════════════════════════════════════════════╗
// ║ COMPONENT: native-mcp-advisory session-start runner                      ║
// ╠══════════════════════════════════════════════════════════════════════════╣
// ║ PURPOSE: Deliver the shared native MCP advisory in each runtime's        ║
// ║          model-visible session-start envelope and fail open on errors.  ║
// ╚══════════════════════════════════════════════════════════════════════════╝
'use strict';

// ─────────────────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ─────────────────────────────────────────────────────────────────────────────

const os = require('node:os');
const path = require('node:path');

// ─────────────────────────────────────────────────────────────────────────────
// 2. CONSTANTS
// ─────────────────────────────────────────────────────────────────────────────

const RUNTIMES = new Set(['claude', 'codex', 'cursor', 'devin', 'pi', 'opencode']);
const PROJECT_ROOT_ENV = Object.freeze({
  claude: 'CLAUDE_PROJECT_DIR',
  codex: 'CODEX_PROJECT_DIR',
  cursor: 'CURSOR_PROJECT_DIR',
  devin: 'DEVIN_PROJECT_DIR',
});

// ─────────────────────────────────────────────────────────────────────────────
// 3. HELPERS
// ─────────────────────────────────────────────────────────────────────────────

function parseArguments(argv) {
  const options = { runtime: 'claude', declineName: null };
  for (let index = 0; index < argv.length; index += 1) {
    if (argv[index] === '--runtime' && typeof argv[index + 1] === 'string') {
      const candidate = argv[index + 1].toLowerCase();
      if (RUNTIMES.has(candidate)) options.runtime = candidate;
      index += 1;
    } else if (argv[index] === '--decline' && typeof argv[index + 1] === 'string') {
      options.declineName = argv[index + 1];
      index += 1;
    }
  }
  return options;
}

function resolveRepoRoot(runtime, env) {
  const rootVariable = PROJECT_ROOT_ENV[runtime];
  const configuredRoot = rootVariable && typeof env[rootVariable] === 'string' ? env[rootVariable].trim() : '';
  return path.resolve(configuredRoot || process.cwd());
}

function responseFor(runtime, text) {
  if (runtime === 'cursor') {
    return text ? { permission: 'allow', agent_message: text } : { permission: 'allow' };
  }
  if (!text) return null;
  if (runtime === 'codex' || runtime === 'devin') {
    return {
      hookSpecificOutput: {
        hookEventName: 'SessionStart',
        additionalContext: text,
      },
    };
  }
  return text;
}

function emit(runtime, text) {
  try {
    const response = responseFor(runtime, text);
    if (response === null) return;
    const output = typeof response === 'string' ? response : JSON.stringify(response);
    process.stdout.write(`${output}\n`);
  } catch (_) {
    // A broken output pipe must not block a runtime session.
  }
}

function displayServerName(name) {
  return String(name).replace(/[\u0000-\u001f\u007f]/g, '');
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. CLI ENTRYPOINT
// ─────────────────────────────────────────────────────────────────────────────

function runCli(argv = process.argv.slice(2), env = process.env) {
  let runtime = 'claude';
  try {
    const options = parseArguments(argv);
    runtime = options.runtime;
    const {
      declineServer,
      isEnabled,
      renderAdvisory,
      scanNativeMcp,
    } = require('../lib/native-mcp-advisory.cjs');
    const repoRoot = resolveRepoRoot(runtime, env);

    if (options.declineName !== null) {
      if (declineServer(repoRoot, options.declineName)) {
        process.stdout.write(`[native-mcp-advisory] Declined native MCP server: ${displayServerName(options.declineName)}\n`);
      }
      return;
    }

    // The live process environment is passed as undefined so hook-flags also
    // reads the persisted hook-flags.env; an injected env (tests) stays exact.
    const flagEnv = env === process.env ? undefined : env;
    if (!isEnabled(flagEnv)) {
      emit(runtime, '');
      return;
    }

    const advisory = renderAdvisory(scanNativeMcp({
      runtime,
      repoRoot,
      homeDir: os.homedir(),
      env: flagEnv,
    }));
    emit(runtime, advisory);
  } catch (_) {
    emit(runtime, '');
  } finally {
    process.exitCode = 0;
  }
}

if (require.main === module) runCli();
