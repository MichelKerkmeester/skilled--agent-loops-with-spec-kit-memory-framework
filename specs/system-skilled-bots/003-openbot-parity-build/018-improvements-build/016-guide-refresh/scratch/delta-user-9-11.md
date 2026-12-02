# User guide delta: sections 9, 10 and 11

Audit of `.skilled/skills/system-skilled-bots/USER-GUIDE.md` lines 1533 to 1747 (`## 9. MEMORY, SKILLS AND SECRETS` through `### 11.7 Why does a message from a chat not start a run at once?`) against the merged code in this checkout. Notes only. The guide is not edited here.

Method: every guide sentence that names a literal was read against the file that prints it. Line numbers before a quote are the guide's. Line numbers after a literal are the code's, read from the file itself.

Reading the "Wrong today" parts: a bullet that ends `No change needed` records a claim that was checked and holds against the merged code. Every other bullet is a claim the code contradicts or leaves incomplete, and it is the one to change.

Sources read in full: `USER-GUIDE.md` lines 1533 to 1747, this packet's `spec.md` (Section map, Setup additions to the guides), `.skilled/bin/bots.cjs` (the `remember`, `secret`, `skill`, `workflow`, `setup` and `channel setup` verb groups), `runtime/lib/memory.ts`, `secrets.ts`, `skills.ts`, `skill-proposal.ts`, `definition.ts`, `runner.ts`, `dispatch.ts`, `needs-you.ts`, `approval.ts`, `approval-ladder.ts`, `posture.ts`, `state-root.ts`, `setup-steps.ts`, `first-run-setup.ts`, `chain.ts`, `workflow.ts`, `event-intake.ts`, `event-poll-clickup.ts`, `request-queue.ts`, `request-drain.ts`, `run-record.ts`, `channel.ts`, `channel-signal.ts`, `channel-whatsapp.ts`, `channel-setup.ts`, `channel-terminal.ts`, `installer.ts`, `plist-render.ts`, `repo-config.ts`, `routine-state.ts`, `actor.ts`, `answer.ts`, `scripts/bot-check.cjs`, `scripts/setup-bootstrap.cjs`, `README.md`, and `.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts` (the recursion guard's reason list).

Known Limitations lists read under `018-improvements-build/`: `002-cli-clarity` items naming `USER-GUIDE.md:699`, `916`, `917` and `985`, `012-channel-messages` item 6 naming `USER-GUIDE.md:1100`, `011-declared-chain` item 6 naming Recipe 5, `014-trigger-extensions` item 17 naming `USER-GUIDE.md:223`, `013-grants-and-skills` item 1 (grants, no guide line), `019-first-run-setup` (no guide line), `016-guide-refresh` (the plan itself). None names a line in 1533 to 1747, so no Known Limitations item binds this range. The section map's row for this range is `User 9, 10, 11 | Memory run ids. Quarantined requests and failed-read lines. "Can one bot start another?" still answers no`, and the setup row is `User 10, 11 | The new refusals, and "What does setup change on my machine?"` (`spec.md:141`, `spec.md:155`).

---

## 9.1 Memory

#### 9.1 Memory Wrong today

- Line 1549, the third field of the example row:
  ```text
  	<code>	general	<time>	<user>	bots remember	The weekly report goes out on Friday.
  ```
  The third field is a UTC date, not a time. The append writes `date: new Date().toISOString().slice(0, 10)` at `.skilled/bin/bots.cjs:1345`, and the row is built as `\t${[entry.id, entry.type, entry.date, entry.actor, entry.source, entry.text].join('\t')}` at `.skilled/bin/bots.cjs:1298`. The placeholder should read `<date>` and the shape is `YYYY-MM-DD`.
- Line 1552, `The second read prints the file, its counts and one tab-separated row per entry: the entry id, its type, the date, who wrote it, the source and the text.` Incomplete. A stored entry line now carries an optional sixth field, `run:<run-id>`, written by `serializeEntry` when the append names a run (`runtime/lib/memory.ts:99` `RUN_FIELD_PATTERN`, `runtime/lib/memory.ts:118-121`). The text read does not print it, because the row join at `.skilled/bin/bots.cjs:1298` takes six fields and stops. The `--json` read does print it, as `runId` on the entry (`.skilled/bin/bots.cjs:1278`).
- Line 1552, the same sentence, and the whole subsection: `--list` takes `--json` and the guide never says so. The usage line is `remember --list [--bot <id>] [--json]` at `.skilled/bin/bots.cjs:100`. The document is `{version: 1, botId, path, entries, entryCount, byteCount, skippedLines}` (`.skilled/bin/bots.cjs:1279-1287`), and each entry is `{index, id, type, date, actor, source, text}` plus `runId` when the line holds one (`.skilled/bin/bots.cjs:1278`).
- Line 1562, `A file at either file bound prints bots: memory-full: <path> (<n> entries, <n> bytes), free a line with bots remember --forget <entry-id> and exits 4.` Incomplete for the `--bot` form. The detail appends ` --bot <id>` when the append names a bot, so the line ends `--forget <entry-id> --bot <id>` (`runtime/lib/memory.ts:236-243`).
- Line 1567, `--forget <entry-id> removes the entry whose id --list printed. An id that matches no entry prints bots: memory-entry-unknown: <entry-id> and exits 2.` Incomplete in two ways. The id must be eight lowercase hex characters, and anything else is the same refusal (`runtime/lib/memory.ts:96` `ENTRY_ID_PATTERN`, `runtime/lib/memory.ts:342`). A forget that works prints a line the guide never gives: `bots: entry <id> forgotten from <path> (<n> of 60 entries, <n> of 3600 bytes)` (`.skilled/bin/bots.cjs:1314`).
- Line 1566, `--type takes user, general, feedback or reference, and defaults to general.` Incomplete. A `--type` outside the four prints `bots: memory-entry-invalid: type` and exits 4, not 2 (`runtime/lib/memory.ts:278`, `.skilled/bin/bots.cjs:1351`). The detail is the field name, so `date`, `text`, `actor`, `source` and `runId` each print their own (`runtime/lib/memory.ts:246-261`).
- Line 1568, `--as <name> records who wrote the fact. Without it the entry carries your OS user.` Incomplete. A name the actor grammar refuses prints `bots: actor-invalid: --as takes a name` and exits 2 (`runtime/lib/actor.ts:101`, `.skilled/bin/bots.cjs:1319-1321`).
- Line 1570, `A fact that holds a stored secret is refused bots: memory-secret: <name> and exits 4, because a memory file reaches a prompt.` Incomplete. The check reads every stored value first, and a vault that does not read refuses the write with `bots: secret-store-unreadable: <detail>` at exit 4 (`.skilled/bin/bots.cjs:1333-1336`).
- The subsection never names the `--bot` id refusal. An unsafe id prints `bots: bot-id-invalid: <id>` and exits 2 (`.skilled/bin/bots.cjs:1236-1238`, and again at `1268`).
- Line 1547, `bots: entry 1 in <path> (1 of 60 entries, <n> of 3600 bytes)`. Correct: `.skilled/bin/bots.cjs:1355`. No change needed.
- Line 1548, `bots: <path> (1 of 60 entries, <n> of 3600 bytes)`. Correct: `.skilled/bin/bots.cjs:1296`. No change needed.
- Lines 1558 to 1560, the three bounds `60`, `3,600` and `400`. Correct: `MEMORY_LIMITS` at `runtime/lib/memory.ts`, read as `limits.entries`, `limits.bytes` and `MEMORY_LIMITS.text` at `.skilled/bin/bots.cjs:1296` and `runtime/lib/memory.ts:276`. No change needed.
- Line 1562, `A fact is collapsed to one line before it is measured, so a run of whitespace counts once.` Correct: `collapseText` at `runtime/lib/memory.ts:103-105`. No change needed.
- Line 1562, `A fact over 400 characters prints bots: memory-entry-too-long: <n> and exits 2.` Correct: `.skilled/bin/bots.cjs:1244`. No change needed.
- Line 1569, `--list on a file that does not exist prints bots: no memory in <path> and exits 0. A line that does not parse is skipped and counted, and the header adds , 1 line skipped or , <n> lines skipped.` Correct: `.skilled/bin/bots.cjs:1292` and `.skilled/bin/bots.cjs:1295`. No change needed.
- Line 1572, `memory: false in a BOT.md keeps both files out of that bot's prompt, the shared one and the bot's own.` Correct: `if (resumeItem === null && definition.memory)` at `runtime/lib/runner.ts:1419`. No change needed.

#### 9.1 Memory To add

- The run field, as a fact. A memory line may carry a sixth field `run:<run-id>`, and the pattern is `/^run:([0-9A-Za-z][0-9A-Za-z._-]*)$/` (`runtime/lib/memory.ts:99`). A text whose last ` | ` part would read back as a run id is refused `memory-entry-invalid: text`, so a fact cannot forge one (`runtime/lib/memory.ts:256-260`).
- The `--json` read, with its document and its per-entry `runId` (`.skilled/bin/bots.cjs:100`, `1278`, `1279-1287`).
- The forget success line, `bots: entry <id> forgotten from <path> (<n> of 60 entries, <n> of 3600 bytes)` (`.skilled/bin/bots.cjs:1314`).
- The two refusals the subsection lacks: `bots: memory-entry-invalid: <field>` at exit 4 (`runtime/lib/memory.ts:278`, `.skilled/bin/bots.cjs:1351`) and `bots: actor-invalid: --as takes a name` at exit 2 (`runtime/lib/actor.ts:101`).
- The shared file's path, `<state-root>/memory/shared.md`, so a reader can find it (`runtime/lib/state-root.ts:166-168`).

---

## 9.2 Secrets

#### 9.2 Secrets Wrong today

- Line 1598, `A name is lowercase letters, digits and hyphens, at most 64 characters.` Incomplete. The grammar is `/^[a-z0-9][a-z0-9-]*$/`, so the first character must be a letter or a digit and a leading hyphen is refused (`runtime/lib/secrets.ts:50` `SECRET_NAME_PATTERN`, `runtime/lib/secrets.ts:52` `SECRET_NAME_MAX = 64`).
- Line 1587, the listing row `demo file <time> <time>`. The two timestamps are ISO 8601 instants, not times, and the row is `${entry.name} ${entry.backend} ${entry.createdAt} ${entry.updatedAt}` (`.skilled/bin/bots.cjs:2416`). The placeholders should read `<created>` and `<updated>`.
- Line 1603, `Moving a name from one store to the other removes the old value. When that removal fails, the set prints bots: secret set: <name> stored in <store>, the old <store> value was not removed, run bots secret forget <name> and set it again.` Incomplete. The warning goes to stderr and the set still exits 0, because the write succeeded (`.skilled/bin/bots.cjs:2437-2440`, warning built at `runtime/lib/secrets.ts:870`).
- The group never names `bots: secret-keychain-unavailable: no keychain program on this host`. It is the refusal a `--store keychain` set gives when the host has no keychain program, and it exits 2 (`runtime/lib/secrets.ts:170`, exit chosen by `SECRET_USAGE_REASONS` at `.skilled/bin/bots.cjs:232`).
- The group never names `bots: secret-store-unreadable: <detail>` on `bots secret list`. The list refuses at exit 4 when the index does not read (`.skilled/bin/bots.cjs:2405-2408`).
- The group never names `bots: secret-too-long: 65536 piped bytes hold no newline`, the refusal a piped value over the pipe bound gives before any newline arrives (`.skilled/bin/bots.cjs:230` `SECRET_PIPE_MAX_BYTES = 65_536`, `.skilled/bin/bots.cjs:2536`).
- The group never names `bots: secret-no-input: <name>`, the refusal an empty pipe gives (`.skilled/bin/bots.cjs:2540`).
- Line 1576, `A secret is one value stored under one name. A bot names one in secrets: and its run reads it from the environment as SKILLED_BOT_SECRET_<NAME>, the name upper-cased with each hyphen turned into an underscore.` Correct: the prefix constant and the upper-case transform are in `runtime/lib/secrets.ts`. No change needed.
- Line 1578, `bots secret set <name> reads the value from one piped line, or from a prompt with echo off when you run it at a terminal. It never reads the value from an argument`. Correct: `readSecretValue` at `.skilled/bin/bots.cjs:2520-2543`. No change needed.
- Line 1590, `The value never appears in any output: the set line names the name and the store, and the listing prints the name, the store, when it was created and when it last changed.` Correct: `.skilled/bin/bots.cjs:2441` and `2416`. No change needed.
- Line 1592, `--store picks where the value lives. keychain uses the host's OS keychain, file writes a 0600 file under the identity's secrets folder, and with no flag the keychain is used when the host has one and the file otherwise.` Correct: `kind = program === null ? 'file' : 'keychain'` at `runtime/lib/secrets.ts:829`, and the file backend writes at `0600` (`runtime/lib/secrets.ts:583-591`). No change needed.
- Line 1592, `A host with no keychain program refuses --store keychain with bots: --store keychain: no keychain program on this host and exits 2.` Correct: `.skilled/bin/bots.cjs:2425-2427`. No change needed.
- Line 1596, `bots secret list with nothing stored prints bots: no secrets stored and exits 0.` Correct: `.skilled/bin/bots.cjs:2411-2413`. No change needed.
- Line 1597, `bots secret forget <name> removes the name from the index and then from both stores. It prints bots: secret <name> forgotten, or bots: secret <name> was not held when the index never held it.` Correct: `.skilled/bin/bots.cjs:2456`. No change needed.
- Line 1599, `An empty value prints bots: secret-empty: <name> and exits 2. A value over 16,384 characters prints bots: secret-too-long: the value is longer than 16384 characters and exits 2.` Correct: `.skilled/bin/bots.cjs:2550-2553`, `SECRET_VALUE_MAX_CODE_POINTS = 16_384` at `runtime/lib/secrets.ts:59`. No change needed.
- Line 1600, the 1984-byte keychain line. Correct: `runtime/lib/secrets.ts:712`. No change needed.
- Line 1601, `A store that did not keep the value prints bots: secret-write-dropped: <detail> and exits 4, and the index is not told otherwise.` Correct: `runtime/lib/secrets.ts:174-176`, exit 4 at `.skilled/bin/bots.cjs:2436`. No change needed.
- Line 1602, the forget failure line. Correct: `.skilled/bin/bots.cjs:2451-2454`, exit 1. No change needed.

#### 9.2 Secrets To add

- The name grammar as a regex, so a reader can test a name: `/^[a-z0-9][a-z0-9-]*$/`, at most 64 characters (`runtime/lib/secrets.ts:50`, `52`).
- The three refusals the group lacks, each with its exit code: `bots: secret-keychain-unavailable: no keychain program on this host` at exit 2 (`runtime/lib/secrets.ts:170`), `bots: secret-store-unreadable: <detail>` at exit 4 (`.skilled/bin/bots.cjs:2405-2408`), `bots: secret-too-long: 65536 piped bytes hold no newline` at exit 2 (`.skilled/bin/bots.cjs:2536`), and `bots: secret-no-input: <name>` at exit 2 (`.skilled/bin/bots.cjs:2540`).
- The listing row's two timestamps are ISO 8601 instants (`.skilled/bin/bots.cjs:2416`).
- The store-move warning goes to stderr and the set still exits 0 (`.skilled/bin/bots.cjs:2437-2440`).

---

## 9.3 Skills

#### 9.3 Skills Wrong today

- Line 1634, `A confirmed draft is not installed for you. Move it into .skilled/skills/<name>/ yourself, so the folder name matches the name in its frontmatter.` Wrong. A confirm now installs the draft at `.skilled/skills/<name>/SKILL.md` (`runtime/lib/skill-proposal.ts:686-731` `installProposalDraft`). The usage line says so: `a confirm installs the draft as .skilled/skills/<name>/SKILL.md` (`.skilled/bin/bots.cjs:87-89`). The install writes the file at `0644` and makes the folder at `0755` (`runtime/lib/skill-proposal.ts:713-714`), then reads the body back through the loader so a body the loader would refuse never lands (`runtime/lib/skill-proposal.ts:726-727`).
- Lines 1626 and 1627, the example block:
  ```text
  bots: proposal for skill digest written at proposals/<run-id>
  bots: item <item-id> answered; skill-proposal review recorded
  ```
  Incomplete. A confirm prints a third line, `bots: skill <name> installed at <path>`, where the status is `installed` or `unchanged` (`.skilled/bin/bots.cjs:855`, statuses at `runtime/lib/skill-proposal.ts:678` and `700`). The first line's placeholder is `<name>`, not `digest`: `bots: proposal for skill ${result.value.name} written at proposals/${parsed.id}` (`.skilled/bin/bots.cjs:934`).
- Line 1616, `A name with no SKILL.md refuses the run skill-unknown, and a repeated name is refused by the checker as skills-duplicate.` Wrong for the checker. The checker prints `FAIL: definition.skills-duplicate: <detail>`, because every definition refusal is printed as `definition.<reason>` (`scripts/bot-check.cjs:283`, reason at `runtime/lib/definition.ts:317`).
- Line 1632, `The draft is a starting point, not a finished skill. Its description reads Proposed from run <run-id> of bot <bot-id>. Rewrite this line before the skill goes live., and its allowed-tools is ["Read"]. Rewrite both before you use it.` Incomplete. The draft also carries `version: 1.0.0.0` (`runtime/lib/skill-proposal.ts:142`) and five headings, `## WHEN TO USE`, `## SMART ROUTING`, `## HOW IT WORKS`, `## RULES` and `## REFERENCES` (`runtime/lib/skill-proposal.ts:146-171`).
- Lines 1636 to 1643, `The refusals on this path:` and its six bullets. Incomplete. The propose path also refuses `bots: run-id-invalid: <run-id>` (`runtime/lib/skill-proposal.ts:389`), `bots: skills-name-invalid: <name>` (`runtime/lib/skill-proposal.ts:399`), `bots: target-unreadable: <path> (<code>)` (`runtime/lib/skill-proposal.ts:403`), `bots: proposal-unwritten: <detail>` (`runtime/lib/skill-proposal.ts:462`) and the three read refusals `proposal-missing`, `proposal-unreadable: <code>` and `proposal-invalid: <field>` (`runtime/lib/skill-proposal.ts:226-246`).
- The same list never names the install refusals a confirm can give: `bots: proposal-draft-missing: <name>` (`runtime/lib/skill-proposal.ts:630`), `bots: skill-exists: <name>` (`runtime/lib/skill-proposal.ts:636`), `bots: skill-target-unsafe: <name> (<detail>)` (`runtime/lib/skill-proposal.ts:530-575`), `bots: proposal-stale: <name>` (`runtime/lib/skill-proposal.ts:706`), `bots: skill-unwritten: <detail>` (`runtime/lib/skill-proposal.ts:718`), `bots: item-unanswered: <item-id>` (`runtime/lib/skill-proposal.ts:703`), `bots: skill-too-large: <name> is <bytes> bytes, over 16384` (`runtime/lib/skills.ts:120-122`) and `bots: proposal-hidden-character: <code> at line <n>` (`runtime/lib/skill-proposal.ts:665`).
- Line 1607, `skills: names skill folders under .skilled/skills/ of the Skilled tree. Each named SKILL.md reaches the prompt whole, inside its own labelled block, and the block names the skill's folder so a relative path in the body resolves against it.` Correct: `runtime/lib/skills.ts:262-283`. No change needed.
- Lines 1613 and 1614, the two caps `16,384 bytes` and `20,480 bytes`. Correct: `SKILL_MAX_BYTES = 16_384` at `runtime/lib/skills.ts:29` and `SKILLS_TOTAL_MAX_BYTES = 20_480` at `runtime/lib/skills.ts:32`. No change needed.
- Line 1616, `A body over the first cap refuses the run skill-too-large, and a list that passes the second refuses it skills-over-budget, so in practice a bot carries one skill.` Correct: `runtime/lib/skills.ts:117` and `157-161`. No change needed.
- Line 1618, `bots skill propose <run-id> [--name <skill-name>] turns one finished run into a draft SKILL.md and raises one review item. --name defaults to the run's bot id.` Correct: `const name = input.name ?? record.identity.botId` at `runtime/lib/skill-proposal.ts:398`. No change needed.
- Line 1630, `The draft and the record of what it read land in the state root's proposals folder, never in a checkout, because unreviewed content must not land in the repository.` Correct: `proposalFolder` at `runtime/lib/skill-proposal.ts:96-98`. No change needed.
- Line 1630, `The item asks Propose skill <name>? and offers confirm and reject.` Correct: `runtime/lib/skill-proposal.ts:349-357`. No change needed.
- Line 1638, `bots: run-record-missing: <run-id> when no run record holds that id.` Correct: `runtime/lib/skill-proposal.ts:441-444`. No change needed.
- Line 1639, `bots: review-already-exists: <run-id> when the run already raised an item.` Correct: `runtime/lib/skill-proposal.ts:472-476`. No change needed.
- Line 1640, `bots: --name takes a skill name, then the usage text and exit 2`. Correct: `.skilled/bin/bots.cjs:586` and `304-308`. No change needed.
- Line 1641, `bots: proposal-secret: <name> when the draft would hold a stored secret.` Correct: `runtime/lib/skill-proposal.ts:459`. No change needed.
- Line 1642, `bots: proposal-hidden-character: <code> at line <n>`. Correct: `runtime/lib/skill-proposal.ts:462-465`. No change needed.
- Line 1643, `bots: proposal-stale: <name> when you answer an item whose target changed since the proposal read it. The item stays open.` Correct: `runtime/lib/skill-proposal.ts:497-501`. No change needed.

#### 9.3 Skills To add

- The install, as the headline fact. A confirm writes `.skilled/skills/<name>/SKILL.md` at `0644` in a folder made at `0755`, then reads the body back through the loader (`runtime/lib/skill-proposal.ts:713-714`, `726-727`). The printed line is `bots: skill <name> installed at <path>`, or `bots: skill <name> unchanged at <path>` when the bytes already match (`.skilled/bin/bots.cjs:855`, `runtime/lib/skill-proposal.ts:678`, `700`).
- The install's refusals by name, each with its cause: `proposal-draft-missing: <name>` (`runtime/lib/skill-proposal.ts:630`), `skill-exists: <name>` when the target existed when the proposal was written (`runtime/lib/skill-proposal.ts:636`), `skill-target-unsafe: <name> (<detail>)` when a link would carry the write out of the tree (`runtime/lib/skill-proposal.ts:530-575`), `proposal-stale: <name>` when the target changed since the read (`runtime/lib/skill-proposal.ts:706`), `skill-unwritten: <detail>` when the write failed (`runtime/lib/skill-proposal.ts:718`), `item-unanswered: <item-id>` (`runtime/lib/skill-proposal.ts:703`), `skill-too-large: <name> is <bytes> bytes, over 16384` (`runtime/lib/skills.ts:120-122`) and `proposal-hidden-character: <code> at line <n>` (`runtime/lib/skill-proposal.ts:665`).
- The propose refusals the list lacks: `run-id-invalid: <run-id>` (`runtime/lib/skill-proposal.ts:389`), `skills-name-invalid: <name>` (`runtime/lib/skill-proposal.ts:399`), `target-unreadable: <path> (<code>)` (`runtime/lib/skill-proposal.ts:403`), `proposal-unwritten: <detail>` (`runtime/lib/skill-proposal.ts:462`), `proposal-missing` (`runtime/lib/skill-proposal.ts:226`), `proposal-unreadable: <code>` (`runtime/lib/skill-proposal.ts:227`) and `proposal-invalid: <field>` (`runtime/lib/skill-proposal.ts:233-246`).
- The draft's full frontmatter and headings: `name`, `description`, `allowed-tools: ["Read"]`, `version: 1.0.0.0`, then `## WHEN TO USE`, `## SMART ROUTING`, `## HOW IT WORKS`, `## RULES` and `## REFERENCES` (`runtime/lib/skill-proposal.ts:138-171`).
- The checker's spelling of the duplicate refusal: `FAIL: definition.skills-duplicate: <detail>` (`scripts/bot-check.cjs:283`).

---

## 10. TROUBLESHOOTING

#### 10 Troubleshooting Wrong today

- Line 1653, `exit 3, and bots: <id> run <run-id> failed: recursion-guard (class hub)`. Wrong. The reason carries the layer the guard refused on, so the line reads `bots: <id> run <run-id> failed: recursion-guard-<layer> (class hub)`, where the layer is `lineage`, `stack`, `ancestry`, `env` or `lockfile` (`.skilled/skills/system-deep-loop/runtime/lib/deep-loop/executor-audit.ts:60-65`, reason built at `executor-audit.ts:327-329`). The bare `recursion-guard` is only the fallback when the failure log holds no row (`runtime/lib/dispatch.ts:894`). The line shape itself is `bots: ${id} run ${outcome.runId} failed: ${outcome.reason} (class ${outcome.class ?? 'none'})` at `.skilled/bin/bots.cjs:3083`.
- Line 1655, `bots: grant-scope-unsupported: stored approval rules are not supported, answer with --scope once or --scope deny`. Wrong on both the detail and the cause. The literal is `bots: grant-scope-unsupported: a conversation scope is not supported, answer with --scope once, deny or always` (`.skilled/bin/bots.cjs:340`). It is a parse refusal at exit 2 (`.skilled/bin/bots.cjs:304-308`). Only `conversation` is refused (`UNSUPPORTED_SCOPES` at `.skilled/bin/bots.cjs:275`), and `--scope always` is supported with `--expires` (`.skilled/bin/bots.cjs:277`, `344`). The third column's `bots answer <item-id> yes --scope once` is a valid fix but not the only one.
- Line 1662, `bots: <id> refused before dispatch (disabled)` with `bots disable <id> was run, or the definition says enabled: false`. Wrong on the second cause. The cause comes only from the run-layer `disabled` switch, read at `runtime/lib/runner.ts:1226-1229`. A definition with `enabled: false` holds the launchd job instead (`runtime/lib/installer.ts:1383`) and makes `bots enable <id>` refuse `bots: definition-disabled: <id>'s BOT.md says enabled: false` (`runtime/lib/installer.ts:1554-1556`).
- Line 1663, `bots: <id> refused before dispatch (routine-fatigued)` with `ten failed runs in a row switched the bot off`. Incomplete. Ten is the default, not the rule: `DEFAULT_FATIGUE_THRESHOLD = 10` at `runtime/lib/repo-config.ts:105`, and `fatigueThreshold` in `bots/config.json` replaces it (`runtime/lib/repo-config.ts:230-232`).
- Line 1658, `bots: <id> refused before dispatch (definition-unapproved)` with `no approval is recorded for the bot, so an unattended run has nothing to trust`. Incomplete. The detail names three fixes: `no approval is recorded for <id>; run bots enable <id>, reinstall its schedule, or run it by hand once` (`runtime/lib/approval.ts:133-135`).
- Line 1674, `bots: <id> refused before dispatch (posture-refused)` with `the executor cannot honor the sandbox class, or the class is not one of the three`. Incomplete. The detail is `<posture.reason>: <posture.detail>` (`runtime/lib/runner.ts:1354`), and the reason is one of `isolation-undeclared`, `executor-kind-unknown`, `executor-kind-native`, `executor-kind-not-allowed`, `sandbox-invalid`, `posture-unhonorable`, `decision-marker-unreadable` or `executor-config-invalid` (`runtime/lib/posture.ts:81`, `96-131`).
- Line 1689, `reclaim the kept tree with the worktree reaper that README.md describes`. Incomplete. The command is `.skilled/bin/worktree-reaper.sh --numbered` (`README.md:32`).
- Line 1696, `bots: channel-listening: held by pid <pid>`. Incomplete. The detail is `held by pid <pid>` or `lease contended`, so the second form reads `bots: channel-listening: lease contended` (`runtime/lib/channel.ts:717`, `733`, printed at `.skilled/bin/bots.cjs:1660`).
- Line 1697, `bots: channel-daemon-unreachable: <detail>` with `the local signal-cli daemon is not up at the fixed address the transport reads`. Incomplete. The detail is `Signal send failed at <base>: <message>` (`runtime/lib/channel-signal.ts:721`).
- Line 1654, `bots: child-write-refused` with `a verb that would start, queue, schedule or answer work was called from inside a bot run`. Incomplete. Most verbs append a suffix, so the line is longer than the first column shows: `bots: child-write-refused: setup runs no write inside a bot run` (`.skilled/bin/bots.cjs:1830`), `intake runs no write inside a bot run` (`1883`), `grants is refused inside a bot run` (`1899`), `workflow runs no write inside a bot run` (`1916`), `channel runs no write inside a bot run` (`2128`), `remember runs no write inside a bot run` (`3142`), `chat runs no write inside a bot run` (`3149`), `status runs no write inside a bot run` (`3155`) and `secret runs no write inside a bot run` (`3167`). The bare form is printed only for the verbs in `CHILD_REFUSED_VERBS` (`.skilled/bin/bots.cjs:3161`, list at `283`).
- Line 1656, `bots: <id> refused before dispatch (definition-missing)`. Correct: the line is `bots: <id> refused before dispatch (<cause>)<detail>` at `.skilled/bin/bots.cjs:3088`. No change needed.
- Line 1657, `definition-malformed`. Correct: `runtime/lib/definition.ts`. No change needed.
- Line 1659, `definition-drifted`, and its detail naming the file, the approval and its instant. Correct: `runtime/lib/approval.ts:143-144`. No change needed.
- Line 1660, `identity-unknown`. Correct: `runtime/lib/identity.ts`. No change needed.
- Line 1661, `run-folder-refused`, with the detail reading `skilled-tree-is-worktree` or `run-folder-not-ignored`. Correct: `runtime/lib/state-root.ts:856` and `864`. No change needed.
- Line 1664, `routine-completed`. Correct: `runtime/lib/runner.ts:1231-1233`. No change needed.
- Line 1665, `awaiting-decision-hold`, and the detail naming the item. Correct: `runtime/lib/runner.ts:1255-1261`. No change needed.
- Line 1666, `awaiting-resume-hold`, and the detail naming the item. Correct: `runtime/lib/runner.ts:1288-1295`. No change needed.
- Line 1667, `needs-you-unreadable`, and the detail naming the ids. Correct: `runtime/lib/runner.ts:1275-1282`. No change needed.
- Line 1668, `needs-you-unlistable`. Correct: `runtime/lib/runner.ts:1265-1272`. No change needed.
- Line 1669, `resume-item-invalid`. Correct: `runtime/lib/runner.ts:1236`. No change needed.
- Line 1670, `lease-held`, and the detail naming the pid. Correct: `runtime/lib/runner.ts:1322-1330`. No change needed.
- Line 1671, `paused`. Correct: `runtime/lib/runner.ts:165`. No change needed.
- Line 1672, `precheck-failed`, with the detail reading `exit <n>`, `killed by <signal>` or `timed out after 60000 ms; its process group was ended`. Correct: `runtime/lib/runner.ts:656-658`, `PRECHECK_TIMEOUT_MS = 60_000` at `runtime/lib/runner.ts:196`. No change needed.
- Line 1673, `precheck-silent`. Correct: `runtime/lib/runner.ts:167`. No change needed.
- Line 1675, `apps-unenforceable`. Correct: `runtime/lib/runner.ts:169`. No change needed.
- Line 1676, `apps-refused`, and the detail naming the reason. Correct: `runtime/lib/runner.ts:1373-1376`. No change needed.
- Line 1677, `body-secret`, and the detail naming the block and the secret. Correct: `runtime/lib/runner.ts:1438`. No change needed.
- Line 1678, `secret-unknown`, and the detail naming the command that stores it. Correct: `runtime/lib/secrets.ts:185`. No change needed.
- Line 1679, `secret-store-unreadable`. Correct: `runtime/lib/secrets.ts`. No change needed.
- Line 1680, `skill-unknown`. Correct: `runtime/lib/skills.ts:145`. No change needed.
- Line 1681, `skill-unreadable`, and the detail naming the name and the error code. Correct: `runtime/lib/skills.ts:147`. No change needed.
- Line 1682, `skill-too-large`, and the detail naming the byte count. Correct: `runtime/lib/skills.ts:120-122`. No change needed.
- Line 1683, `skills-over-budget`, and the detail naming the count it reached. Correct: `runtime/lib/skills.ts:157-161`. No change needed.
- Line 1684, `skill-changed`. Correct: `runtime/lib/skills.ts:172`. No change needed.
- Line 1685, `prompt-over-budget`. Correct: `runtime/lib/runner.ts:1565` and `1573`. No change needed.
- Line 1686, `read-only-unconfined`. Correct: `runtime/lib/runner.ts:1615-1620`. No change needed.
- Line 1687, `result-ledger-unbound`. Correct: `runtime/lib/runner.ts:1459`. No change needed.
- Line 1688, `worktree-refused`. Correct: `runtime/lib/runner.ts`. No change needed.
- Line 1690, `parked-worktree-missing`, and the detail saying the tree was not kept for its answer. Correct: `runtime/lib/runner.ts:908` and `920`. No change needed.
- Line 1691, `resume-posture-changed`, and the detail saying which way. Correct: `runtime/lib/runner.ts:914` and `917`. No change needed.
- Line 1692, `schedule-stale`, and the detail naming the reason. Correct: `runtime/lib/runner.ts:1216`. No change needed.
- Line 1693, `channel-roster-missing: add an owner first`. Correct: `runtime/lib/channel.ts`. No change needed.
- Line 1694, `channel-roster-owner: <name> is the owner`. Correct: `runtime/lib/channel.ts`. No change needed.
- Line 1695, `answer-not-approver: <name>`. Correct: `runtime/lib/answer.ts:368`. No change needed.
- Line 1698, `channel-unlinked: <channel>:<conversation>`. Correct: `runtime/lib/channel.ts`. No change needed.
- Line 1699, `channel-send-secret: the text holds a literal of <kind> <name>`. Correct: `runtime/lib/channel.ts`. No change needed.
- Line 1700, `secret-name-invalid: a whatsapp secret name is at most 48 characters`. Correct: `runtime/lib/channel-whatsapp.ts`. No change needed.

#### 10 Troubleshooting To add

- `bots: <id> refused before dispatch (cursor-unreadable)`. A bot that declares `cursor` reads its stored cursor before dispatch, and a file that does not read refuses the fire so the file is never replaced (`runtime/lib/runner.ts:1393-1396`). The detail is the errno code, `not json`, `not an object`, `schemaVersion <n>` or `no cursor value` (`runtime/lib/state-root.ts:606-622`).
- `bots: whatsapp-window-closed: WhatsApp window closed since <time>: the chat has not written in 24 hours`. A WhatsApp send outside the chat's window ends before any secret is read or any call is made (`runtime/lib/channel-whatsapp.ts:978-990`).
- The intake refusals: `bots: intake-listen-failed: <code>` (`runtime/lib/event-intake.ts:396`), `bots: intake-poll-failed` (`runtime/lib/event-intake.ts:677`), `bots: intake-poll-cursor-unreadable` (`runtime/lib/event-poll-clickup.ts:147-160`), `bots: intake-poll-team-invalid: --team takes a ClickUp team id of 1 to 20 digits` (`.skilled/bin/bots.cjs:621`, `runtime/lib/event-poll-clickup.ts:359`) and `bots: secret-empty: <name> holds no value` (`runtime/lib/event-intake.ts:318`, `670`).
- The intake's HTTP refusals, with their status codes: `intake-signature-invalid` 401, `intake-body-too-large` 413, `intake-body-invalid` 400, `intake-event-invalid` 400, `intake-enqueue-failed` 500, `intake-method-not-allowed` 405 and `intake-not-found` 404 (`runtime/lib/event-intake.ts:225-385`).
- The workflow checker's refusals, printed as `FAIL: workflow.<reason>: <message>`: `workflow.file-invalid`, `workflow.duplicate-id`, `workflow.step-bot-unknown`, `workflow.step-precheck-mismatch`, `workflow.needs-unknown`, `workflow.needs-cycle` and `workflow.event-source-unknown` (`runtime/lib/workflow.ts:40-48`, `scripts/bot-check.cjs:75-81`, `196`).
- `INFO: workflow: no bots/<workflow-id>.workflow.yaml file to check`, the line `bots workflow check` prints when the repository holds no workflow file (`.skilled/bin/bots.cjs:2953`).
- `bots: <reason>: <detail>` at exit 2, the line `bots workflow check` prints when the checker itself fails (`.skilled/bin/bots.cjs:2938-2945`).
- `bots: approved workflow <workflow-id> <digest>`, the line `bots workflow approve` prints (`.skilled/bin/bots.cjs:2987`).
- `bots: setup-needs-tty: nothing changed` at exit 4, the line `bots setup` and `bots setup --remove` print with no tty (`.skilled/bin/bots.cjs:2079`, `2088`, `2274`, `2280`, `SETUP_EXIT.needsTty = 4` at `runtime/lib/setup-steps.ts:88`).
- `bots: setup-record-malformed: <path>` at exit 4, the refusal a damaged `setup.json` gives (`runtime/lib/setup-steps.ts:150`).
- `bots: setup-busy: <lock-file>` at exit 4, the refusal a lock another setup still holds gives (`runtime/lib/setup-steps.ts:259`).
- `bots: setup-step-failed: <step>: <detail>` at exit 1 and `bots: setup-waiting: <step>: <detail>` at exit 5 (`.skilled/bin/bots.cjs:2098`, `2100`, `SETUP_EXIT` at `runtime/lib/setup-steps.ts:88`).
- Quarantined requests, printed as `<request-id> quarantined: <reason>` (`runtime/lib/request-drain.ts:207`). The reasons are `held-needs-you` (`runtime/lib/request-drain.ts:117`), `target-mismatch` (`120`), `claim-orphaned` (`125`), `malformed-request` (`runtime/lib/request-queue.ts:50`), `retry-bound` (`runtime/lib/request-queue.ts:47`), `result-event-unrecorded` (`runtime/lib/run-record.ts:43`), `decision-marker-empty` (`runtime/lib/runner.ts:1744`) and any refusal cause a run returns.
- The failed-read lines: `bots: read failed: <id> BOT.md: <reason>` (`.skilled/bin/bots.cjs:2631`, `2848`), `bots: read failed: routine state <id>` (`.skilled/bin/bots.cjs:2858`), `bots: read failed: the needs-you folder (<code>); open items may be hidden` (`.skilled/bin/bots.cjs:3242`) and `bots: read failed: item <id>` (`.skilled/bin/bots.cjs:3291`).

---

## 11.1 Can one bot start another?

#### 11.1 Can one bot start another Wrong today

- Line 1708, `No. Every verb that would start, queue, schedule or answer work is refused inside a run with bots: child-write-refused and exit 2, so a bot cannot start a second bot.` The answer holds, and the literal is incomplete in the same way as the table row at line 1654: most verbs append a suffix, so the line is `bots: child-write-refused: <verb> runs no write inside a bot run` for `setup`, `intake`, `workflow`, `channel`, `remember`, `chat`, `status` and `secret`, and `bots: child-write-refused: grants is refused inside a bot run` for `grants` (`.skilled/bin/bots.cjs:1830`, `1883`, `1899`, `1916`, `2128`, `3142`, `3149`, `3155`, `3167`). The bare form is printed only for `CHILD_REFUSED_VERBS` (`.skilled/bin/bots.cjs:3161`, list at `283`).
- Line 1708, `Chain them from your own script instead, the way Recipe 5 does: one bot writes a file, the next bot's precheck gates on that file, and one line of shell runs both. The chain runs exactly as often as you run the script.` Incomplete. A declared chain is now a second answer, and it is the drain's act, not the bot's. The guide's answer to the question stays no, and the paragraph must say why the new chain does not change it.

#### 11.1 Can one bot start another To add

- The declared chain, as the drain's act. `runtime/lib/chain.ts:13-14` states it: `This module starts and queues nothing: the drain is the only actor, and a bot run never reaches the queue.` The drain queues each ready step with source `chain` (`CHAIN_SOURCE = 'chain'` at `runtime/lib/chain.ts:31`, `source: CHAIN_SOURCE` at `runtime/lib/request-drain.ts:280`).
- The step cap is 8, the first step included (`CHAIN_STEP_CAP = 8` at `runtime/lib/chain.ts:28`).
- A chain run starts when the first step of a workflow completes, and its id is that run's id (`runtime/lib/chain.ts:8-9`).
- The chain runs only while the file's sha256 equals the digest an operator approved. No approval refuses `chain-unapproved`, and a changed file refuses `chain-hash-drift` (`runtime/lib/chain.ts:58`, `279-282`).
- `bots workflow approve <workflow-id>` writes the approval and prints `bots: approved workflow <workflow-id> <digest>` (`.skilled/bin/bots.cjs:2987`). It is refused inside a bot run with `bots: child-write-refused: workflow runs no write inside a bot run` (`.skilled/bin/bots.cjs:1916`).
- `bots workflow check` prints `PASS: workflow-chain: <file>: the drain follows <n> step(s) from <step> under the step cap of 8, once an operator approves the file's sha256` (`scripts/bot-check.cjs:212`).
- The two other `workflow-chain` lines a reader may meet: `INFO: workflow-chain: <file>: the drain starts no chain from it, because its first step <step> needs another step` (`scripts/bot-check.cjs:208`) and `INFO: workflow-chain: <file>: the drain follows 8 of its <n> steps from <step> and refuses the rest, because the step cap is 8` (`scripts/bot-check.cjs:210`).

---

## 11.2 to 11.7

#### 11.2 to 11.7 Wrong today

- Line 1712, `The run was refused bots: <id> refused before dispatch (definition-drifted), because bots/<id>/BOT.md or bots/config.json changed since the approval the bot's unattended runs rely on.` Correct: `runtime/lib/approval.ts:143-144`. No change needed.
- Line 1712, `A new approval clears it, and one is written by bots run <id> by hand, by bots enable <id> or by bots schedule install <id>.` Correct: `runtime/lib/installer.ts:1243`, `1488`, `1546`, `1558`. No change needed.
- Line 1716, `Exit 5 means the run parked on a question instead of finishing, and the line it printed names the item.` Correct: `EXIT_CODES.awaitingDecision` at `runtime/lib/runner.ts:409`, line at `.skilled/bin/bots.cjs:3084`. No change needed.
- Line 1720, `Each refusal names itself. bots: answer-not-approver: <name> means the roster does not name you, bots: item-expired: expired at <time> means the item lapsed, and bots: item-answered-differently: answered at <time> means the item already holds another text or another scope. bots: answer-secret: the answer holds a literal of <kind> <name> means your text holds a stored secret, so remove the value and answer again.` Correct: `runtime/lib/answer.ts:368`, `436`, `444`, `453`. Incomplete in one way, covered under To add.
- Line 1724, `Two reasons. A BOT.md with memory: false keeps both memory files out of that bot's prompt, so the fact stays on disk and never reaches a run. A resumed run re-sends the parked prompt exactly as it was, so a fact you store while a run waits on an answer reaches the next fresh run and not the resumed one.` Correct: `runtime/lib/runner.ts:1419` and `1420`. No change needed.
- Line 1728, `bots disable <id> stops every run of the bot and its installed schedule too, and the switch is read before the lease, so a disabled bot never starts. bots schedule uninstall <id> removes the launchd job and leaves the run folders and run records in place.` Correct: `runtime/lib/runner.ts:1226`, `runtime/lib/installer.ts:1703-1730`. Incomplete in one way, covered under To add.
- Line 1732, `A message from a linked chat queues one run request and stops there. Only the terminal transport drains its own chat runs, so a request from any other chat waits for bots drain or for the drain job that bots schedule install drain writes. Install that job and run bots enable drain once, and a new request wakes it within a minute.` Correct: `runtime/lib/channel-terminal.ts:382`, `DRAIN_THROTTLE_SECONDS = 60` at `runtime/lib/installer.ts:204`, `QueueDirectories` and `ThrottleInterval` at `runtime/lib/plist-render.ts:429-430`. No change needed.

#### 11.2 to 11.7 To add

- Two more answer refusals for 11.4: `bots: review-answer-invalid: <text>` when a review item's answer is not one of its options (`runtime/lib/answer.ts:185`, `228`, `258`) and `bots: item-unanswered: <item-id>` when a proposal is installed before its item holds an answer (`runtime/lib/skill-proposal.ts:703`).
- One more fact for 11.6: `bots schedule uninstall <id>` also removes the install record and the slot snapshot, not only the launchd job (`runtime/lib/installer.ts:1723-1724`).

---

## 11.8 What does setup change on my machine?

#### 11.8 What does setup change on my machine To add

- `bots/config.json`, the one file setup writes in the checkout (`CONFIG_FILE = 'bots/config.json'` at `runtime/lib/first-run-setup.ts:71`). The keys it proposes are `defaultIsolation: 'worktree'`, `skilledTree` when `.skilled` is a symlink or the checkout is a linked worktree, and `identity` when the repository has none (`runtime/lib/first-run-setup.ts:396-398`, `354-373`, `328-340`). A key the file already holds is kept and reported as `bots: kept <key> as <value>` (`runtime/lib/first-run-setup.ts:572`).
- `bots/<bot-id>/BOT.md`, from a gallery recipe or from `assets/bot-template.txt` when the tree ships no gallery (`runtime/lib/first-run-setup.ts:608-690`). The default recipe is `nightly-report` (`DEFAULT_RECIPE` at `runtime/lib/first-run-setup.ts:74`).
- `gitHookTrigger: true` in `bots/config.json`, written only when a bot has a git-hook trigger, and the step never installs the hook itself (`runtime/lib/first-run-setup.ts:807-850`).
- The state root at `0700` (`STATE_DIR_MODE = 0o700` at `runtime/lib/state-root.ts:49`), at `~/.local/state/system-skilled-bots` or `$XDG_STATE_HOME/system-skilled-bots` (`runtime/lib/state-root.ts:119-126`). Under it, one folder per identity holds `requests`, `leases`, `switches`, `needs-you`, `records`, `installs`, `receipts`, `routines`, `memory`, `secrets`, `proposals` and `conversations` (`runtime/lib/state-root.ts:135-155`).
- The setup record `setup.json` at `0600` under `setup.lock`, in the identity folder (`runtime/lib/state-root.ts:232-244`, `STATE_FILE_MODE = 0o600` at `runtime/lib/state-root.ts:52`, `runtime/lib/setup-steps.ts:8-10`). It holds secret names, never a value.
- The drain job, installed with `bots schedule install drain` and enabled with `bots enable drain` (`runtime/lib/first-run-setup.ts:744-745`).
- Cargo through brew when the screen build needs it and the host has none (`runtime/lib/first-run-setup.ts:886-925`), then the screen binary from `cargo build --release --locked --manifest-path <manifest>` (`runtime/lib/first-run-setup.ts:942`, `945-985`).
- One channel question each, `Set up <channel> now? yes, no or later [later]: `, for `telegram`, `slack`, `signal` and `whatsapp` (`runtime/lib/first-run-setup.ts:1024`, `CONFIGURED_CHANNELS` at `runtime/lib/channel.ts:274`).
- The step order a reader sees: `state`, `config`, `bot`, `checker`, `job:drain`, `commit-trigger`, `tool:cargo`, `screen`, then the four channels (`runtime/lib/first-run-setup.ts:1051-1063`).
- `bots setup --check` prints one row per step as `<id> <state>[: <detail>]` (`.skilled/bin/bots.cjs:2262-2266`), and exits 0 when every step settled, else 1 (`runtime/lib/setup-steps.ts:469-471`). Its `--json` document is `{version: 1, scope: 'first-run', steps: [{id, state, by, detail}], next: 'bots setup' | null}` (`runtime/lib/setup-steps.ts:449-461`, `FIRST_RUN_NEXT = 'bots setup'` at `runtime/lib/first-run-setup.ts:68`).
- What `bots setup --remove` leaves: the state root, with `bots: the state root stays at <state-root>; remove it by hand if you no longer need it` (`runtime/lib/first-run-setup.ts:1356`). A file that changed since setup wrote it, with `bots: kept <path>: it changed since setup wrote it` (`runtime/lib/first-run-setup.ts:1157`). A path outside the checkout, with `bots: kept <path>: it is not a file setup writes inside this checkout` (`runtime/lib/first-run-setup.ts:1162`). Each channel, with `bots: <channel> stays set up; bots channel setup <channel> --remove undoes it` (`runtime/lib/first-run-setup.ts:1249`). A declined cargo uninstall, with `bots: kept <formula>` (`runtime/lib/first-run-setup.ts:1344`). The provider accounts, which no command here can remove (`runtime/lib/channel-setup.ts:1182-1185`).
- What `bots setup --remove` prints: `bots: setup removed` (`.skilled/bin/bots.cjs:2287`), `bots: nothing to remove for this repository` when the record holds no first-run scope (`runtime/lib/first-run-setup.ts:1278`), or `bots: nothing changed` when the operator declines the plan (`runtime/lib/first-run-setup.ts:1285`).
- `bots channel setup <channel> --remove` prints `bots: <channel> removed` (`.skilled/bin/bots.cjs:2096`).
- The bootstrap stage lines a first run prints: `bots: setup installs the runtime dependencies in <tree>`, `bots: <tree> is outside this repository, because .skilled links to it` and `bots: npm runs each package's install scripts while it installs` (`scripts/setup-bootstrap.cjs:264-266`).
