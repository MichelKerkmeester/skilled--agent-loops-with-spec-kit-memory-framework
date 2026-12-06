---
title: "Screenshots, Element Captures, and PDF"
description: "Chrome-DevTools visual-capture parity through the aside repl: page.screenshot and page.pdf as recorded on build 2.26.1206.512, the artifact bytes as the only proof, the option parity that is not yet run and annotatedScreenshot as the Aside-native visual check."
trigger_phrases:
  - "aside screenshot"
  - "aside full page screenshot"
  - "aside element screenshot"
  - "aside pdf"
last_updated: "2026-12-06"
version: 1.0.5.0
---

# Screenshots, Element Captures, and PDF (DevTools parity)

## 1. OVERVIEW

Chrome DevTools' capture-screenshot, capture-full-size and capture-node commands cover a page image, a full-page image and a single-element image. `aside repl` exposes two page-level calls, `page.screenshot(options?)` and `page.pdf(options?)`, plus `annotatedScreenshot(page)` for an image with ref ids drawn on it. Recorded on 2.26.1206.512 on 2026-12-06: `page.screenshot({ path: './artifacts/probe.png' })` wrote 84,637 bytes that start with the PNG signature, and `page.pdf({ path: './artifacts/p.pdf' })` wrote a file that starts with `%PDF`. Section 5 of [`../../references/repl-api.md`](../../references/repl-api.md) is the current record. Section 3 of [`../../references/aside-2-0-research-2026-12-06.md`](../../references/aside-2-0-research-2026-12-06.md) lists the probes that were run.

No per-element capture call is recorded on 2.26.1206.512. `annotatedScreenshot(page)` exists on the build as a function and was not called there. So element capture is documented but not recorded: the `repl` tool exposes `locator.screenshot(options?)`, which captures a single element and was not run on 2.26.1206.512. Not yet run on 2.26.1206.512.

Capability class: MUTATING (writes artifacts to operator-directed paths). The honesty rule is unchanged. An artifact is proven by its bytes. A PNG is a non-empty file whose first four bytes are `89 50 4e 47`. A PDF starts with `%PDF`. A successful tool response never substitutes for the file check.

---

## 2. HOW IT WORKS

Write files under `./artifacts/` in the session folder, which `pwd` prints. A one-shot `aside repl "<code>"` closes its session when the command ends, so a written file is checked inside the same command. A shell check afterwards finds nothing. Pass `--agent other --title "<short task name>"` on the call so the user sees who is using their browser. Run the block below from a file with `aside repl --agent other --title "capture evidence" --file capture.js`.

The calls in this block use the recorded path-only form. The byte check is the point of the block, not the tool response:

```js
await openTab('https://example.com');
await fs.mkdir('./artifacts', { recursive: true });
try {
  // DevTools "capture screenshot" analog, in the recorded path-only form
  await page.screenshot({ path: './artifacts/page.png' });

  // Print to PDF, the Playwright print path, with no native DevTools equivalent
  await page.pdf({ path: './artifacts/page.pdf' });

  const png = await fs.readFile('./artifacts/page.png');
  const pdf = await fs.readFile('./artifacts/page.pdf');
  console.log(JSON.stringify({
    png: { size: png.length, magic: png.subarray(0, 4).toString('hex') },
    pdf: { size: pdf.length, head: pdf.subarray(0, 4).toString('latin1') }
  }));
} finally {
  for (const f of ['page.png', 'page.pdf']) {
    await fs.rm('./artifacts/' + f, { force: true });
  }
}
```

Delete the files in a `finally` block, because either one can show a signed-in page. Verify every capture inside the same evaluation: size above zero, `89504e47` for a PNG and `%PDF` for a PDF. Keep a single writer per account and profile, as section 6 of [`../../references/session-management.md`](../../references/session-management.md) explains. Redact sensitive on-screen content from any artifact you share.

The recorded run passed only `path` to each call. It passed no `fullPage`, no `clip`, no PDF `format` and no `type`. Those option names came from the 1.26 line's discovery fixture and are not part of the 2.26 record. Read `aside guide repl` and confirm each name before relying on it. The DevTools option parity for `fullPage`, `clip`, element capture and PDF `format` is unproven. Not yet run on 2.26.1206.512.

On the 1.26 line the REPL confined file writes to its session folder, which `pwd` prints. A `/tmp` screenshot path was redirected there with a `[WARN]` line. `page.pdf` refused a `/tmp` path as escaping the session directory. That behavior is not in the 2.26 record. Not yet run on 2.26.1206.512. Keep both paths relative to `./artifacts/` on any build.

`annotatedScreenshot(page)` is the Aside-native visual check. It draws ref ids on the image, so it pairs with a snapshot, and it has no direct DevTools analog. Not yet run on 2.26.1206.512.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `references/discovery-fixture-2026-07-16.json` | Fixture | Capture option lists from the 1.26 line, kept as history and not as a 2.x contract |
| `examples/repl-evidence-capture.sh` | Example | Open, screenshot and PNG-magic check in one `aside repl` evaluation, with the CLI form and `--agent`/`--title`. It ran on 2.26.1206.512 on 2026-12-06 and printed a PASS line for an 84,666-byte PNG |
| `references/repl-api.md` | Reference | Section 5 holds the recorded screenshot and PDF writes. Section 3 marks each capture call as recorded, present or documented |
| `references/aside-2-0-research-2026-12-06.md` | Research record | Section 3 lists the capture probes that were run on 2.26.1206.512 |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `manual-testing-playbook/devtools-parity/screenshot-pdf-capture.md` | Manual playbook | A page-level PNG and a PDF in one evaluation, each checked by its own bytes |
| `manual-testing-playbook/repl-evidence/repl-screenshot-artifact.md` | Manual playbook | Baseline screenshot artifact verification in the REPL evidence lane |

---

## 4. SOURCE METADATA

- Group: DevTools Parity
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `devtools-parity/screenshots-and-pdf.md`

Related references:
- [repl-evidence-capture.md](../repl/repl-evidence-capture.md) is the core evidence lane. This file covers the visual-capture calls.
- [repl-api.md](../../references/repl-api.md) section 5 records the screenshot and PDF writes and the magic-byte rule.
- [performance-timing.md](performance-timing.md) covers the non-visual measurement parity
