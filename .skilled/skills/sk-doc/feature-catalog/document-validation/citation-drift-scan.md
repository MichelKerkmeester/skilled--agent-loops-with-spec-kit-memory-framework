---
title: "Citation Drift Scan"
description: "Reports the dead file-and-line citations in the tracked skill docs, where the target is gone or the cited line sits past its end, so an author can repair the citation before a reader follows it."
trigger_phrases:
  - "citation drift scan"
  - "skill doc citation drift check"
  - "cite-drift-scan.mjs"
version: 2.3.1.0
---

# Citation Drift Scan (cite-drift-scan.mjs)

## 1. OVERVIEW

Reports the dead file-and-line citations in the tracked skill docs, where the target is gone or the cited line sits past its end, so an author can repair the citation before a reader follows it.

`cite-drift-scan.mjs` counts every `<path>.<ext>:<line>` citation in the prose of the tracked skill docs and resolves each one against the tracked files. It prints one count line per skill, a totals line and one `cite dead:` line per dead citation. A run makes zero model calls, writes no file, and changes no citation, no validator and no cited file.

---

## 2. HOW IT WORKS

The scan reads each tracked skill doc at `HEAD` and takes citations from prose only, because a line inside a fenced code block is an example rather than a claim. It resolves each citation in order against the citing doc's own folder, the repository root, the citing doc's skill root, then the redirect table of renamed directories and last a unique basename among the tracked files. A citation found through the redirect table counts as `moved_in_range` or `moved_past_end`, and one found only by basename counts as `basename_only` rather than in range. A target that is missing on disk, or cited past its last line, is dead and prints as `cite dead: <doc>:<line> -> <target>:<line>`. A citation to a `.env` file, or to a file that exists on disk but is not tracked, is refused and never opened. A citation that matches no tracked path and no file on disk is unresolved. Every run prints one `skill <skill>: citations=<n> in_range=<n> past_end=<n> moved_in_range=<n> moved_past_end=<n> basename_only=<n> ambiguous=<n> unresolved=<n> dead=<n>` line per skill folder, then the totals line. A run makes no model call and writes no file.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/sk-doc/shared/scripts/cite-drift-scan.mjs` | Script | Counts and resolves the citations and keeps the CLI entry point the switches reach |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/sk-doc/scripts/tests/test-cite-drift-scan.mjs` | Node test | The extraction and resolution cases on a fixture repository |
| `.skilled/skills/sk-doc/manual-testing-playbook/document-validation/citation-drift-scan.md` | Manual playbook | Runs the zero-call census against the real tree |

---

## 4. SOURCE METADATA

- Group: Document Validation
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `document-validation/citation-drift-scan.md`

Related references:
- [changelog-entry-frontmatter-check.md](changelog-entry-frontmatter-check.md) - blocks a changelog entry that lacks the search metadata a spec document carries
