const fs = require("fs");
const L = process.argv[2];
const rec = fs.readFileSync(L + "/.iter-003-event.json", "utf8").trim();
const O = "specs/system-skilled-bots/context/OpenMausBot-main/docs/";
const TC = "specs/system-skilled-bots/context/tinychannels-main/";
const OB = "specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md";
const HM = "specs/system-skilled-bots/context/hermes-muse-main/skills/companion/references/memory.md";
const findings = [
  ["OpenMausBot keeps MEMORY.md, topic files, archive.md and daily logs in the bot workspace, created on the first turn", [O + "memory.md"]],
  ["OpenMausBot loads the first 200 lines or 24 KB of MEMORY.md each turn plus a topic index capped at 40 topics or 2000 characters", [O + "memory.md"]],
  ["OpenMausBot keeps MEMORY.md within budget on every write by moving the oldest dated entries to archive.md, archive first, one entry at most 1000 characters and 20 lines", [O + "memory.md"]],
  ["OpenMausBot recalls before each turn with keyword search over topic files and other conversations, up to four notes and four passages in the message, labelled as notes not instructions", [O + "memory.md"]],
  ["OpenMausBot memory upkeep files facts with a model call, keeps core facts in MEMORY.md marked noticed, learns from group chats only when enabled, and runs a nightly tidy-up that archives, dedupes and strikes the older contradiction with undo", [O + "memory.md"]],
  ["OpenMausBot writes owner-only and atomically, redacts credential-looking text before disk, and its memory switch stops loading, recall, upkeep, tools and search inclusion", [O + "memory.md"]],
  ["OpenMausBot team memory is per-person, revisioned, capped at a 6000-byte prompt budget with pinned rules, and stale writes return 409 or 428", [O + "memory.md"]],
  ["OpenMausBot keeps SOUL.md outside memory as standing instructions capped at 24000 bytes and reported as a soul change, not a memory write", [O + "approval-levels.md", O + "headless-cli.md"]],
  ["tinychannels keeps no memory of its own: it is a channel contract whose storage inventory is delivery, remote sessions and WhatsApp Web persistence", [TC + "docs/spec/README.md", TC + "docs/spec/storage-needs.md"]],
  ["tinychannels carries only the host memory signals across the channel boundary: a MemoryActivity event, a clear_memory disconnect flag, a memory_chunks_deleted count and a legacy conversation_memory_key", [TC + "crates/tinychannels-bus/src/web/events.rs", TC + "crates/tinychannels-bus/src/controllers/requests.rs", TC + "crates/tinychannels-bus/src/channel/session.rs"]],
  ["OpenBot keeps personal memory in CopilotKit Intelligence when entitled and in its own tables otherwise, and the personal edition has no memory at all", [OB]],
  ["OpenBot writes from both sides with a confirmation step: the person wrote it, or a Bot-formed or imported memory once the person confirms it, with OpenBot keeping origin, review state and forming Bot", [OB]],
  ["OpenBot reads only the person own memories by asking for user scope with no project access and dropping project-scoped results", [OB]],
  ["hermes-muse keeps no second profile: native memory holds what the user said, Muse never rewrites SOUL, USER or MEMORY, and its hourly intake saves stated facts without secrets or guesses", [HM]],
  ["hermes-muse makes room by merging or shortening in the same batch and never deletes outright, and a staged write waits for memory approve or reject", [HM]]
];
const lines = [rec];
findings.forEach(([label, sources], i) => {
  lines.push(JSON.stringify({ type: "finding", id: "f-iter003-" + String(i + 1).padStart(3, "0"), label, iteration: 3, sources }));
});
fs.writeFileSync(L + "/deltas/iter-003.jsonl", lines.join("\n") + "\n");
console.log("delta lines:", lines.length);
