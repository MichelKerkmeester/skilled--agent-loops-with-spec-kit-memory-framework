---
title: "Legacy Name Compatibility"
description: "The old advisor names that stay accepted after the rename, and the kill switch that keeps its own name and gains three aliases."
trigger_phrases:
  - "legacy name compatibility"
  - "legacy advisor names"
  - "old advisor names"
  - "advisor rename aliases"
version: 0.8.1.0
---

# Legacy Name Compatibility

---

## 1. OVERVIEW

Keep a checkout, a shell and a daemon that predate the rename working without an operator edit. The rename changed the skill name and the display name, and every old form still works. The kill switch is the one name that did not change.

---

## 2. HOW IT WORKS

Five forms stay accepted. Each one resolves to the current name, and the current name wins whenever both are set.

| Form | What stays accepted | Source |
|---|---|---|
| `SYSTEM_SKILL_ADVISOR_*` variables | Copied onto the matching `SYSTEM_SKILLED_ADVISOR_*` variable while the new name is unset. | `.skilled/bin/lib/legacy-advisor-env.cjs` |
| `/tmp/system-skill-advisor` daemon | Reused while its old launcher lease names a live process. | `.skilled/bin/lib/launcher-ipc-bridge.cjs` |
| `system-skill-advisor` service id | Accepted by the launcher IPC bridge beside the current id. | `.skilled/bin/lib/launcher-ipc-bridge.cjs` |
| `system-skill-advisor.json` plugin config | Read when `system-skilled-advisor.json` is absent. | `.opencode/plugins/system-skilled-advisor.js` |
| `SYSTEM_SKILL_ADVISOR_DISABLED` kill switch | Keeps its name, and `SYSTEM_SKILLED_ADVISOR_DISABLED`, `SYSTEM_SKILLED_ADVISOR_HOOK_DISABLED` and `SYSTEM_SKILLED_ADVISOR_PLUGIN_DISABLED` work as aliases. | `.skilled/hooks/shared/hook-flags.cjs` |

The kill switch keeps its name because `SYSTEM_SKILL_ADVISOR_DISABLED` derives from the short `skill-advisor` token. The three `SYSTEM_SKILLED_ADVISOR_*` spellings are aliases, so a shell that exports the new name still silences the advisor.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/bin/lib/legacy-advisor-env.cjs` | Library | Source reference |
| `.skilled/bin/lib/launcher-ipc-bridge.cjs` | Library | Source reference |
| `.skilled/hooks/shared/hook-flags.cjs` | Library | Source reference |
| `.opencode/plugins/system-skilled-advisor.js` | Implementation | Source reference |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/bin/legacy-advisor-env.vitest.ts` | Automated test | Validation reference |
| `.skilled/bin/launcher-ipc-bridge-legacy-names.vitest.ts` | Automated test | Validation reference |
| `.skilled/skills/system-skilled-advisor/runtime/tests/legacy-env-aliases.vitest.ts` | Automated test | Validation reference |
| `.opencode/plugins/tests/system-skilled-advisor.test.cjs` | Automated test | Validation reference |
| `Playbook scenario [CP-005](../../manual-testing-playbook/compat-and-disable/legacy-name-acceptance.md).` | Manual playbook | Source reference |

---

## 4. SOURCE METADATA

- Group: Command surface
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `cli-surface/legacy-name-compat.md`

Related references:

- [`skill-advisor-cli.md`](../../feature-catalog/cli-surface/skill-advisor-cli.md).
- [`compat-entrypoint.md`](../../feature-catalog/cli-surface/compat-entrypoint.md).
- [`hooks/skill-advisor-hook.md`](../../hooks/skill-advisor-hook.md).
