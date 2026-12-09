---
title: "bots-tui tests/common: the shared test helpers"
description: "The fixture builder and the frame loader that the crate integration tests share."
trigger_phrases:
  - "bots-tui shared test helpers"
  - "integration test fixture and frame loader"
version: 1.0.1.0
---

# bots-tui tests/common: the shared test helpers

---

## 1. OVERVIEW

`tests/common` holds the helpers every integration test in the crate reaches for. `fixture.rs` builds a throwaway folder and the `Program` that runs the fake bots CLI inside it. `frames.rs` reads one frame out of a design document and pads it to the width the frame declares.

A target uses the folder by declaring `mod common` at its own root. `answer_flow.rs`, `chat.rs`, `cli_client.rs`, `conversations.rs`, `end_to_end.rs`, `gallery.rs`, `golden.rs` and `panes.rs` each do that, then call `common::fixture::fixture` or `common::frames::load_frame`. The module roots that own a subfolder reach the same helpers through `super::common`, as `answer_flow/support.rs` and `chat/support.rs` do.

---

## 2. FILES

| File | Role | Public items |
|---|---|---|
| `mod.rs` | Declares the helper modules and allows the helpers a given target does not call. | `pub mod fixture`, `pub mod frames` and the crate-level `#![allow(dead_code)]` |
| `fixture.rs` | Builds one test's fixture folder, its call log and the program that writes the log. | `FIXTURE`, `Fixture` with its `dir`, `log` and `program` fields, `fixture()` and `Fixture::logged()` |
| `frames.rs` | Loads one frame out of a design document by heading and size, padded to the declared width. | `load_frame()` and `load_frame_in()` |

`mod.rs` carries `#![allow(dead_code)]` because each test binary uses only some of the helpers, so a helper that no target calls in that binary must not fail the build.

`fixture()` names the folder after the process id and the test name, removes any folder a rerun left behind, then creates it again. A private guard field removes the folder when the `Fixture` drops, so a run leaves no folder behind, and a test can still move `program` out and keep the folder to the end of the test. The `Program` it returns runs `bash` with `FIXTURE` as its first argument, followed by `--fixture-log` and the log path, then `--fixture-scenario` and the scenario name. `FIXTURE` is `CARGO_MANIFEST_DIR` plus `/tests/fixtures/bots`, so the fake CLI is the one the crate ships. A read gets ten seconds and an answer gets thirty.

`Fixture::logged()` reads the log back as one string per line and returns an empty vector before the first call.

---

## 3. HOW A FRAME IS LOADED

`load_frame(heading, size)` is the common case. It calls `load_frame_in("mockups.md", heading, size)`, so a test that compares against the main mockups document names only the heading and the size. `chat/support.rs` calls `load_frame_in` directly with `chat-mockups.md`.

`load_frame_in` joins the document name onto `DESIGN`, which is `CARGO_MANIFEST_DIR` plus `/design/`. It splits `size` on the `x` in `parse_size`, so `80x24` becomes 80 columns and 24 rows.

`frame_lines` finds the frame inside the document. It looks for the line `### <heading>`, stops at the next `### ` line, then looks for `**<size>**` inside that section. The frame is the body of the first `text` fence after that size line, up to the closing fence. A missing heading, size line or fence panics with the document, the heading and the size in the message.

The loader then asserts the block holds exactly the declared row count. Each line is measured with `UnicodeWidthStr::width`, asserted to fit inside the column count and padded on the right with spaces to exactly that count. A caller can compare a drawn line against a frame line without trimming either side.

---

## 4. VALIDATION

The folder is not a test target of its own. Cargo collects a target from each `.rs` file directly under `tests/`, and `common/` is a folder, so its helpers run inside the targets that declare `mod common`.

Run from the repository root:

```bash
cargo test --locked --manifest-path .skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml
```

Expected result: every target prints a `test result: ok` line and cargo exits 0.

---

## 5. RELATED

- [`../README.md`](../README.md) the crate integration tests
- [`../fixtures/README.md`](../fixtures/README.md) the fake bots CLI
- [`../../design/README.md`](../../design/README.md) the frame fixtures `frames.rs` reads
