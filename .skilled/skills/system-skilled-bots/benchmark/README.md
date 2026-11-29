---
title: "system-skilled-bots: Skill Benchmark Runs"
description: "Index of the benchmark runs for the system-skilled-bots hub. The first-release routing replay lives in its spec folder."
version: 1.0.0.0
---

# system-skilled-bots: Skill Benchmark Runs

> Recorded runs of the `system-skilled-bots` hub playbook, one folder per run under `reports/`.

## 1. OVERVIEW

This folder holds the benchmark runs for the `system-skilled-bots` hub. Each run sits in its own folder under `reports/` and is never overwritten. A run that needs different requests or gold gets a new folder.

---

## 2. STRUCTURE

- `reports/<date>--<label>/`: one folder for each hub-playbook or routing-replay run, holding `results.csv`, `README.md` and `source.md`.
- `reports/README.md`: the run index, one row per run folder.

---

## 3. RUNS

One run is recorded here: `reports/2026-11-28--manual-testing-playbook--openbot-parity/`. It replayed the hub playbook on Mistral Vibe deepseek-flash workers on macOS with node 26 and no tty, and tallied 56 PASS and 2 FAIL for a verdict of FAIL. `reports/README.md` indexes it as one row.

The first-release two-stage replay, one prompt per mode plus the inbox and answer verbs and an out-of-domain phrase per alias, is recorded in the hub's build documentation rather than in a run folder here.
