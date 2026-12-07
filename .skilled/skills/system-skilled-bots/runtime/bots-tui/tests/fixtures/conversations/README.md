---
title: "bots-tui tests/fixtures/conversations: seeded chat transcripts"
description: "Realistic chat transcripts in the bots chat --transcript --json shape, for frame tests, screenshot shots and the playbook's seeded conversations."
trigger_phrases:
  - "bots-tui conversation fixtures"
  - "seeded chat transcripts for the terminal screen"
version: 1.0.1.0
---
# bots-tui tests/fixtures/conversations: seeded chat transcripts

---

## 1. OVERVIEW

This folder holds whole conversations, each one document in the shape `bots chat <bot> --transcript --json` prints: `version`, `conversationId` and a `messages` array whose entries carry `schemaVersion`, `id`, `conversationId`, `botId`, `role`, `text`, `at`, `runId` and `by`. Every file names the bot `pb-chat`, the throwaway bot the manual testing playbook builds, and human and bot turns alternate.

The payloads in `../payloads/` are short and each proves one state. These files are long and realistic, so a frame shows wrapping, scrolling, every markdown block kind, code in several languages, wide characters and the odd turns a real conversation holds.

The `conversations` test target (`tests/conversations.rs`) reads all six and draws each on the chat tab. A reader opens a file by name, so a file added here changes no test until a test names it.

---

## 2. FILES

| File | What it holds | Suggested readers |
|---|---|---|
| `markdown-every-block.json` | 6 messages. The bot replies use headings at three levels, bold, italic, inline code, a link, nested bullets, a numbered list, a task list, a blockquote, a table, a rule and a fenced block | a `tests/chat/` frame test for the markdown renderer, a screenshot shot of a markdown reply |
| `code-languages.json` | 12 messages. Fenced blocks tagged `rust`, `python`, `typescript`, `bash`, `json`, `yaml` and `diff`, one untagged block and one line over 120 characters | a highlight frame test per tag, the `Alt+H` toggle test, a screenshot shot of code |
| `long-wrapped.json` | 40 messages. Twelve bot replies are single paragraphs over 400 characters, six human lines run over 200 characters | the scroll and `Jump to bottom` tests, a narrow-width wrap test, the phone-size shots |
| `cjk-and-emoji.json` | 8 messages. Japanese, Chinese, Korean and Arabic text, a ZWJ family emoji, a flag, a skin tone, keycaps, a combining accent, a long CJK line with no space and a code block with CJK comments | a wide-character width test, a selection test over wide cells, a screenshot shot |
| `failed-turn.json` | 12 messages. A failed reply `failed: executor exited 1`, the same line sent again and answered, a parked `needs you:` reply and a reply holding `[redacted: deploy-token]` | the failed, parked and redacted frame tests on a long transcript, the Chat fields panel test |
| `empty-reply.json` | 6 messages. One reply with empty text and one holding only blank lines and spaces | an empty-reply frame test, which pins what a bare bullet draws |

---

## 3. SEEDING ONE INTO A STATE ROOT

The bots runtime stores a conversation as one JSON message per line in `<stateRoot>/<identity>/conversations/<conversationId>.jsonl`. A playbook scenario seeds a fixture into its throwaway world with:

```bash
CONV="$W/state/local%2Fbots-playbook/conversations"; mkdir -p "$CONV"
node -e 'const t=JSON.parse(require("fs").readFileSync(process.argv[1]));for(const m of t.messages)console.log(JSON.stringify(m))' \
  .skilled/skills/system-skilled-bots/runtime/bots-tui/tests/fixtures/conversations/long-wrapped.json > "$CONV/pb-chat.jsonl"
```

`bots chat pb-chat --transcript --json` then prints the fixture back, and `bots-ui` draws it on the Chat tab.
