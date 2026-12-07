---
title: "Per-bot apps"
description: "Lets a bot name the connector servers it may reach, hands each run a filtered UTCP config holding only those and refuses a name the repository config does not hold."
trigger_phrases:
  - "per-bot apps"
  - "bots apps key"
  - "filtered utcp config"
  - "bot connector servers"
version: 1.0.0.0
---

# Per-bot apps

## 1. OVERVIEW

Lets a bot name the connector servers it may reach, hands each run a filtered UTCP config holding only those and refuses a name the repository config does not hold.

A bot that can reach every server in the repository can reach the one that sends mail, and nobody said it could. The `apps` key is the seam that keeps a bot to the servers it named, and the filtered file travels with the run so a child cannot fall back to the whole list.

---

## 2. HOW IT WORKS

`apps` is a frontmatter key holding a list of server names. The parser checks the shape only, so a value that is not a list or a list holding an entry that is not a non-empty string is refused as `apps-invalid` before anything runs. A blank name passes the parser and fails the name check instead, because a name is matched exactly and never trimmed. Every run then resolves the declared names against the checkout's `.utcp_config.json`, reading the `name` of each entry in `manual_call_templates`. A name the config does not hold is refused as `apps-unknown-server`, and one refusal names every unknown name. A missing config is `utcp-config-missing` and a config that does not parse, or whose `manual_call_templates` is not a list, is `utcp-config-invalid`. A config with no template list holds no name, so a declared name there is unknown rather than a broken config. The honored names keep the source config's order and each appears once. A bot that declares nothing reads no config at all, so a missing or broken file can never widen it.

Every run writes `<runFolder>/utcp.json` before any tree exists. The copy keeps every top-level key of the source and filters one list. It makes each relative `env_file_path` absolute against the source config's folder. It resolves no variable, so it holds no credential. A bot that declares nothing gets a file holding an empty `manual_call_templates` and no other key. The child receives `UTCP_CONFIG_FILE` naming that file, which is the first path the Code Mode server reads, so the filter travels with the run. A filtered config narrows only a child that starts in its own tree, because the project pin resolves against the child's working folder, so a declaration on any other isolation is refused as `apps-unenforceable` before any config is read. An empty declaration counts as a declaration there. A worktree run copies the run folder's bytes into the tree root, so the two can never differ. It puts the tree's own file back the moment the child exits. A tree that held no file has its copy removed. A run killed between the write and the restore leaves the filtered copy behind, and the next open of that tree restores it from the tree's own git index. A link or a directory at the path is removed rather than followed, so a restore never writes outside the tree.

The run record carries the honored names in `posture.apps`, in the source config's order. It carries an empty list when none was declared. A run refused on its declaration records an empty list and writes no `utcp.json`. The definition checker runs the same resolver, so a name the runner would refuse fails before anything installs. An unknown name is the hard invariant `apps-unknown-server`, and a checkout with no readable config is reported as information rather than a failure, because that is a checkout defect and not a definition defect.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/apps.ts` | Shared | The config reader, the name resolver, the filtered writer and the tree restore |
| `.skilled/skills/system-skilled-bots/runtime/lib/definition.ts` | Shared | Parses the `apps` key into `posture.apps` and refuses `apps-invalid` |
| `.skilled/skills/system-skilled-bots/runtime/lib/runner.ts` | Shared | The two run refusals, the run folder copy, the tree copy and `UTCP_CONFIG_FILE` |
| `.skilled/skills/system-skilled-bots/runtime/lib/run-record.ts` | Shared | The `posture.apps` field the record carries |
| `.skilled/skills/system-skilled-bots/scripts/bot-check.cjs` | Script | The `apps-unknown-server` invariant over the same resolver |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/apps.vitest.ts` | Vitest | The declaration, the resolver, the written file, the record, the child environment and the two refusals |
| `.skilled/skills/system-skilled-bots/runtime/tests/definition.vitest.ts` | Vitest | The parsed posture a definition without `apps` carries |
| `.skilled/skills/system-skilled-bots/runtime/tests/bot-check.vitest.ts` | Vitest | The checker's `apps-unknown-server` invariant over its fixture |
| `.skilled/skills/system-skilled-bots/runtime/tests/runner-support.ts` | Test harness | The temp checkout, the stub executor and the receipt a case reads |
| `.skilled/skills/system-skilled-bots/scripts/fixtures/apps-unknown-server/` | Fixture | The bot declaring one known name and one unknown name the checker fails |

---

## 4. SOURCE METADATA

- Group: Apps
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `apps/per-bot-apps.md`

Related references:
- [bot-definition-contract.md](../definition/bot-definition-contract.md) - the frontmatter key set `apps` belongs to
- [executor-posture-and-secret-guard.md](../runs/executor-posture-and-secret-guard.md) - the posture a run records beside the honored names
- [definition-checker.md](../definition/definition-checker.md) - the checker that reports an unknown name
