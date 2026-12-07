# system-deep-loop Benchmark Sources

> system-deep-loop · manual-testing-playbook--executor-audit

---

## 1. OVERVIEW

This map names where the raw evidence behind this folder lives.

| Resource | Purpose |
|---|---|
| Target skill | `.skilled/skills/system-deep-loop` |
| Scenarios | `DLR-002`, `DLR-023`, `DLR-064` under `.skilled/skills/system-deep-loop/runtime/manual-testing-playbook/` |
| Recorded from | `specs/system-skilled-bots/003-openbot-parity-build/013-manual-testing-scenarios/scratch/verdicts-deep-loop.csv` |
| Executor | Mistral Vibe deepseek-flash workers on macOS, node 26, no tty |
| Base | e0c08695545 plus the uncommitted 013 scenario fixes |

---

## 2. BOUNDARY

The scenarios are inputs and are never rewritten by a run. This folder holds outputs only. A run whose result changes gets a new folder rather than overwriting this one.
