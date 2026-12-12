// ───────────────────────────────────────────────────────────────────
// MODULE: Pi Native MCP Advisory
// ───────────────────────────────────────────────────────────────────

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import * as os from "node:os";
import { isHookEnabled } from "../../shared/hook-flags.mjs";

/** Deliver the migration advisory as hidden model context at session start. */
export default function nativeMcpAdvisory(pi: ExtensionAPI): void {
  pi.on("session_start", async (event, ctx) => {
    if (event.reason !== "startup" && event.reason !== "new") return;

    try {
      if (!isHookEnabled("native-mcp-advisory")) return;

      const core = await import("../lib/native-mcp-advisory.cjs");
      const findings = core.scanNativeMcp({
        runtime: "pi",
        repoRoot: ctx.cwd,
        homeDir: os.homedir(),
      });
      const advisory = core.renderAdvisory(findings);
      if (!advisory) return;

      pi.sendMessage({ customType: "native-mcp-advisory", content: advisory, display: false });
    } catch {
      // An advisory failure must not block session startup.
    }
  });
}
