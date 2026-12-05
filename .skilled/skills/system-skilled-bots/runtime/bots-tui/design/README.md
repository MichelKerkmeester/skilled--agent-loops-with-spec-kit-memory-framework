---
title: "Design: the frame fixtures the tests read"
description: "The two approved screen design copies the crate's frame tests load, and the source each one comes from."
trigger_phrases:
  - "bots ui design fixtures"
  - "frame test mockups"
version: 1.0.0.0
---

# Design: the frame fixtures the tests read

---

## 1. OVERVIEW

`design/` holds the two approved screen designs the crate's frame tests read, and the script that writes them. Each file is a copy of a design document the packet owns, and the tests treat every frame in it as a contract. The look the frames draw is described in [`../README.md`](../README.md).

Current state:

- `mockups.md` and `chat-mockups.md` are the only documents a test loads, and no test reads another document.
- Each file is a byte copy of its source, and CI fails on any difference between the two.
- The folder holds no subfolder.

---

## 2. HOW A FRAME IS READ

`tests/common/frames.rs` loads a frame from `mockups.md` and `tests/chat/support.rs` loads one from `chat-mockups.md`, both through `load_frame_in`. The helper finds the frame by its heading, matching a line that reads exactly `### <heading>` and stopping at the next `### ` line, then finds the size line `**<cols>x<rows>**` and reads the `text` fence under it. It then checks the frame by its size: the block must hold exactly `rows` lines and no line may be wider than `cols` cells, and every line comes back padded to `cols` so a drawn row compares without trimming.

---

## 3. WHERE A FRAME COMES FROM

The frames come from the crate's own tests. [`write-frames.sh`](write-frames.sh) runs the frame comparisons with `BOTS_FRAMES_WRITE=1`, which rewrites both documents from the cells the screen draws, and then copies each document over its source. CI diffs each fixture against its source and fails on any difference, so the two move together.

| Fixture | Source |
|---|---|
| `mockups.md` | [The terminal screen design](../../../../specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design/mockups.md) |
| `chat-mockups.md` | [The chat pane design](../../../../specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design/mockups.md) |

---

## 4. FILES

| File | What it holds |
|---|---|
| `mockups.md` | One frame per screen state at 80x24 and 120x40, and the too-small screen at 30x7, in the document the screen's frame tests read. |
| `chat-mockups.md` | The Chat tab's thirteen states at 80x24 and 120x40, the copy the chat frame tests read. |

---

## 5. RELATED

- [`../README.md`](../README.md) covers the crate, its build, its keys, the screen's look and its validation.
- [`terminal-screen.md`](../../../skills/system-skilled-bots/skilled-bot-status/references/terminal-screen.md) describes the rest of the screen: the frame grammar, the key map, the glyph table, the component inventory, the architecture and the payload contracts.
