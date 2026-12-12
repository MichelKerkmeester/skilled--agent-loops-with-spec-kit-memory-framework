const fs = require("fs");
const D = "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/research/lineages/a-opencode-go";
const SID = "fanout-a-opencode-go-1796923822082-1a8tdu";
const q7 = "NESTING: How does a loop inside a packet, phase child or goal record state, survive compaction and hand-over, and close cleanly?";
const q8 = "CONCURRENCY: What is the smallest rule that keeps scope checks honest when several workers share a worktree?";
const B = "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops";
const findings = [
  ["f-iter004-001", "Packet continuity is a ladder (handover.md, then _memory.continuity, then spec docs) and the continuity writer binds to the leaf that holds the work, following last_active_child_id at a phase parent and writing nothing when paths name two children.", [".skilled/skills/system-spec-kit/references/workflows/quick-reference.md", ".skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js"]],
  ["f-iter004-002", "A hand-over note carries Goal, Done, Remaining work and In-flight state with Active command and Running workers; a receiver reads goal.md, re-runs the active command, resumes the packet and completes the note.", [".skilled/hooks/session-handover/handoff-protocol.md"]],
  ["f-iter004-003", "The goal is carried by a separate goal_packet lookup with goal_root for a worktree-only packet; finished goals are skipped and the nearest packet with an unticked criterion within budget wins, while the goal-posture rule keeps goal.md as the only goal state.", [".skilled/hooks/session-handover/goal-carry-over.md", "AGENTS.md"]],
  ["f-iter004-004", "Deep-loop packets are local to the target: root specs use {spec_folder}/research/, child phases and sub-phases use their own local packet, so nested runs do not spill into ancestor roots and resume/restart bind to the exact target.", [".skilled/skills/system-spec-kit/references/structure/folder-structure.md", ".skilled/skills/system-deep-loop/deep-research/SKILL.md"]],
  ["f-iter004-005", "Decision capture queues answers under the session cwd; a linked worktree shares the primary checkout folder, so an answer can land in the start checkout while the save runs in the worktree, unless the loop records an explicit packet and checkout binding.", [".skilled/hooks/decision-capture/lib/README.md"]],
  ["f-iter004-006", "The fan-out runtime has no conflict-safe parallel-write substrate: it rejects wave assignment and depends_on/touches with 'requires conflict-safety substrate' and forces the flat pool.", [".skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs"]],
  ["f-iter004-007", "The bots route notes show overlapping writers reading files mid-change and two workers plus the orchestrator mutating bots.cjs in place from /tmp copies in the same minutes; the note calls for a scratch checkout per mutation next time.", [B + "/004/cycles.md"]],
  ["f-iter004-008", "git status is a whole-worktree predicate, so per-file locks cannot make a scope check honest; the 008 goal's scope criterion holds only when no other writer touches the worktree, and AI_SESSION_CHILD=1 exits before the worktree guard warns.", ["specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md", ".skilled/hooks/git-worktree-guard/README.md"]],
  ["f-iter004-009", "The smallest workable rule is one writer per worktree at a time: nodes declare mutates, readers may share, and writers are serialized or isolated into their own worktrees; per-file locks are insufficient.", [".skilled/skills/sk-git/references/worktree-workflows.md", ".skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs"]]
];
const iteration = {
  type: "iteration", iteration: 4, run: 4, runId: SID, sessionId: SID, lineageId: SID,
  mode: "research", target_agent: "deep-research", agent_definition_loaded: true,
  resolved_route: "Resolved route: mode=research target_agent=deep-research",
  executor: { kind: "cli-opencode", model: "opencode-go/deepseek-v4.1-flash", reasoningEffort: "max" },
  status: "complete",
  focus: "NESTING and CONCURRENCY: state, compaction and hand-over survival for a nested loop, and the smallest honest worktree rule",
  findingsCount: findings.length, newInfoRatio: 0.82,
  noveltyJustification: "Six findings are new mechanism detail from continuity, handover and capture code; three restate packet locality, the fan-out guard and worktree isolation.",
  keyQuestions: [q7, q8], answeredQuestions: [q7, q8],
  ruledOut: ["per-file locks as the isolation rule", "binding state by process cwd", "carrying loop state only in the goal"],
  focusTrack: "continuity", edgeCase: "partial-success",
  toolsUsed: ["Read", "Grep", "Glob", "Bash"],
  sourcesQueried: [".skilled/skills/system-spec-kit/references/workflows/quick-reference.md", ".skilled/skills/system-spec-kit/runtime/cli/dist/continuity/generate-context.js", ".skilled/hooks/session-handover/handoff-protocol.md", ".skilled/hooks/session-handover/goal-carry-over.md", "AGENTS.md", ".skilled/skills/system-spec-kit/references/structure/folder-structure.md", ".skilled/skills/system-deep-loop/deep-research/SKILL.md", ".skilled/hooks/decision-capture/lib/README.md", ".skilled/skills/system-deep-loop/runtime/scripts/fanout-run.cjs", B + "/004/cycles.md", "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/goal.md", ".skilled/hooks/git-worktree-guard/README.md", ".skilled/skills/sk-git/references/worktree-workflows.md"],
  graphEvents: []
};
const rows = [iteration];
for (const [id, label, sources] of findings) rows.push({ type: "finding", id, label, iteration: 4, sources });
rows.push({ type: "ruled_out", direction: "per-file locks as the isolation rule", reason: "git status and the scope check are worktree-wide; a lock cannot hide an unrelated file.", iteration: 4 });
rows.push({ type: "observation", id: "obs-iter004-001", packet: "hooks", classification: "mechanism-verified", iteration: 4, label: "The answer-recording incident itself is not recorded in this checkout; the cwd-bound capture mechanism that explains it is documented." });
fs.writeFileSync(D + "/deltas/iter-004.jsonl", rows.map((r) => JSON.stringify(r)).join("\n") + "\n");
fs.writeFileSync(D + "/prompts/iter-004-event.json", JSON.stringify(iteration));
console.log("rows", rows.length, "findings", findings.length);
