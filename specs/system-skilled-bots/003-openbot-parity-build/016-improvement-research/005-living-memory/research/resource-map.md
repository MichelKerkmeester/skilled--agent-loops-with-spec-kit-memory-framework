---
title: "Resource Map — Research how skilled bots could gain living memory, and compare every repo in specs/system-skilled-bots/context with what the memory phase built. The repos are buzz-main, hermes-muse-main, OpenBot-main, OpenGhost-main, openhuman-main read together with openhuman-full, OpenMausBot-main, rakazo-main, tinychannels-main and turnstone-main. For each repo find what memory it keeps, who writes it (the agent itself, the operator, or both with a confirmation step), how it is bounded and tidied (consolidation, summarising, forgetting), how it is recalled (whole-file injection, search over past sessions or runs, ranked recall or embeddings), what user modelling it does, and how it guards secrets and privacy. A repo that keeps no memory says so with the evidence that shows it. Our side is the memory phase at specs/system-skilled-bots/003-openbot-parity-build/005-memory and its design folder, and the product code it built: .skilled/skills/system-skilled-bots/runtime/lib/memory.ts, buildBotPrompt and the REMEMBER marker parse in .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts, the proposal write in .skilled/skills/system-skilled-bots/runtime/lib/runner.ts, the confirm and reject settle in .skilled/skills/system-skilled-bots/runtime/lib/answer.ts and .skilled/skills/system-skilled-bots/runtime/lib/needs-you.ts, and the remember verb in .skilled/bin/bots.cjs. Today a bot reads two bounded files, the shared file and its own, each at most 60 entries and 3,600 bytes, injected whole into its prompt inside a labelled untrusted block. The operator adds and forgets facts with bots remember, and a bot proposes at most one fact per clean run with a [REMEMBER] line that becomes a memory-proposal item the operator confirms or rejects with bots answer. The remember write forms are refused inside a bot child run, so a bot never writes its own memory unconfirmed. The memory phase left out three things on purpose, and its spec.md lines 100, 101 and 103 give the reasons: the tidy rewrite, because it needs a model call inside a verb; a memory service, embeddings or ranked recall, because a small team reads two files; and a per-person file, because the state root is already per OS user. Any row that brings one of these back must answer that reason. The planned build children are under specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build, so name the one a row extends or say it needs a new child. Then recommend what living memory should mean for skilled bots. Cite every repo claim as [SOURCE: path:line] with a path under specs/system-skilled-bots/context, and every product claim as [SOURCE: path:line] with a path under .skilled. Change no product file. Do not reopen the frozen decisions D1 to D6: D4 keeps the state root owner-only and D6 keeps out the desktop app, the research skip list and a browser computer per bot. No recommendation may let a bot start, queue, schedule or answer another bot. A bot's own memory write must never become a way around operator confirmation unless the row names an explicit new decision row for it. In research.md give a section Repo Comparison with one table whose header row is exactly | Repo | Memory kept | Writer | Bounding and tidying | Recall | User modelling | Secrets and privacy | and one row per repo named above, openhuman-main and openhuman-full sharing one row. In research.md Recommendations give one table whose header row is exactly | ID | Opportunity | Area | Value | Cost | Evidence | Plan seed | with ids LM-01 upward in rank order of value against cost, Value as High, Medium or Low, Cost as S, M or L, and no pipe character inside any cell. Every Opportunity cell starts with Repo: then the source repo and its pattern and a full stop, then holds Ours: and Target: in that order, naming our current behaviour and the target behaviour. Every Evidence cell holds at least one SOURCE citation of a file and line under specs/system-skilled-bots/context for the repo pattern and at least one SOURCE citation of a file and line under .skilled for our current behaviour. Every Plan seed cell starts with 018: followed by exactly new child or extends and a three-digit 018 child number, and a full stop, then Frozen: followed by none or the D number it touches and a full stop, then Confirmation: followed by kept or needs decision row and a full stop, then the phase scope, the files it touches and its first acceptance check."
description: "Auto-generated research resource map from convergence evidence."
---
# Resource Map

<!-- SPECKIT_TEMPLATE_SOURCE: resource-map | v1.1 -->

---

## Summary

- **Total references**: 78
- **By category**: READMEs=0, Documents=0, Commands=0, Agents=0, Skills=8, Specs=69, Scripts=1, Tests=0, Config=0, Meta=0
- **Missing on disk**: 0
- **Scope**: research convergence output for 005-living-memory
- **Generated**: 2026-11-30T05:57:10.619Z

> **Action vocabulary**: `Created` · `Updated` · `Analyzed` · `Removed` · `Cited` · `Validated` · `Moved` · `Renamed`.
> **Status vocabulary**: `OK` · `MISSING` · `PLANNED`.

## 5. Skills

> `.skilled/skills/**` including `SKILL.md`, `references/`, `assets/`, `feature-catalog/`, `manual-testing-playbook/`, `scripts/`, `shared/`, `runtime/`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/skills/system-skilled-bots/runtime/lib/answer.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/channel-link.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/conversation.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/definition.ts | Cited | OK | Citations=1; Iterations=1 |
| .skilled/skills/system-skilled-bots/runtime/lib/dispatch.ts | Cited | OK | Citations=2; Iterations=2 |
| .skilled/skills/system-skilled-bots/runtime/lib/memory.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/runtime/lib/runner.ts | Cited | OK | Citations=3; Iterations=3 |
| .skilled/skills/system-skilled-bots/USER-GUIDE.md | Cited | OK | Citations=1; Iterations=1 |

---

## 6. Specs

> `.opencode/specs/**` and `specs/**`. Takes precedence over `Config` for spec-folder JSON metadata.

| Path | Action | Status | Note |
|------|--------|--------|------|
| specs/system-skilled-bots/003-openbot-parity-build/005-memory/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/001-trust-gates/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/008-record-provenance/spec.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/018-improvements-build/goal.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/003-openbot-parity-build/goal.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/crates/buzz-acp/src/engram_fetch.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/crates/buzz-cli/src/commands/mem.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/crates/buzz-core/src/engram.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/desktop/src/features/agent-memory/lib/buildMemoryGraph.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/desktop/src/features/agent-memory/ui/MemorySection.tsx | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/buzz-main/docs/practical-information-flow-for-buzz-agents.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/hermes-muse-main/docs/DESIGN.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/hermes-muse-main/hermes_muse/kernel/upkeep.py | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/hermes-muse-main/prompts/jobs/intake.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/hermes-muse-main/prompts/jobs/nightly.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/hermes-muse-main/SECURITY.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/hermes-muse-main/skills/companion/references/memory.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/hermes-muse-main/templates/dreams/alignment/derived/ALIGNMENT_SYNTHESIS.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/api/openapi/memory.yaml | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenBot-main/docs/architecture.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenBot-main/docs/automatic-learning.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/docs/how-openbot-works.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenBot-main/shared/tool-name.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenGhost-main/agent-prompt.js | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenGhost-main/agent-tools.js | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenGhost-main/chat.js | Cited | OK | Citations=3; Iterations=3 |
| specs/system-skilled-bots/context/OpenGhost-main/fact-keeper.js | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenGhost-main/memory.js | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenGhost-main/settings-memory.js | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-full/docs/gitbooks/en/features/memory.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/crates/tinymemory-api/src/consolidate/mod.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/docs/specs/memory-v2.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-full/vendor/tinymemory/README.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/host_policy.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/lifecycle/memory_block.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/lifecycle/mod.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/openhuman-main/crates/openhuman-core/src/memory/README.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/docs/approval-levels.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/docs/headless-cli.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/docs/memory.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/memory-dream.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/memory-entries.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/memory-fact-checks.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/memory-journal.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/memory-organize.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/memory-store.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/memory-tidy.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/memory-topics.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/memory-upkeep.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/profile-learned.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/OpenMausBot-main/server/workspace.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/rakazo-main/docs/memory.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/rakazo-main/packages/adapters/src/memory/memory-context.prompt.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/rakazo-main/packages/adapters/src/memory/memory-tools.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/rakazo-main/packages/adapters/src/tools/builtin-memory.tool-definition.ts | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/rakazo-main/packages/contracts/src/bots/bot-memory.ts | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-bus/src/channel/session.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-bus/src/controllers/requests.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/crates/tinychannels-bus/src/web/events.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/docs/channel-architecture.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/docs/spec/README.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/docs/spec/storage-needs.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/tinychannels-main/src/host/mod.rs | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/turnstone-main/docs/memory.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/turnstone-main/docs/personas.md | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/turnstone-main/docs/tools.md | Cited | OK | Citations=2; Iterations=2 |
| specs/system-skilled-bots/context/turnstone-main/turnstone/core/memory_relevance.py | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/turnstone-main/turnstone/core/metacognition.py | Cited | OK | Citations=1; Iterations=1 |
| specs/system-skilled-bots/context/turnstone-main/turnstone/tools/memory.json | Cited | OK | Citations=1; Iterations=1 |

---

## 7. Scripts

> Executable or build/test scripts: `.sh`, `.js`, `.ts`, `.mjs`, `.cjs`, `.py`.

| Path | Action | Status | Note |
|------|--------|--------|------|
| .skilled/bin/bots.cjs | Cited | OK | Citations=2; Iterations=2 |

---

---

## Lineage Delta Sources

| Lineage | Delta |
|---------|-------|
| devin | lineages/devin/deltas/iter-001.jsonl |
| devin | lineages/devin/deltas/iter-002.jsonl |
| devin | lineages/devin/deltas/iter-003.jsonl |
| fable | lineages/fable/deltas/iter-001.jsonl |
| fable | lineages/fable/deltas/iter-002.jsonl |
| fable | lineages/fable/deltas/iter-003.jsonl |
