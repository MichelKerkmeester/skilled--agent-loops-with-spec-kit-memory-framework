const fs = require("fs");

const lin = "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/research/lineages/b-vibe";
const sid = "fanout-b-vibe-1796923822082-1a8tdu";
const SR = ".skilled/skills/sk-doc/sk-create-skill/references/parent-skill";
const B = "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops";

const findings = [
  ["f-iter005-001", "Adding a mode touches eleven named surfaces and only four have a gate: parent-skill-check covers packet registration, stage-one signals, the tie-break and the leaf manifest, mirrors have their own checkers, the hub SKILL.md table is checked only for being named, and rows 4, 5, 6, 8 and 10 have no gate at all.", [SR + "/parent-skills-nested-packets.md"]],
  ["f-iter005-002", "The two most-often-missed surfaces are the hub SKILL.md mode table, the fallback discovery surface when the advisor is unreachable, and the runtime command mirrors, because a command in one runtime tree and absent from three is unreachable from those three.", [SR + "/skill-hub-routing.md"]],
  ["f-iter005-003", "Routing class sets the floor: a metadata mode skips the advisor projection row while a lexical or alias-fold mode needs it plus a drift guard.", [SR + "/parent-skills-nested-packets.md"]],
  ["f-iter005-004", "The registry holds exactly two modes today, both lexical and both carrying a command.", [".skilled/skills/system-deep-loop/mode-registry.json"]],
  ["f-iter005-005", "Command metadata is one fleet-wide array with a row per command carrying command string, owning mode, description, argument hint, mutation class, Gate 3 location and ask-first set, so a new command is one row there plus a shipped command file plus mirror syncs.", [".skilled/skills/system-deep-loop/command-metadata.json"]],
  ["f-iter005-006", "Confirmed hypothesis: a fan-out run refuses --extend as a hard stop before any lineage spawns, with a usage error saying nothing was spawned and the run is unchanged.", [".skilled/commands/deep/assets/deep-research.yaml"]],
  ["f-iter005-007", "Confirmed hypothesis: a dispatch from the operator own CLI session is refused by an ancestry check and a session-variable check, and SPECKIT_ALLOW_HOST_SESSION_EXECUTOR=1 skips exactly those two layers while lineage, stack and lockfile layers still refuse.", [".skilled/skills/system-deep-loop/runtime/feature-catalog/executor/executor-audit.md"]],
  ["f-iter005-008", "Partly corrected hypothesis: this executor kind cannot run as a single executor at all because the workflow branch refuses it, and this lineage invocation record shows no sandbox mode and no sandbox enforcement, so the read-only write failure is a flag outcome rather than a runtime limit.", [".skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs", lin + "/invocation-metadata.json"]],
  ["f-iter005-009", "Confirmed hypothesis: literal line citations rot between waves, recorded as 134 architecture anchors moved by a git-diff script rather than a worker, plus stale ARCHITECTURE.md anchors found and fixed in the same cycle table.", [B + "/004/cycles.md"]],
  ["f-iter005-010", "Confirmed hypothesis: a verification command can be green and about something else, because a per-hub gate run without its hub argument reports on whichever hub it defaults to.", [SR + "/skill-hub-routing.md"]],
  ["f-iter005-011", "Fit: both shipped commands are thin routers over an owned workflow YAML, both use the :auto and :confirm suffix pair, and both are lexical, which is the family a new /deep:loop command would join.", [".skilled/commands/deep/research.md", ".skilled/commands/deep/review.md"]],
];

const iteration = {
  type: "iteration",
  iteration: 5,
  runId: sid,
  sessionId: sid,
  lineageId: sid,
  mode: "research",
  target_agent: "deep-research",
  agent_definition_loaded: true,
  resolved_route: "Resolved route: mode=research target_agent=deep-research",
  run: 5,
  status: "complete",
  focus: "Wiring cost, fit, and the operator hypotheses verified one by one",
  findingsCount: findings.length,
  newInfoRatio: 0.9,
  noveltyJustification: "10 of 11 findings are new to this run; 1 restates the mode count the packet spec already measured.",
  keyQuestions: [
    "WIRING COST: what is the minimum honest set of registry, router, metadata and mirror files a new mode must touch, per skill-hub-routing.md and the create:skill-parent rules?",
    "FIT: what should the command and its modes be called, how does it differ from /deep:research and /deep:review without duplicating them, and should those two become presets of the new mode?",
  ],
  answeredQuestions: [
    "WIRING COST: what is the minimum honest set of registry, router, metadata and mirror files a new mode must touch, per skill-hub-routing.md and the create:skill-parent rules?",
    "FIT: what should the command and its modes be called, how does it differ from /deep:research and /deep:review without duplicating them, and should those two become presets of the new mode?",
  ],
  ruledOut: [
    "Registering the dynamic mode as a lexical mode and paying for advisor projection maps plus a drift guard",
    "Folding /deep:research and /deep:review into presets of the new mode",
  ],
  focusTrack: "wiring",
  edgeCase: "partial-success",
  toolsUsed: ["Read", "Grep", "Bash", "Glob"],
  sourcesQueried: [
    SR + "/parent-skills-nested-packets.md:245-300",
    SR + "/skill-hub-routing.md:63-96",
    ".skilled/skills/system-deep-loop/mode-registry.json:20-40",
    ".skilled/skills/system-deep-loop/command-metadata.json",
    ".skilled/commands/deep/research.md:1-5",
    ".skilled/commands/deep/review.md:1-5",
    ".skilled/commands/deep/assets/deep-research.yaml:365-376",
    ".skilled/skills/system-deep-loop/runtime/feature-catalog/executor/executor-audit.md:31",
    ".skilled/skills/system-deep-loop/runtime/scripts/workflow-steps.cjs:457",
    lin + "/invocation-metadata.json",
    B + "/004/cycles.md:21",
  ],
  graphEvents: [],
};

const rows = [JSON.stringify(iteration)];
findings.forEach(([id, label, sources]) => rows.push(JSON.stringify({ type: "finding", id, label, iteration: 5, sources })));
fs.writeFileSync(lin + "/deltas/iter-005.jsonl", rows.join("\n") + "\n");
fs.writeFileSync(lin + "/events/iteration-005-record.json", JSON.stringify(iteration));
console.log("delta rows", rows.length, "findingsCount", iteration.findingsCount);
