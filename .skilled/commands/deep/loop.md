---
description: "Build and run a bounded, verified loop nested in its packet: list, rotation or graph. Modes :auto, :confirm."
argument-hint: "<situation> [:auto|:confirm] [--spec-folder=PATH]"
allowed-tools: Read, Write, Edit, Bash, Grep, Glob, Task
---

# Deep Loop

Thin router for building and running a bounded, verified loop in its owning packet.

### MANDATORY INPUT GATE

- Read `$ARGUMENTS` with any `:auto` or `:confirm` suffix and every `--` flag removed. When nothing is left, `<situation>` is missing.
- When `<situation>` is missing and the `:auto` suffix is attached, stop before mode routing and asset loading. Ask: "What should this loop finish? Reply with one sentence naming the work and how each item is checked." Wait for the reply.
- When `<situation>` is missing and `:confirm` or no suffix is attached, ask nothing here. Mode routing shows the consolidated setup prompt, which asks for the situation, the folder and the mode in one reply.
- Use only `$ARGUMENTS` or the operator's reply as `<situation>`. Never infer it from context, conversation history or open files.

## 1. ROUTER CONTRACT

- Bind `<situation>` through the mandatory input gate before anything else runs.
- Resolve the owning spec folder through Gate 3. Treat `--spec-folder` as the candidate path when supplied.
- Keep `goal.md`, `loop.md` and `loop-state.jsonl` in that owning packet.
- The AI dispatches ready items. Never use `loop.cjs` as the executor or worker dispatcher.
- Do not load the workflow until the situation, owner folder and execution mode are resolved.

---

## 2. OWNED ASSETS

| Purpose | Asset |
|---------|-------|
| Packet route map | `.skilled/skills/system-deep-loop/deep-loop/ROUTER.md` |
| Packet loop contract | `.skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md` |
| Loop runner | `.skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs` |
| Presentation | `.skilled/commands/deep/assets/deep-loop-presentation.txt` |
| Workflow | `.skilled/commands/deep/assets/deep-loop.yaml` |

---

## 3. MODE ROUTING

1. Parse an attached `:auto` or `:confirm` suffix and bind the remaining arguments as workflow inputs.
2. With `:confirm` or no suffix, show the consolidated setup prompt from `.skilled/commands/deep/assets/deep-loop-presentation.txt` and wait for the choice.
3. Load `.skilled/skills/system-deep-loop/SKILL.md`, then `.skilled/skills/system-deep-loop/deep-loop/SKILL.md`.
4. Follow the packet's `ROUTER.md` and load its `references/loop-contract.md` leaf on every invocation.
5. Load `.skilled/commands/deep/assets/deep-loop.yaml` and follow its steps with the resolved inputs.
6. Stop and report a missing resource or unresolved owner folder. Do not substitute another workflow.

---

## 4. EXECUTION TARGETS

| Mode | Target |
|------|--------|
| `:auto` | `.skilled/commands/deep/assets/deep-loop.yaml` with `execution_mode: auto` |
| `:confirm` | `.skilled/commands/deep/assets/deep-loop.yaml` with `execution_mode: confirm` |

---

## 5. PRESENTATION BOUNDARY

The following content lives only in `.skilled/commands/deep/assets/deep-loop-presentation.txt`:

- the consolidated setup prompt and the auto fail-fast display
- the `:confirm` approval display of the drafted Loop row and `loop.md`
- the round line, the result displays, the examples and the next-step suggestions

Read that asset before showing any prompt or result. In `:auto`, continue to the first round after `loop.cjs check` passes.

---

## 6. WORKFLOW SUMMARY

The workflow drafts and checks the packet loop, applies the confirmation gate when selected, dispatches ready items through the AI, records verification results, then reports the runner's stop value, reason, open_items and findings as printed. When stop is `no_progress` or `capped` with open P0 or P1 findings, it carries out the goal.md Loop row's no-progress exit instead of reporting the loop as finished.
