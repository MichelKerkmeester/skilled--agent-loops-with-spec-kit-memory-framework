// ───────────────────────────────────────────────────────────────────
// MODULE: OpenCode Native MCP Advisory
// ───────────────────────────────────────────────────────────────────
'use strict';

import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { definePlugin } from './lib/v2-bridge.js';

const require = createRequire(import.meta.url);

function sessionIdFrom(input) {
  if (!input || typeof input !== 'object') return null;

  const candidates = [
    input.sessionID,
    input.sessionId,
    input.session?.id,
    input.properties?.sessionID,
    input.properties?.info?.sessionID,
    input.properties?.info?.id,
  ];
  return candidates.find((candidate) => typeof candidate === 'string' && candidate.trim())?.trim() || null;
}

async function nativeMcpAdvisoryPlugin(ctx) {
  let advisoryCore;
  let isHookEnabled;
  try {
    advisoryCore = require('../hooks/native-mcp-advisory/lib/native-mcp-advisory.cjs');
    ({ isHookEnabled } = require('../hooks/shared/hook-flags.cjs'));
  } catch {
    return {};
  }

  const repoRoot = ctx?.directory || process.cwd();
  const handledSessions = new Set();

  return {
    async 'experimental.chat.system.transform'(input, output) {
      try {
        if (!output || typeof output !== 'object') return;
        if (!isHookEnabled('native-mcp-advisory')) return;

        const sessionId = sessionIdFrom(input);
        if (!sessionId || handledSessions.has(sessionId)) return;
        handledSessions.add(sessionId);

        const findings = advisoryCore.scanNativeMcp({
          runtime: 'opencode',
          repoRoot,
          homeDir: homedir(),
        });
        const advisory = advisoryCore.renderAdvisory(findings);
        if (!advisory) return;

        output.system = Array.isArray(output.system) ? output.system : [];
        output.system.push(advisory);
      } catch {
        // Fail open so an advisory error cannot block a chat turn.
      }
    },
  };
}

export default definePlugin('native-mcp-advisory', nativeMcpAdvisoryPlugin);
