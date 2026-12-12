---
title: "system-deep-loop: Feature Catalog"
description: "Current-state inventory for the system-deep-loop hub, covering its three registry-driven workflow modes and the default-on compiled-routing fast path that resolves ahead of them."
trigger_phrases:
  - "system-deep-loop feature catalog"
  - "system-deep-loop hub capabilities"
  - "deep-loop mode classification"
  - "bounded loop mode"
  - "/deep:loop"
  - "system-deep-loop compiled routing"
last_updated: "2026-12-10"
version: 1.0.11.0
---

# system-deep-loop: Feature Catalog

This catalog inventories the live `system-deep-loop` hub surface. The hub classifies a request into one of three `workflowMode` packets (`research`, `review`, `loop`) through a three-tier discriminator, holding no per-mode logic itself. A default-on, flag-gated compiled-routing fast path can resolve the same decision ahead of this registry-driven classification without changing what it resolves to.

---

## 1. OVERVIEW

Use this catalog as the current-state inventory for the `system-deep-loop` hub. The hub classifies intent and loads the resolved packet; the `/deep:*` commands and native agent types are complementary surfaces that reach the same packets through their own static routers.

---

## 2. DEEP-LOOP MODE ROUTING

### Registry-Driven Deep-Loop Mode Classification

#### Description

`mode-registry.json` is the single source of truth for the hub's three `workflowMode` packets, each carrying a `workflowMode`/`runtimeLoopType`/`backendKind` three-tier discriminator.

#### Current Reality

`runtimeLoopType` is the graph-backed convergence key consumed by `runtime/scripts/convergence.cjs`. Research and review use `backendKind: runtime-loop-type`, and the loop mode uses `backendKind: custom` with `runtimeLoopType: null`, because its packet-owned `loop.cjs` runner does the work instead of `runtime/`. A second-layer surface router at the root `ROUTER.md` supports router-replay benchmarking without re-deciding the mode.

#### Source Files

See [`deep-loop-mode-classification/deep-loop-mode-classification.md`](deep-loop-mode-classification/deep-loop-mode-classification.md) for the full discriminator and source anchors.

---

### Loop Mode (/deep:loop)

#### Description

The /deep:loop command routes bounded, verified workflow loops to a packet-owned contract and runner.

#### Current Reality

The `deep-loop/` packet keeps the Loop decision in `goal.md`, the item table in `loop.md` and the append-only `loop-state.jsonl` log together. Its contract supports list, rotation and graph shapes. The `loop.cjs` runner validates the contract, returns ready work, records results and reports stop status. The assistant dispatches work and runs the declared verification commands.

#### Source Files

See [`loop-mode/loop-mode.md`](loop-mode/loop-mode.md) for the contract, command and runner details.

---

### Depth mode flag (--depth-mode)

#### Description

The --depth-mode flag on /deep:research and /deep:review selects default or expansive depth, and leaves the registry-driven workflowMode, runtimeLoopType and backendKind classification unchanged.

#### Current Reality

`mode-registry.json` has no depth field, and the runtime acts only on the expansive value. The behavior is documented in the research and review catalogs.

#### Source Files

See [`deep-loop-mode-classification/depth-mode-flag.md`](deep-loop-mode-classification/depth-mode-flag.md) for full implementation and validation file listings.

---

### Completed-run extension flags (--extend, --extend-minutes)

#### Description

The --extend=N flag on /deep:research and /deep:review reopens a completed single-executor run in place, and --extend-minutes=M, valid only with --extend, adds minutes to the later of that run's duration budget and the time already elapsed since createdAt. Neither flag changes the registry-driven workflowMode, runtimeLoopType and backendKind classification.

#### Current Reality

`mode-registry.json` has no extension field. The extension sets `maxIterations` to the iterations run so far plus N, keeps the session and generation, and is refused with fan-out. The behavior is documented in the research and review catalogs.

#### Source Files

See [`deep-loop-mode-classification/completed-run-extension-flag.md`](deep-loop-mode-classification/completed-run-extension-flag.md) for full implementation and validation file listings.

---

## 3. FAN-OUT WRITE CONTAINMENT

### Fan-Out Write Containment

#### Description

How a fan-out keeps a dispatched lane's writes inside its own directory, and why the remedy is preservation rather than reversion.

#### Current Reality

Preservation is the default remedy and restore is opt-in per run. Every lane runs in the shared checkout, so the containment guard watches the checkout itself: an out-of-scope write stays on disk and is reported as an advisory or a violation. A burst of newly dirty paths between heartbeats proves a second writer and latches preservation even when restore was requested.

#### Source Files

See [fanout-write-containment/fanout-write-containment.md](fanout-write-containment/fanout-write-containment.md).

---

## 4. COMPILED ROUTING

### Compiled Routing And Legacy Fallback

#### Description

A default-on, flag-gated, additive directive in `system-deep-loop`'s `ROUTER.md` asks the compiled per-hub router contract to resolve the mode before falling through to the deep-loop mode classification above.

#### Current Reality

The directive is on by default for `system-deep-loop`, one of the seven activated hubs: with `SPECKIT_COMPILED_ROUTING` unset, `node .skilled/bin/compiled-route.cjs --hub system-deep-loop --prompt-file <task-file>` (write the task there with your file tool, never a heredoc) returns the authoritative decision and the hub follows it directly. Setting `SPECKIT_COMPILED_ROUTING=0` is the explicit kill-switch that forces legacy `mode-registry.json` classification; any error or a `{"servingAuthority":"legacy"}` sentinel also leaves routing unchanged.

#### Source Files

See [`compiled-routing-and-legacy-fallback/compiled-routing-and-legacy-fallback.md`](compiled-routing-and-legacy-fallback/compiled-routing-and-legacy-fallback.md) for resolution order, the tri-state flag, and serving-status anchors.
