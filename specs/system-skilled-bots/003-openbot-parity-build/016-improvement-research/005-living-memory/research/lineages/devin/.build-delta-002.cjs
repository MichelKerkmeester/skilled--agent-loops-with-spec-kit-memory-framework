const fs = require("fs");
const L = process.argv[2];
const rec = fs.readFileSync(L + "/.iter-002-event.json", "utf8").trim();
const R = "specs/system-skilled-bots/context/rakazo-main/docs/memory.md";
const B = "specs/system-skilled-bots/context/buzz-main/";
const T = "specs/system-skilled-bots/context/turnstone-main/";
const findings = [
  ["rakazo keeps per-bot MEMORY.md notes written as the bot works, one fact per line, rewritten rather than duplicated, capped at 4 KB by merging or removing", [R]],
  ["rakazo keeps Shared memory that every bot in the space reads and keeps up to date", [R]],
  ["rakazo offers five optional memory providers with recall by meaning, an Isolated default scope, a Shared scope and a per-bot override", [R]],
  ["rakazo Hindsight path learns from bounded conversation excerpts unless turned off, with retry and cleanup budgets, and deleting a bot removes only its own retained sessions", [R]],
  ["rakazo separates learning from instruction authority: recalled and summarized content stays derived data and imported banks need explicit recall", [R]],
  ["rakazo memory never crosses spaces", [R]],
  ["buzz agent memory is a NIP-AE engram: an encrypted Nostr event keyed by the agent-to-owner NIP-44 conversation key, with core holding identity, lessons and goals", [B + "crates/buzz-acp/src/engram_fetch.rs", B + "crates/buzz-core/src/engram.rs"]],
  ["buzz writer is the agent itself with no confirmation step: buzz mem set, patch and rm, and the owner reads through the same conversation key", [B + "crates/buzz-cli/src/commands/mem.rs"]],
  ["buzz injects the core body whole once per new session, nudges onboarding on confirmed absence, and emits nothing on error so an outage is not read as empty memory", [B + "crates/buzz-acp/src/engram_fetch.rs"]],
  ["buzz bounds by structure: one head per slug by newest created_at then lower id, a monotonic write clock, a 65535-byte plaintext ceiling, a 255-byte slug and a tombstone for rm", [B + "crates/buzz-core/src/engram.rs"]],
  ["buzz desktop memory viewer is owner-gated and read-only, building a tree from slug references and flagging orphans and dangling refs", [B + "desktop/src/features/agent-memory/lib/buildMemoryGraph.ts", B + "desktop/src/features/agent-memory/ui/MemorySection.tsx"]],
  ["turnstone uses exactly our four memory types plus five scopes, an identity tuple that upserts, and a required description as the retrieval hook", [T + "docs/memory.md"]],
  ["turnstone injects an immutable body-free index and persists up to five BM25-ranked pointers per user turn, reading bodies only through an explicit get", [T + "docs/memory.md"]],
  ["turnstone writers are both: the model through the memory tool and the operator through the REST and console APIs, with nudges after corrections and wrap-ups", [T + "docs/memory.md", T + "turnstone/tools/memory.json"]],
  ["turnstone enforces scope isolation by session kind, keeps coordinator out of the REST API and makes deletion irreversible", [T + "docs/memory.md"]]
];
const lines = [rec];
findings.forEach(([label, sources], i) => {
  lines.push(JSON.stringify({ type: "finding", id: "f-iter002-" + String(i + 1).padStart(3, "0"), label, iteration: 2, sources }));
});
fs.writeFileSync(L + "/deltas/iter-002.jsonl", lines.join("\n") + "\n");
console.log("delta lines:", lines.length);
