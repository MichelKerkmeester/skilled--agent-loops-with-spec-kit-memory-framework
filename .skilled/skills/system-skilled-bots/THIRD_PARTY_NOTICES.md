# Third-Party Notices

## 1. OVERVIEW

This file lists the third-party sources the `system-skilled-bots` skill adapts, with the path each one came from, the licence it carries and what changed on the way in. Each later section names one source, and a section that lifts nothing says so. The full licence text is copied verbatim where a source first appears, and a later section that shares a licence points back to that copy.

## Activity and actor

`runtime/lib/activity.ts` takes its group list from OpenBot, by CopilotKit, at `app/src/lib/bot-lifecycle/activity-groups.ts`.

What was lifted is the seven activity group ids (`needs_you`, `working`, `scheduled`, `done`, `stopped`, `failed`, `recurring`), their titles, their top-to-bottom order and the rule that a group with no rows is left out.

What changed: the ids, the titles and the order are kept as OpenBot has them, and the grouping of this runtime's own run rows, items, leases, requests and schedules is written fresh for this runtime.

The licence is MIT. The full text follows, copied verbatim from the source project's `LICENSE` file.

```text
MIT License

Copyright (c) 2026 CopilotKit

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## 008-vault

`runtime/lib/secret-matcher.ts` lifts the one-pass multi-value matcher from Rakazo, by the Rakazo contributors, at `packages/core/src/messages/secret-matcher.ts`. `runtime/tests/secret-matcher.vitest.ts` lifts two cases and two helpers from `packages/core/src/messages/secret-matcher.test.ts` in the same project.

What was lifted is `createSecretMatcher`, `createIndexedMatcher`, the per-value scanning fallback and their state and cost bounds, unchanged in logic.

What changed: a file header was added, comment sentences that held a semicolon were reworded and the test file drops the two source cases that depend on modules this runtime does not have. The runtime calls the matcher behind its existing secret-literal check, so many stored values cost one pass over a text.

The licence is Apache-2.0 (Apache License, Version 2.0), Copyright 2026 Rakazo contributors. The full text follows, copied verbatim from the source project's `LICENSE` file.

```text
Apache License
Version 2.0, January 2004
http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

"License" shall mean the terms and conditions for use, reproduction, and
distribution as defined by Sections 1 through 9 of this document.

"Licensor" shall mean the copyright owner or entity authorized by the
copyright owner that is granting the License.

"Legal Entity" shall mean the union of the acting entity and all other
entities that control, are controlled by, or are under common control with
that entity. For the purposes of this definition, "control" means (i) the
power, direct or indirect, to cause the direction or management of such
entity, whether by contract or otherwise, or (ii) ownership of fifty percent
(50%) or more of the outstanding shares, or (iii) beneficial ownership of
such entity.

"You" (or "Your") shall mean an individual or Legal Entity exercising
permissions granted by this License.

"Source" form shall mean the preferred form for making modifications,
including but not limited to software source code, documentation source, and
configuration files.

"Object" form shall mean any form resulting from mechanical transformation or
translation of a Source form, including but not limited to compiled object
code, generated documentation, and conversions to other media types.

"Work" shall mean the work of authorship, whether in Source or Object form,
made available under the License, as indicated by a copyright notice that is
included in or attached to the work (an example is provided in the Appendix
below).

"Derivative Works" shall mean any work, whether in Source or Object form,
that is based on (or derived from) the Work and for which the editorial
revisions, annotations, elaborations, or other modifications represent, as a
whole, an original work of authorship. For the purposes of this License,
Derivative Works shall not include works that remain separable from, or
merely link (or bind by name) to the interfaces of, the Work and Derivative
Works thereof.

"Contribution" shall mean any work of authorship, including the original
version of the Work and any modifications or additions to that Work or
Derivative Works thereof, that is intentionally submitted to Licensor for
inclusion in the Work by the copyright owner or by an individual or Legal
Entity authorized to submit on behalf of the copyright owner. For the
purposes of this definition, "submitted" means any form of electronic,
verbal, or written communication sent to the Licensor or its representatives,
including but not limited to communication on electronic mailing lists,
source code control systems, and issue tracking systems that are managed by,
or on behalf of, the Licensor for the purpose of discussing and improving
the Work, but excluding communication that is conspicuously marked or
otherwise designated in writing by the copyright owner as "Not a Contribution."

"Contributor" shall mean Licensor and any individual or Legal Entity on
behalf of whom a Contribution has been received by Licensor and subsequently
incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of this
License, each Contributor hereby grants to You a perpetual, worldwide,
non-exclusive, no-charge, royalty-free, irrevocable copyright license to
reproduce, prepare Derivative Works of, publicly display, publicly perform,
sublicense, and distribute the Work and such Derivative Works in Source or
Object form.

3. Grant of Patent License. Subject to the terms and conditions of this
License, each Contributor hereby grants to You a perpetual, worldwide,
non-exclusive, no-charge, royalty-free, irrevocable (except as stated in
this section) patent license to make, have made, use, offer to sell, sell,
import, and otherwise transfer the Work, where such license applies only to
those patent claims licensable by such Contributor that are necessarily
infringed by their Contribution(s) alone or by combination of their
Contribution(s) with the Work to which such Contribution(s) was submitted.
If You institute patent litigation against any entity (including a
cross-claim or counterclaim in a lawsuit) alleging that the Work or a
Contribution incorporated within the Work constitutes direct or contributory
patent infringement, then any patent licenses granted to You under this
License for that Work shall terminate as of the date such litigation is
filed.

4. Redistribution. You may reproduce and distribute copies of the Work or
Derivative Works thereof in any medium, with or without modifications, and
in Source or Object form, provided that You meet the following conditions:

(a) You must give any other recipients of the Work or Derivative Works a
copy of this License; and

(b) You must cause any modified files to carry prominent notices stating
that You changed the files; and

(c) You must retain, in the Source form of any Derivative Works that You
distribute, all copyright, patent, trademark, and attribution notices from
the Source form of the Work, excluding those notices that do not pertain to
any part of the Derivative Works; and

(d) If the Work includes a "NOTICE" text file as part of its distribution,
then any Derivative Works that You distribute must include a readable copy
of the attribution notices contained within such NOTICE file, excluding
those notices that do not pertain to any part of the Derivative Works, in at
least one of the following places: within a NOTICE text file distributed as
part of the Derivative Works; within the Source form or documentation, if
provided along with the Derivative Works; or, within a display generated by
the Derivative Works, if and wherever such third-party notices normally
appear. The contents of the NOTICE file are for informational purposes only
and do not modify the License. You may add Your own attribution notices
within Derivative Works that You distribute, alongside or as an addendum to
the NOTICE text from the Work, provided that such additional attribution
notices cannot be construed as modifying the License.

You may add Your own copyright statement to Your modifications and may
provide additional or different license terms and conditions for use,
reproduction, or distribution of Your modifications, or for any such
Derivative Works as a whole, provided Your use, reproduction, and
distribution of the Work otherwise complies with the conditions stated in
this License.

5. Submission of Contributions. Unless You explicitly state otherwise, any
Contribution intentionally submitted for inclusion in the Work by You to the
Licensor shall be under the terms and conditions of this License, without
any additional terms or conditions. Notwithstanding the above, nothing
herein shall supersede or modify the terms of any separate license agreement
you may have executed with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
names, trademarks, service marks, or product names of the Licensor, except
as required for reasonable and customary use in describing the origin of the
Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or agreed to
in writing, Licensor provides the Work (and each Contributor provides its
Contributions) on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
KIND, either express or implied, including, without limitation, any
warranties or conditions of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or
FITNESS FOR A PARTICULAR PURPOSE. You are solely responsible for determining
the appropriateness of using or redistributing the Work and assume any risks
associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory, whether
in tort (including negligence), contract, or otherwise, unless required by
applicable law (such as deliberate and grossly negligent acts) or agreed to
in writing, shall any Contributor be liable to You for damages, including
any direct, indirect, special, incidental, or consequential damages of any
character arising as a result of this License or out of the use or inability
to use the Work (including but not limited to damages for loss of goodwill,
work stoppage, computer failure or malfunction, or any and all other
commercial damages or losses), even if such Contributor has been advised of
the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing the
Work or Derivative Works thereof, You may choose to offer, and charge a fee
for, acceptance of support, warranty, indemnity, or other liability
obligations and/or rights consistent with this License. However, in
accepting such obligations, You may act only on Your own behalf and on Your
sole responsibility, not on behalf of any other Contributor, and only if
You agree to indemnify, defend, and hold each Contributor harmless for any
liability incurred by, or claims asserted against, such Contributor by
reason of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

Copyright 2026 Rakazo contributors

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

## 010-conversations

`.skilled/bin/bots.cjs` follows the terminal loop of turnstone, by Patrick Buckley, at `turnstone/turnstone/cli.py`, for the `bots chat` loop.

What was followed is the shape of that loop: readline with a history of 1,000 lines, a completer over a fixed list of slash commands that treats the whole line as its input, each line classified before it is dispatched, `/exit` and `/quit` in any case, a prompt that carries the active name in brackets and an end of input on end of file or on an interrupt at an empty prompt.

Statement of changes: the loop is written fresh in JavaScript on Node's `readline` module, and no turnstone code is copied. It sends each typed line as one chat message to a bot run rather than to a model session, completes `@<bot-id>` beside the slash commands, prints each reply on stdout and every status line on stderr and reads a bracketed paste as one draft. The bracketed paste handling follows a reference under another licence by design only, so nothing from that reference is copied either.

The licence is Apache-2.0 (Apache License, Version 2.0), Copyright 2025-2026 Patrick Buckley. The full licence text is the copy in the 008-vault section above, and it applies to this section unchanged. The project's `NOTICE` file reads, verbatim:

```text
Turnstone
Copyright 2025-2026 Patrick Buckley

Licensed under the Apache License, Version 2.0; see the LICENSE file.

Third-party software bundled with this distribution is listed in the
THIRD-PARTY-NOTICES file; each component remains under its own license.
```

## 011-messaging-channels

The messaging channels lift no third-party code. The adapter contract, the link and roster, the approval index, the send queue and the five transports (terminal, Telegram, Slack, Signal and WhatsApp) under `runtime/lib/channel*.ts`, and their tests, were written fresh for this runtime from design notes written in its own words. So this section names no source file, no licence and no copyright line.

## 020-terminal-ux-build: desktop notification

`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/notify_osc.rs` lifts the OSC 9 notification writer from OpenAI Codex, at `codex-rs/tui/src/notifications/osc.rs`, read at commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`. No line of `codex-rs/tui/src/terminal_capabilities.rs` was copied.

What was lifted is the `OscBackend` and `PostNotification` pair: the body that turns control characters into spaces, the cut at the terminal's body limit with an ellipsis on a character boundary, the OSC 9 sequence and the choice to wrap it for tmux, with four of the source's tests.

What changed: a licence header, the NOTICE lines and a statement of changes were added at the top of the file, with the crate's section banners. `ratatui::crossterm::execute` became `crossterm::execute`. The capabilities the source read from `terminal_capabilities.rs` are written fresh in the file as a `TERM_PROGRAM` allow-list with a tmux check and a check that stdout is a terminal, and the tmux wrap is written fresh beside them. The OSC 777 form and its title were dropped, so only OSC 9 is posted. `notify` writes to the writer it is given rather than to stdout. A `passes_through_tmux` accessor was added, so the caller can ring the plain bell after a sequence wrapped for tmux. The tests use the standard `assert_eq!` in place of `pretty_assertions`, the OSC 777 snapshot test was dropped with that form, and the Ghostty test keeps only its OSC 9 case. Two tests of the crate's own were added to the file: one for which terminals get a sequence, and one that the manifest's licence field names this file's licence.

The licence is Apache-2.0 (Apache License, Version 2.0), Copyright 2025 OpenAI. The full licence text is the copy in the 008-vault section above, and it applies to this section unchanged. The project's `NOTICE` file reads, verbatim:

```text
OpenAI Codex
Copyright 2025 OpenAI

This project includes code derived from [Ratatui](https://github.com/ratatui/ratatui), licensed under the MIT license.
Copyright (c) 2016-2022 Florian Dehau
Copyright (c) 2023-2025 The Ratatui Developers
```

## 020-terminal-ux-build: paste burst

`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/paste_burst.rs` lifts the paste-burst detector from OpenAI Codex, at `codex-rs/tui/src/bottom_pane/paste_burst.rs`, read at commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`.

What was lifted is the whole file: the `PasteBurst` state machine with its thresholds, the `CharDecision`, `RetroGrab` and `FlushResult` types, `retro_start_index`, the doc comments and the five tests. It imports only `std`.

What changed: a licence header, the NOTICE lines and a statement of changes were added at the top of the file, with the crate's section banners. The `if let ... &&` chain in `on_plain_char` became a nested `if`, because the crate builds on the 2021 edition. Every `pub(crate)` and `pub(super)` item became `pub`, except the test-only `recommended_active_flush_delay`, so the module is public to the crate's callers. The tests use the standard `assert_eq!` in place of `pretty_assertions`, and one of their asserts is wrapped as the crate's rustfmt lays it out. The code that feeds the detector, in `src/app.rs`, was written fresh for this crate.

The licence is Apache-2.0 (Apache License, Version 2.0), Copyright 2025 OpenAI. The full licence text is the copy in the 008-vault section above, and it applies to this section unchanged. The project's `NOTICE` file reads, verbatim:

```text
OpenAI Codex
Copyright 2025 OpenAI

This project includes code derived from [Ratatui](https://github.com/ratatui/ratatui), licensed under the MIT license.
Copyright (c) 2016-2022 Florian Dehau
Copyright (c) 2023-2025 The Ratatui Developers
```

## 020-terminal-ux-build: external editor

`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/external_editor.rs` lifts the external-editor helper from OpenAI Codex, at `codex-rs/tui/src/external_editor.rs`, read at commit `7fbe0a8018eb3ea4db1cefa7cd37005c83b24bbc`.

What was lifted is the editor resolve and run: the `EditorError` cases, `resolve_editor_command` with `VISUAL` read before `EDITOR`, and `run_editor`, which writes the seed to a `.md` file, runs the command with its arguments and the file, and reads the file back after a successful exit, with three of the source's tests.

What changed: a licence header, the NOTICE lines and a statement of changes were added at the top of the file, with the crate's section banners. The source's `tokio`, `tempfile`, `thiserror`, `color_eyre`, `shlex`, `which`, `dunce`, `dirs` and `codex_protocol` uses were replaced, so the file imports only `std` and `libc` and the crate's manifest is unchanged. `tokio::process::Command` became `std::process::Command`, run and waited for on the calling thread. `tempfile::Builder` became a file made with `create_new` and mode `0600` in the system temporary folder, named `bots-ui-draft-<pid>-<n>.md` and removed on every return path, and a sweep was added that removes the drafts a crashed screen left. `shlex::split` became an in-file split on whitespace that keeps single-quoted and double-quoted parts whole. The Windows branches, `which::which`, the sandbox-policy editor directory and its `codex_protocol` types were dropped. `color_eyre`'s `Report` and `Result` became the error enum and `std::result::Result`, and `thiserror::Error` became a hand-written `Display` and `Error`. An empty `VISUAL` counts as unset. The tests use the standard `assert_eq!`, a static mutex and a scratch folder in place of `pretty_assertions`, `serial_test` and `tempfile`, and four tests of the crate's own were added. The code that suspends the screen around the editor, in `src/app.rs`, `src/terminal.rs` and `src/event.rs`, was written fresh for this crate.

The licence is Apache-2.0 (Apache License, Version 2.0), Copyright 2025 OpenAI. The full licence text is the copy in the 008-vault section above, and it applies to this section unchanged. The project's `NOTICE` file reads, verbatim:

```text
OpenAI Codex
Copyright 2025 OpenAI

This project includes code derived from [Ratatui](https://github.com/ratatui/ratatui), licensed under the MIT license.
Copyright (c) 2016-2022 Florian Dehau
Copyright (c) 2023-2025 The Ratatui Developers
```

## Terminal input parser

`.skilled/skills/system-skilled-bots/runtime/bots-tui/src/input/parse.rs` lifts the byte parser from crossterm, by Timon and the crossterm contributors, at `src/event/sys/unix/parse.rs` of crossterm 0.29.0 as published on crates.io. The loop in `src/input/mod.rs` that feeds it one byte at a time follows the `Parser` of `src/event/source/unix/mio.rs` in the same release.

What was lifted is `parse_event` and every function it calls, from the escape and control bytes through the CSI keys, the kitty keyboard protocol, the three mouse encodings, bracketed paste and UTF-8, with the source's tests.

What changed: a licence header, a statement of changes and the crate's section banners were added. The imports name `crossterm::event`, the internal event type is declared in the file, the raw-mode check reads crossterm's public `is_raw_mode_enabled` and the `bracketed-paste` feature gates were dropped. The parse error is built with `io::Error::other`, the file is laid out by the crate's rustfmt, and two comments drop the upstream issue number they cited. One behaviour changed: a `CSI ?` sequence ends at its final byte, where the source held every one but `u` and `c` open and lost the keys after it. The reader that feeds the parser, the mode-2031 report matcher ahead of it, the resize pipe and the short wait after a read that ends on a lone escape byte were written fresh for this crate.

The licence is MIT. The full text follows, copied verbatim from the source project's `LICENSE` file.

```text
MIT License

Copyright (c) 2019 Timon

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Orca

`.skilled/skills/system-skilled-bots/runtime/bots-tui` takes its look from Orca, by Lovecast Inc., read at pin `5c723d9c7a6fa450a5903b1e208f5f2cf89199fe`. The file names below are names in that project.

What was lifted is the following, each item with its path in the Orca source:

- three hue values of its phone palette, `#ea580c` for a question, `#e40014` for a failure as Orca has them and `#be8104` for work in progress, which is Orca's `#ca8a04` darkened by about 6 percent, from `mobile/src/theme/mobile-theme.ts` lines 165, 169 and 173
- the status shapes, a dashed ring, a ring with its right half filled, a dot, a check and a slashed circle, from `src/renderer/src/components/bots/items/BotItemStatusIcon.tsx` lines 1 to 4
- the initial tile colour `#b3dbf4`, from `src/shared/bots/bot-avatar-color.ts` line 6
- the active tab's foreground line, from `docs/reference/plugin-theme-tokens.md` line 56
- the words `N need you` and, for a single row, `1 needs you` from `src/shared/bots/bot-row-line.ts` lines 214 to 218, plus `N working` from line 220
- the group heading with its count, from `src/renderer/src/components/bots/ActivitySection.tsx` lines 30 to 50, a second line only on a needs-you row, from `mobile/src/bots/items/MobileBotItemRow.tsx` lines 64 to 70 and the Inbox groups in their order with the words `Permission needed`, from `src/renderer/src/components/bots/BotNeedsYouSection.tsx` lines 1 to 3 and line 120, plus `Waiting for you` from `src/renderer/src/components/bots/BotChatOriginIcon.tsx` line 48
- the bot page sections and their order, from `src/renderer/src/components/bots/BotPanelHeader.tsx` lines 54 to 85 and `src/renderer/src/components/bots/BotUpcomingSection.tsx` lines 1 to 4, with `Idle` at line 69 of the first, `Waiting for your answer` and `Wants your approval` from `src/renderer/src/components/bots/BotHoverNeedsYou.tsx` lines 26 and 48
- the empty list and its words `No items yet`, from `src/renderer/src/components/bots/items/BotItemsSection.tsx` lines 93 to 102, `Nothing needs you`, from `src/renderer/src/components/bots/items/BotItemsAllClear.tsx` line 15, `Your AI teammate`, from `src/renderer/src/components/bots/SidebarBotsEmptyState.tsx` lines 39 to 57, `Loading activity…`, from `mobile/src/bots/MobileBotActivityTab.tsx` line 113 and the list of what each tab holds beside its key, from `src/renderer/src/components/onboarding/landing/landing-layout.tsx` lines 36 to 55
- the folded ask above the composer, from `mobile/src/session/native-chat/input/prompts/MobileNativeChatPromptStrip.tsx` line 19
- the order of an ask, its request and its replies as rows of one group, from `mobile/src/session/native-chat/input/prompts/MobileNativeChatPermission.tsx` lines 43 and 44
- the bots sidebar row, from `src/renderer/src/components/bots/BotSidebarRow.tsx` lines 21 to 58

What changed: no Orca code is copied. The values, the shapes, the words and the orders are redrawn in Rust for a terminal, the shapes as Unicode glyphs with an ASCII stand-in each and the colours as named roles that carry a 16-colour value, a 256-colour value and a truecolor value. Not lifted is the name Orca, its logo, third-party icons and fonts, vendored packages, any mascot and any surface that hands work from bot to bot or starts a run from the screen.

The licence is MIT. The full text follows, copied verbatim from the source project's `LICENSE` file.

```text
MIT License

Copyright (c) 2026 Lovecast Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
