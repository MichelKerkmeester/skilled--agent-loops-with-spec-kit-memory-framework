# Review Iteration 006

Mode: review
Dimension: review-focus pass — Orca mobile terminal: grids, key bytes, taps, keyboard (operator focus item 5)
Review Target: specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign

## What was checked

Every load-bearing claim in visual-spec.md §11.1–11.3 against `specs/system-skilled-bots/context/orca-main` source, plus the crate-side premise.

- **Grid**: `terminal-grid-fit.ts:15-22` — `cols = floor(width/cellWidth)` gated by `TERMINAL_VIEWPORT_MIN_COLS`, `rows = max(MIN_ROWS, floor(...))`. `terminal-viewport.ts:1-3` — MIN_COLS=20, MIN_ROWS=8. Matches "at least 20 columns and 8 rows".
- **Font**: `terminal-font-defaults.ts:13-18` — 15pt tablet / 13pt phone, screen-based not window-based. Matches.
- **Soft keyboard**: `terminal-viewport-refit-state.ts:52-73` — `keyboard-visibility` event returns `shouldRefit:false`; refits deferred until close. `terminal-keyboard-avoidance-lift.ts:30-32` — alt-screen lifts by keyboard height, non-alt capped by anchor overflow. Matches "does not refit … whole frame lifted".
- **Keys**: `MobileSessionAccessoryKeys.tsx` fixed row (Paste, arrows, ⌫, Enter, More); `MobileTerminalPhoneDockKeys.tsx` + `phone-dock-shortcuts.ts:8-10` — nine pinned Ctrl shortcuts are literally `['C','D','Z','R','A','E','W','U','L']`. Esc/Tab/Ctrl/Alt/←→/ShiftTab/Space/Del/Home/End/PgUp/PgDn/Insert/F1-F12 all defined in `terminal-key-definitions.ts`.
- **Sticky modifiers**: `terminal-sticky-modifiers.ts:9` — `STICKY_MODIFIER_DOUBLE_TAP_MS = 350`, tap arms `'once'`, second tap `'locked'`. Matches.
- **Bytes**: `terminal-key-definitions.ts:135-170` — Esc `\x1b`, Enter `\r`, ⌫ `\x7f`, ShiftTab `\x1b[Z`, Del `\x1b[3~`, arrows `\x1b[A..D`; `terminal-accessory-keys.ts:221` — Alt prefixes ESC. `terminal-key-mode-encoding.ts:28-34` — unmodified cursor keys become `\x1bO<final>` only under `applicationCursorKeysMode`. Spec's "arrows `ESC [ A` to `D`, Enter `CR`, `⌫` `7f`, PgUp `ESC [5~`, `ESC O` only in application mode" — verified. Crate side: `rg` finds no `?1h`/`?1l`/DECCKM write in `bots-tui/src/` — the app indeed never sets application cursor mode.
- **Tap/drag**: `surface-tap.ts:27-55` — OSC-8 link tap opens URL, file-path tap opens candidates, then mouse-click input, else keyboard focus. `mouse-input-encoding.ts:245-251` — `buildTuiScrollInput` caps `Math.min(|lines|, 32)` arrows when the TUI owns scroll. Matches "tap opens link/path first … drag sends up to 32 arrow keys".
- **Phone grids**: §11.2's 46x36 portrait / 92x12 landscape / 16 rows above keyboard are consistent with the M37–M53 frame set (verified iteration 5 sizes).
- **OSC**: `app.rs:104` — bots-tui writes only `\x1b]2;{title}\x1b\\` (OSC 2). No OSC handler for 2 exists in the phone document, so "the title has no effect" is correct.

## Findings

### R6-P2-009 — "The only OSC handler it registers is 52" misses the OSC 7501 responder

- **Severity**: P2
- **Location**: `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/visual-spec.md:272`
- **Description**: The sentence claims OSC 52 is the only OSC handler the phone document registers. `mobile/src/terminal/document/engine/query-reply.ts:69-79` also exports `attachProgramStatusQueryReplies`, which installs an OSC 7501 program-status query responder "like desktop's capability replies", and `terminal-init.ts` invokes it. The design conclusion is unaffected — the OSC 2 title is still inert, and no colour/theme query is needed — but the literal claim understates the registered OSC surface, and its citation (`query-reply.ts:47-57`) stops 12 lines above the responder it omits.
- **Evidence**: `query-reply.ts:69` comment + `installProgramStatusQueryResponder` call; `terminal-init.ts` calls `attachProgramStatusQueryReplies(scope, term)`.
- **Suggested fix**: reword to "the only OSC content handler is 52 (52 writes the clipboard; an OSC 7501 status query is also answered like desktop)" or cite the full range.

## Confirmed clean (ruled out)

- §11.1 rows Grid/Font/Soft keyboard/Open keys/Fixed keys/Keys under More/Modifiers/Bytes/Tap, drag all verified against source line ranges — contents match.
- The §11.2 design consequence chain (no refit → don't react; keep actionable rows at bottom) follows from verified source behavior.
- The §11.3 tap-count table is consistent with the verified key geometry (fixed bar vs More sheet vs keyboard pages).
- Crate never enters application cursor mode — the "ESC O" caveat is dead code for this app, correctly noted.

## Operator review focus

Direct coverage of item (5): grids (fit formula, floors, phone/tablet sizes), key bytes (full definition table + mode encoder + crate's non-use of application mode), taps (link/file/mouse/keyboard ordering), keyboard (no-refit, lift, 16-row remainder).

## Verdict rationale

One P2 (citation precision). The mobile-terminal design claims are otherwise source-accurate.

Review verdict: PASS
