---
title: "ASD-017 -- Full-page screenshot + PDF capture"
description: "This scenario validates Chrome-DevTools visual-capture parity for `ASD-017`: page.screenshot({ fullPage }) and page.pdf through the aside REPL, each verified by artifact magic bytes, with a SKIP-valid path when no bound session exists."
version: 1.0.5.0
---

# ASD-017 -- Full-page screenshot + PDF capture

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors and metadata for `ASD-017`.

---

## 1. OVERVIEW

This scenario extends the baseline screenshot check (ASD-007) to the DevTools-parity options: a `fullPage` PNG and a `page.pdf` render, each verified by its magic bytes. It pins the option parity (`fullPage`, PDF `format`) that the DevTools full-size capture and print flows expose. The target build is 2.26.1206.512.

### Why This Matters

On the 1.26 line the REPL confined file writes to the session folder. A `/tmp` screenshot path was redirected into the session `tmp` folder with a `[WARN]`, and `page.pdf` with a `/tmp` path failed with `escapes the session directory`. Write under `./artifacts/` in the session folder, which `pwd` prints, and check both files with the REPL's `fs` global in the same evaluation. That `/tmp` behaviour is not yet run on 2.26.1206.512.

Full-page and print-to-PDF are common evidence deliverables. The REPL exposes both calls. The honest standard is the bytes: `89 50 4e 47` for a PNG and `%PDF` for a PDF, never a successful tool response. A PNG write and a PDF write under `./artifacts/` were recorded on 2.26.1206.512 on 2026-12-06, each with the right signature. That run passed no `fullPage` and no `format` option, so those two options are not yet run on 2.26.1206.512.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-017` and confirm the expected signals without contradictory evidence.

- Objective: On a tab opened in the same evaluation, write a full-page PNG and an A4 PDF under `./artifacts/` in the session folder, then verify each file exists, is non-empty and starts with the correct magic bytes.
- Real user request: `"Capture a full-page screenshot and a PDF of this page as evidence."`
- Prompt: `Capture a full-page screenshot and a PDF through the aside REPL and confirm both artifacts are valid by magic bytes.`
- Expected execution process: one REPL evaluation launched with `--agent other` and a short `--title`, which opens the tab, makes the screenshot and pdf calls, runs both byte checks with `fs` and deletes both files.
- Expected signals: the logged PNG magic is `89504e47`, the logged PDF header is `%PDF`, both sizes are above zero and the output carries no error line.
- Desired user-visible outcome: Two artifact paths with sizes and magic confirmation, PASS verdict.
- Pass/fail: PASS when both artifacts verify. SKIP (valid) with the blocker "no bound Aside session available". FAIL on a missing file, a zero-byte file or wrong magic.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Capture a full-page screenshot and a PDF through the aside REPL and confirm both artifacts are valid by magic bytes.`

### Commands

1. Precondition: ASD-006 passed, so `openTab()` works on this profile. A run needs a browser profile, chosen with `aside host profiles` and `--profile <id>`. If no profile is bound, SKIP with that blocker.
2. `bash:` capture, check and delete in one evaluation, because a one-shot `aside repl` closes its session when the command ends and the written file has to be checked inside the same command:
   `aside repl --agent other --title "ASD-017 capture" "await openTab('https://example.com'); await fs.mkdir('./artifacts', { recursive: true }); try { await page.screenshot({ path: './artifacts/asd017.png', fullPage: true, type: 'png' }); await page.pdf({ path: './artifacts/asd017.pdf', format: 'A4', printBackground: true }); const pngBuf = await fs.readFile('./artifacts/asd017.png'); const pdfBuf = await fs.readFile('./artifacts/asd017.pdf'); console.log(JSON.stringify({ dir: typeof pwd === 'function' ? await pwd() : String(pwd), png: { size: pngBuf.length, magic: pngBuf.subarray(0, 4).toString('hex') }, pdf: { size: pdfBuf.length, head: pdfBuf.subarray(0, 4).toString('latin1') } })); } finally { await fs.rm('./artifacts/asd017.png', { force: true }); await fs.rm('./artifacts/asd017.pdf', { force: true }); }" 2>&1`

### Expected

- Step 2 prints one JSON line with `png.size` > 0, `png.magic` equal to `89504e47`, `pdf.size` > 0 and `pdf.head` equal to `%PDF`. The output carries no error line, no `[WARN] Use <session>/tmp instead of /tmp` line and no `escapes the session directory` text.
- `aside repl` exits 1 when the code throws, so a status of 1 means the evaluation failed. A status of 0 is not a pass signal on its own. The byte checks decide the pass.
- `./artifacts/` is where the capture files go, under the session folder that `pwd` prints. Read `aside guide repl` before the first capture and confirm the `fullPage` and `format` option names there. That guide wins when it disagrees with this file.

### Evidence

The step 2 output, which carries the session folder, both sizes and both magic values. Never quote page content from either file (SKILL.md ALWAYS rules on capture hygiene). The evaluation's `finally` block deletes both files after the check, because either one can show a signed-in page.

### Pass / Fail

- **Pass**: both artifacts exist, are non-empty and carry the correct magic.
- **Skip**: no bound Aside session. Documented blocker. The signal is `This task is not bound to a browser profile. Open it in Aside browser and try again.` That is a binding failure, never an auth failure.
- **Fail**: any artifact missing, zero bytes or wrong magic. A "successful" response with a bad file is a FAIL.

### Failure Triage

1. `page` is null: the tab was not opened in the same evaluation. Cross-reference ASD-006 and ASD-010.
2. `This task is not bound to a browser profile. Open it in Aside browser and try again.`: a binding failure, never an auth failure. Confirm the Aside app is running and signed in, list profiles with `aside host profiles`, then pass one with `--profile <id>` and run the evaluation again.
3. `[WARN] Use <session>/tmp instead of /tmp` or `escapes the session directory`: a path left the session folder. Keep both paths relative to `./artifacts/`. Both messages were seen on the 1.26 line. Neither is yet run on 2.26.1206.512.
4. Exit status 1: the REPL code threw. Read the error line and quote it verbatim.
5. Zero bytes or wrong magic: retry once, record the exact call form and check each option against `aside guide repl` before adding another. A page still loading is the usual cause.
6. The output names an error but no `dir`: the `finally` block still removes both files, so no capture of a signed-in page is left behind. Quote the error verbatim.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/feature-catalog/devtools-parity/screenshots-and-pdf.md` | Capability leaf with the repl code patterns |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | Capture section: `./artifacts/` under the folder `pwd` prints, and the recorded screenshot and PDF writes |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Section 3, which lists the probe calls that were run on 2.26.1206.512 |

---

## 5. SOURCE METADATA

- Group: DEVTOOLS PARITY
- Playbook ID: ASD-017
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `devtools-parity/screenshot-pdf-capture.md`
