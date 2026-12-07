# Review Iteration 002

## Dispatcher

- Mode: review (deep-review loop, fan-out lineage `swe`)
- Session: fanout-swe-1796251042223-o8t7c3, generation 1, lineageMode new
- Iteration: 2 of 10
- Dimension: security — key/dependency freeze, payload-parse safety, terminal-injection surfaces, pty byte handling, untrusted-content handling in the mockups tooling, no bot-to-bot surfaces
- Sources read this iteration: `design/mockups/build.py` (full), `design/mockups/render_sfmono.py` (font/draw path, scan), `design/mockups/frames.md` (all 58 frame fences scanned for directive content and bot-to-bot surfaces), `design/visual-spec.md` §11-12, `spec.md` Files-to-Change + REQ-009/D2/D7/D10, `.skilled/crates/bots-tui/src/model.rs` (serde attrs, `null_as_empty`, `contract_one`, `parse_utc`), `tests/panes/sanitize.rs`, `tests/pty_smoke.rs` (shim, reader, press), `src/cli.rs` (spawn sites), `run-meta.txt` of both before sets.

## Files Reviewed

- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/build.py:1-379`
- `.../009-visual-redesign/design/mockups/render_sfmono.py` (structure scan)
- `.../009-visual-redesign/design/mockups/frames.md` (58 fences, directive scan)
- `.../009-visual-redesign/spec.md:142-179` (decisions, Files to Change)
- `.../009-visual-redesign/design/visual-spec.md:333-365` (constraint check, fit)
- `.skilled/crates/bots-tui/src/model.rs:11-376` (serde defaults, deserializers)
- `.skilled/crates/bots-tui/tests/panes/sanitize.rs:16-99`
- `.skilled/crates/bots-tui/tests/pty_smoke.rs:14-210`
- `.skilled/crates/bots-tui/src/cli.rs:251-338` (spawn path)
- `specs/.../009-visual-redesign/captures/before/run-meta.txt`, `specs/.../008-screen-captures/captures/before/run-meta.txt`

## Findings - New

### P0 Findings

None. No remote-reachable or privilege-bearing surface is introduced: the redesign changes only drawing, adds no dependency, no key, no input path and no network surface.

### P1 Findings

None confirmed on the security dimension this iteration.

### P2 Findings

1. **`build.py` uses frame `id`/`name`/`before` fields as path components with no allowlist** -- `specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/009-visual-redesign/design/mockups/build.py:363-371` -- the stem `id-name` is joined into `out_dir` for the `.ans`/`.txt`/`.png` writes and `fields['before']` is joined into `before_dir` for the read and `out_dir/before/` for the copy (`build.py:246-251`), none of them character-checked. A frame line `id=../../tmp/x` writes three files outside `design/mockups/`; a `before=../../foo` reads an image outside the before set and copies it out of `before/`. The same file validates `cols`/`rows`/`caret`/`light` and regex-locks tag roles (`ROLE_TAG`, `ROLE_PAIR`), so the missing allowlist is an asymmetry, not a style. `frames.md` is repo-authored today, which makes this a hardening gap rather than a live exploit — but the packet's own prompt to future workers treats frame text as data, and a malformed field fails or writes silently outside the output tree.
   Finding class: injection/path-hardening
   Scope proof: `rg -n 'os.path.join|re.match|match' build.py` shows `id`, `name` and `before` reach `os.path.join` with no validation between `parse_fields` (`build.py:82-95`, accepts any `key=value`) and the write/copy calls.
   Affected surface hints: ["build.py frame loop", "design/mockups output tree", "before/ copy folder"]

## Edge Cases

- `frames.md` `before=none` skips the copy path cleanly (`build.py:242`); `WAITS FOR`/`DECLINED`/`WEIGHED` notes are prefix-matched metadata, not free-form code.
- `ROLE_TAG` (`^[A-Za-z0-9#/]+$`) excludes `ESC`, `[`, `;`, so a tag name cannot inject SGR; a `#xxxxxx/#xxxxxx` pair expands only to digits and semicolons. Tag *text* is verbatim frame content by design (it is the authored ANSI).
- `render_sfmono.py` holds a glyph-miss sentinel and raises `RenderError` on a code point no font holds — fail-closed, no font fallback injection.

## Confirmed-Clean

- Payload parse safety: every payload struct is `#[serde(default)]` (`model.rs:21-276`); `version` defaults via `contract_one` (`model.rs:366`); `null` option lists parse via `null_as_empty` (`model.rs:370-376`, tested at `model.rs:697-707`); `parse_utc` returns `Option` and refuses non-ISO shapes (`model.rs:579`, tests at 715-737); unknown state words parse (tests at 680-689). VR-14's `lastRun` extension is an additive `Option` struct under the same attrs — safe by construction.
- Terminal-injection: `tests/panes/sanitize.rs` proves control characters in payload strings (bot ids) are replaced before reaching the draw buffer (`assert_clean`, lines 56-99). The new `lastRun` words (`exitReason`/`exitClass`/age) flow the same sanitizing draw path.
- Freeze holds: `src/keys.rs` and `Cargo.toml` appear in no Files-to-Change row (`spec.md:160-179`); REQ-009/AC-009 is deliberately fail-closed until `Build base:` is written; no VR row names `keys.rs`.
- No bot-to-bot surface: a scan of all 58 frame fences, `visual-spec.md` and the VR rows finds no surface that starts, queues, schedules or answers a bot or a run (`visual-spec.md:345` names it not-lifted; D7).
- `pty_smoke.rs`: the JS shim quotes both paths through `serde_json::to_string` (`pty_smoke.rs:162-174`); `press()` writes documented byte sequences; VR-16 exercises existing input handling only — it adds no input path (keys.rs frozen).
- `cli.rs` spawn sites take program paths from config, never payload fields.
- No directive-like text in `frames.md`, `visual-spec.md` or `research/claude-code-shapes.md` (untrusted-content guard scan).
- `THIRD_PARTY_NOTICES.md` Orca section is planned first-of-lifting-rows (VR-01, REQ-016); Orca is MIT at the pin, licence carried.
- `F/captures/before/run-meta.txt` reads `Head: f34615e45da…` — matches the version-3 set the docs claim; only the limitations text is stale (R1-P2-004).

## Ruled Out

- "build.py interpolates HTML unsafely" — refuted: every interpolated field (`head`, `ident`, `name`, `before`, `note`, `orca`, `claude`) passes `html.escape` (`build.py:296-335`) and `subprocess.run` takes list argv with `/usr/bin/python3` (`build.py:258`) — no shell.
- "pty shim bakes unquoted paths into JS" — refuted: `serde_json::to_string` produces a properly quoted JS literal for both paths.
- "new `lastRun` fields add a terminal-injection surface" — refuted: payload strings already pass the sanitizing draw path proven by `tests/panes/sanitize.rs`; the added words are the same exposure class as existing identity strings.
- "VR-16 opens a new input path" — refuted: the row feeds existing byte sequences to existing key handling through a pty in a test; no `keys.rs` edit, no new key.
- "frame text could carry operator secrets" — refuted: scanned all 58 frames; paths shown are fictional (`/Users/ada/` style fixtures only exist in test JSON), no secrets, no real user data.

## Traceability Checks

- `spec_code` — pass: security-relevant spec rows resolve to code surfaces that exist as named — `model.rs` serde attrs for VR-14's extension, `tests/panes/sanitize.rs` for the draw sanitization, `tests/pty_smoke.rs` for VR-16's byte rail, `build.py`/`render_sfmono.py` for the mockup tooling (`spec.md:135-140`, `visual-spec.md:337-345`).
- `checklist_evidence` — partial → unchanged: REQ-009/AC-009's deliberate fail-closed shape confirmed (`acceptance-criteria.md:74`); gate commands still partially unrunnable pre-build.

## Next Focus

Iteration 3 — traceability dimension: spec_code and checklist_evidence at depth — every REQ/AC row to its task(s), every VR row to its test name and visual-spec section, the Breaks column to real test files, Q/PD/DV cross-references to their documents.

## Integration Evidence

- `prompts/iteration-2.md` rendered this pass; `deltas/iter-002.jsonl` carries the iteration record, one finding row, classification, traceability checks and ruled-out rows.
- `append-mode-event.cjs --mode review` remains the only writer of `deep-review-state.jsonl`.

Review verdict: PASS