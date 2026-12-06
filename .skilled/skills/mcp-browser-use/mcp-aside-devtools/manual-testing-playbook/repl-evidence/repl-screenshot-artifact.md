---
title: "ASD-007 -- Screenshot artifact verification"
description: "This scenario validates REPL screenshot evidence for `ASD-007`. It focuses on writing a real PNG via `page.screenshot` into the session folder and verifying it by existence, a size above 0 and magic bytes inside the same REPL evaluation."
version: 1.0.6.0
---

# ASD-007 -- Screenshot artifact verification

This document captures the realistic user-testing contract, current behavior, execution flow, source anchors, and metadata for `ASD-007`.

---

## 1. OVERVIEW

This scenario captures a screenshot through the REPL's advertised Playwright surface and verifies the artifact independently: existence, a size above 0 and PNG magic bytes `89 50 4e 47`.

On build 2.26.1206.512 the capture files go under `./artifacts/` in the session folder, which `pwd` prints. A one-shot `aside repl "<code>"` closes its session when the command ends, so a shell check after the call finds nothing. The scenario therefore writes to `./artifacts/` and runs every file check with the REPL's `fs` global inside the same evaluation.

### Why This Matters

The packet's artifact-evidence standard says a screenshot is a non-empty PNG-magic file, never a successful tool response. The written file is the only trustworthy signal. A corrupt or zero-byte PNG is silently broken without the magic-byte check.

---

## 2. SCENARIO CONTRACT

Operators run the exact prompt and command sequence for `ASD-007` and confirm the expected signals without contradictory evidence.

- Objective: Verify `page.screenshot({ path })` on a tab opened in the same evaluation writes a file under `./artifacts/` in the session folder that exists, has a size above 0 and begins with PNG magic bytes.
- Real user request: `"Screenshot the page you just opened and prove the file is a real image."`
- Prompt: `Capture a screenshot of the open page through the aside REPL and confirm the saved file is a valid PNG.`
- Expected execution process: one REPL evaluation launched with `--agent other` and a short `--title`, which opens the tab, takes the screenshot and reads the file back with `fs`.
- Expected signals: the logged JSON shows a file size above 0 and magic `89504e47`, and the output carries no error line.
- Desired user-visible outcome: A short report quoting the session path, the size and the magic confirmation with a PASS verdict.
- Pass/fail: PASS if all signals hold. FAIL on an error, a missing file, zero bytes or wrong magic.

---

## 3. TEST EXECUTION

### Prompt

- Prompt: `Capture a screenshot of the open page through the aside REPL and confirm the saved file is a valid PNG.`

### Commands

1. Precondition: ASD-006 passed, so `openTab()` works on this profile. Its tab does not carry over, because `page` starts unset in each new `aside repl` process.
2. `bash: aside repl --agent other --title "screenshot artifact check" "await openTab('https://example.com'); await fs.mkdir('./artifacts', { recursive: true }); const shotBytes = await page.screenshot({ path: './artifacts/aside-test.png' }); const shotStat = await fs.stat('./artifacts/aside-test.png'); const shotHead = (await fs.readFile('./artifacts/aside-test.png')).subarray(0, 4).toString('hex'); console.log(JSON.stringify({ dir: pwd, size: shotStat.size, magic: shotHead, returnedBytes: shotBytes ? shotBytes.length : null }))" 2>&1`

### Expected

- Step 2: prints one JSON line with a `size` above 0, `magic` equal to `89504e47` and the session folder in `dir`, with no error line. A zero exit code alone is not a pass signal. `aside repl` exits 1 when the code throws, so read the output as well as the exit code.
- `./artifacts/` is where the capture files go, under the session folder that `pwd` prints. The screenshot write is recorded on 2.26.1206.512 on 2026-12-06, and the file started with the PNG signature.

### Evidence

The full step 2 output, which carries the session folder, the file size and the magic bytes. The recorded probe wrote 84,637 bytes. Record the `returnedBytes` value for the installed build. The recorded probe read the written file and did not record what `page.screenshot` returned.

### Pass / Fail

- **Pass**: logged `size` above 0 AND `magic` is `89504e47` AND the output carries no error line.
- **Fail**: any signal missing. A successful tool response with a bad file is a FAIL.

### Failure Triage

1. `page` is null or a binding error: the tab was not opened in the same evaluation, or the run is not bound to a browser profile. List the profiles with `aside host profiles` and pass one with `--profile <id>`. That message is a binding failure and never an auth failure. Cross-reference ASD-006 and ASD-010.
2. An error line or a warning line in the output: read it verbatim and report it. Item 1 covers the binding message.
3. Zero-byte file or wrong magic bytes: run the same evaluation once more. If the file is still bad, record the exact call form and the full output.

### Optional Supplemental Checks

- Compare `returnedBytes` with `size`. When `page.screenshot` returns the bytes, the two should match. The example script logged 84,666 for both on build 2.26.1206.512.
- Run `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/repl-evidence-capture.sh` and compare its PASS line with the step 2 JSON.

---

## 4. SOURCE FILES

### Playbook Sources

| File | Role |
|---|---|
| `manual-testing-playbook.md` | Root directory page and scenario summary |

### Implementation And Test Anchors

| File | Role |
|---|---|
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/repl-api.md` | Capture section: the `./artifacts/` path under the session folder that `pwd` prints, and the recorded `page.screenshot` write |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/references/aside-2-0-research-2026-12-06.md` | Section 3: the screenshot probe recorded on 2.26.1206.512, whose file held 84,637 bytes and started with the PNG signature |
| `.skilled/skills/mcp-browser-use/mcp-aside-devtools/examples/repl-evidence-capture.sh` | Scripted equivalent of this same one-evaluation form, which gates on the logged JSON. Recorded on 2.26.1206.512 on 2026-12-06: it printed a PASS line for an 84,666-byte PNG. |

---

## 5. SOURCE METADATA

- Group: REPL EVIDENCE
- Playbook ID: ASD-007
- Canonical root source: `manual-testing-playbook.md`
- Feature file path: `repl-evidence/repl-screenshot-artifact.md`
