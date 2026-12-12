const fs = require("fs");
const D = "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/research/lineages/a-opencode-go";
const SID = "fanout-a-opencode-go-1796923822082-1a8tdu";
const q5 = "BOUNDING: How do the bounded re-review-loop fixes apply to a loop whose shape is invented per run?";
const q6 = "VERIFICATION OWNERSHIP: How does the mode make orchestrator-side verification the default rather than optional?";
const P = "specs/system-deep-loop/loop-architecture/007-bounded-re-review-loops";
const B = "specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/001-research/scratch/bots-loops";
const findings = [
  ["f-iter003-001", "The round cap is now blocked at authoring time and counts rounds or generations, never iterations; the bounded re-review mode defaults to three generations and only an explicit flag raises it.", [P + "/002-blocking-goal-loop-lint", P + "/004-bounded-re-review-mode/spec.md", ".skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs", ".skilled/commands/deep/review.md"]],
  ["f-iter003-002", "Stable finding identity makes round-over-round progress honest: round 14 reported 11 active P1 rows that were 4 distinct findings under 4 lineage ids and wordings, and the merge now reports distinct active findings beside raw rows.", [P + "/003-stable-finding-identity/spec.md", P + "/003-stable-finding-identity/implementation-summary.md"]],
  ["f-iter003-003", "A bounded generation has a snapshot, a delta scope, a replay obligation and five typed outcomes (clean, fixAndRerun, stalled, capReached, notRun); a stall stops the chain and a generation past the cap is refused with exit 3.", [".skilled/commands/deep/review.md", ".skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs"]],
  ["f-iter003-004", "Scope rules bound work as much as the cap: 46 of 102 raw active P0/P1 rows were about the packet's own earlier-round records, and describing docs stayed out of scope until round 20; the fix excludes round records and sweeps describing docs into round 1.", [P + "/005-review-scope-rules/spec.md", P + "/005-review-scope-rules/implementation-summary.md"]],
  ["f-iter003-005", "A finished-but-hung lineage holds its slot and a hand kill throws its findings away (audited round 22); the reap rule waits for its writes to settle for two minutes and counts its findings.", [P + "/006-finished-lineage-reap/spec.md", P + "/006-finished-lineage-reap/implementation-summary.md"]],
  ["f-iter003-006", "Unbounded snapshot retention is a real cost: 26 generations held 8.8 GB, almost all bulk byte copies with no evidence value; retention keeps reports, registries and state and expires bulky baselines.", [P + "/009-review-archive-retention/spec.md"]],
  ["f-iter003-007", "A worker that exits 0 having written nothing proves completion is not a worker signal: the single-executor path sent no child-dispatch preamble, so the first cli-codex iteration stopped at the documentation-scope question, wrote nothing and exited 0.", [P + "/008-dispatch-gate-preamble/spec.md"]],
  ["f-iter003-008", "Orchestrator-side verification is the bots loop's stated rule but is not mechanical: the main session checks every worker export, diff, test rerun and strict validation, and the orchestrator refuted leaf fix R25, while deep-research post-dispatch validation checks only that artifacts and fields exist.", [B + "/005-011/spec.md", B + "/005/combined-synthesis.md", ".skilled/commands/deep/assets/deep-research.yaml"]],
  ["f-iter003-009", "The bounded-loop fixes transfer to an invented shape only as contract invariants the mode validates and defaults: round_cap, no_progress_exit, scope/exclude, worker_reap, retention, and a verify stage owned by the orchestrator on which a node closes.", [P + "/spec.md", ".skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs"]]
];
const iteration = {
  type: "iteration", iteration: 3, run: 3, runId: SID, sessionId: SID, lineageId: SID,
  mode: "research", target_agent: "deep-research", agent_definition_loaded: true,
  resolved_route: "Resolved route: mode=research target_agent=deep-research",
  executor: { kind: "cli-opencode", model: "opencode-go/deepseek-v4.1-flash", reasoningEffort: "max" },
  status: "complete",
  focus: "BOUNDING and VERIFICATION OWNERSHIP: how bounded re-review fixes and orchestrator verification apply to a shape invented per run",
  findingsCount: findings.length, newInfoRatio: 0.8,
  noveltyJustification: "Seven findings introduce measured bounding failures and their contract mapping; two restate the goal-lint cap and the review outcome vocabulary.",
  keyQuestions: [q5, q6], answeredQuestions: [q5, q6],
  ruledOut: ["relying on the worker status complete", "copying the review workflow as the bounding mechanism", "treating the goal lint as sufficient bounding"],
  focusTrack: "verification", edgeCase: "partial-success",
  toolsUsed: ["Read", "Grep", "Glob", "Bash"],
  sourcesQueried: [P + "/spec.md", P + "/003-stable-finding-identity/spec.md", P + "/004-bounded-re-review-mode/spec.md", P + "/005-review-scope-rules/spec.md", P + "/006-finished-lineage-reap/spec.md", P + "/008-dispatch-gate-preamble/spec.md", P + "/009-review-archive-retention/spec.md", ".skilled/skills/system-deep-loop/runtime/scripts/rereview.cjs", ".skilled/commands/deep/review.md", ".skilled/skills/sk-doc/sk-create-goal/references/authoring-standards.md", B + "/005-011/spec.md", B + "/005/combined-synthesis.md", ".skilled/commands/deep/assets/deep-research.yaml"],
  graphEvents: []
};
const rows = [iteration];
for (const [id, label, sources] of findings) rows.push({ type: "finding", id, label, iteration: 3, sources });
rows.push({ type: "ruled_out", direction: "relying on the worker status complete", reason: "A worker exited 0 with nothing written, and the orchestrator had to refute a leaf fix.", iteration: 3 });
rows.push({ type: "observation", id: "obs-iter003-001", packet: "bots", classification: "unverified", iteration: 3, label: "The operator's specific guard-fix defect (would re-queue a run on every later answer) is not recorded in this checkout; kept as an observation, not evidence." });
fs.writeFileSync(D + "/deltas/iter-003.jsonl", rows.map((r) => JSON.stringify(r)).join("\n") + "\n");
fs.writeFileSync(D + "/prompts/iter-003-event.json", JSON.stringify(iteration));
console.log("rows", rows.length, "findings", findings.length);
