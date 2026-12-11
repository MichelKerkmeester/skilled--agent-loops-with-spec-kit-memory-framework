---
title: "Compiled Routing And Legacy Fallback"
description: "A default-on, flag-gated directive in `system-cli-orchestration`'s `ROUTER.md` asks the compiled per-hub router contract to resolve the mode before falling through to registry-driven dispatch."
trigger_phrases:
  - "compiled routing and legacy fallback"
  - "SPECKIT_COMPILED_ROUTING"
  - "compiled route front door"
  - "system-cli-orchestration compiled routing"
version: 1.4.6.0
---

# Compiled Routing And Legacy Fallback (compiled-route.cjs)

## 1. OVERVIEW

`system-cli-orchestration`'s `ROUTER.md` carries a default-on, flag-gated, additive directive that asks the compiled per-hub router contract to resolve the mode before falling through to the mode-registry-driven routing described in [`cli-executor-dispatch-routing.md`](../cli-executor-dispatch-routing/cli-executor-dispatch-routing.md).

The directive is on by default for `system-cli-orchestration` (a member of the per-hub default-on cohort): the compiled front door resolves and `system-cli-orchestration` follows the returned decision directly. Because compiled routing is verified byte-identical to legacy on every recorded scenario (`compiledRouting.subVerdict: 'compiled-serving'`), this is a transparent implementation swap, not a behavior change. Setting `SPECKIT_COMPILED_ROUTING=0` is the explicit kill-switch: it forces `system-cli-orchestration` (and every eligible hub) back to legacy registry-driven routing.

---

## 2. HOW IT WORKS

### Resolution Order

By default (and always when `SPECKIT_COMPILED_ROUTING=1`), the directive shells out to `node .skilled/bin/compiled-route.cjs --hub system-cli-orchestration --prompt-file <task-file>` (write the task there with your file tool, never a heredoc) before running the registry-driven routing above. The front door is a thin, promoted delegate: it resolves `.skilled/bin/lib/compiled-routing/014-runtime-engine/lib/resolve.cjs` and calls `resolveRoute(hubId, taskText)`, which authorizes a compiled decision only when BOTH the tri-state runtime flag permits it AND `system-cli-orchestration`'s promoted activation manifest (`.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-cli-orchestration/manifest.json`) reports `servingAuthority: "compiled"`. Any other combination, or any error while resolving, prints the legacy sentinel and `system-cli-orchestration` routes unchanged. As of this writing, `system-cli-orchestration`'s promoted manifest already reports `servingAuthority: "compiled"` and `shadowOnly: false`, and `system-cli-orchestration` is a member of the per-hub default-on cohort — so with the flag unset, compiled routing serves by default; `SPECKIT_COMPILED_ROUTING=0`, `false`, or `off` forces legacy; unrecognized nonempty values fail closed to legacy, and the activation manifest must still authorize compiled serving.

### Tri-State Flag

`SPECKIT_COMPILED_ROUTING` is tri-state, parsed identically by the resolver and by the advisor-side consumption path. Both sides read one per-hub default-on cohort: `system-cli-orchestration` (like all seven eligible hubs) is now a member of the resolver's cohort, so `system-cli-orchestration`'s hub-routing directive resolves to compiled serving when the flag is unset — the advisor-side `compiledRoute` enrichment cohort, read in `system-skilled-advisor/runtime/lib/compiled-routing-flag.ts`, comes from the same hub registry as the resolver's, `.skilled/bin/lib/compiled-routing/hub-registry.json`; `1` force-enables compiled resolution wherever the manifest also authorizes it; `0`, `false`, or `off` is an explicit fleet-wide kill-switch that forces legacy regardless of manifest state; any other value fails closed to legacy. `SPECKIT_COMPILED_ROUTING_DEBUG` gates optional stderr-only breadcrumbs for a fallback decision and never changes the served outcome.

### Outcome Handling

A served compiled decision returns one of four actions — `route` (use the returned `targets`), `clarify` or `defer` (disambiguate before proceeding), or `reject` (refuse) — which the `system-cli-orchestration` directive follows directly. The same decision, when returned inside `advisor_recommend`, is additionally attached to that recommendation's `compiledRoute` field and threaded into brief rendering as `metadata.compiledRouteSummary`; see [`advisor-recommend.md`](../../../system-skilled-advisor/feature-catalog/cli-surface/advisor-recommend.md) for the shared advisor-side consumption path.

### Serving Status And Drift

`node .skilled/bin/compiled-route-status.cjs --hub system-cli-orchestration` reports `system-cli-orchestration`'s current serving posture as one stable JSON record with a `causeCode`: `compiled-serving` when the flag permits, the manifest authorizes, and the engine actually routes; `flag-off` or `legacy-authority` when the manifest is ready but the flag or manifest authority withholds it (expected drift, not breakage); `missing-manifest` when the status probe cannot load a valid promoted manifest; `stale-manifest` when the compiled manifest no longer matches current policy; `identity-mismatch` when the engine returns a different policy hash or generation than the manifest selected; `engine-throw` when the engine throws while the flag and manifest authorize compiled serving (a genuine break, distinct from expected drift). See [`feature-flag-governance.md`](../../../system-spec-kit/feature-catalog/governance/feature-flag-governance.md) for the `SPECKIT_COMPILED_ROUTING` flag-governance entry.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-cli-orchestration/ROUTER.md` | Shared | Carries the default-on compiled-routing directive `system-cli-orchestration` follows; `SKILL.md` points at it. |
| `.skilled/bin/compiled-route.cjs` | Script | Promoted CLI front door the directive shells out to. |
| `.skilled/bin/lib/compiled-routing/014-runtime-engine/lib/resolve.cjs` | Shared | Tri-state flag parsing and the manifest serving-authority gate. |
| `.skilled/bin/lib/compiled-routing/013-live-activation/activation/system-cli-orchestration/manifest.json` | Shared | `system-cli-orchestration`'s promoted activation manifest (serving authority, shadow status, selected policy). |
| `.skilled/bin/compiled-route-status.cjs` | Script | Per-hub serving-status probe with a drift-vs-break `causeCode`. |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/bin/compiled-routing-foundation.vitest.ts` | Automated test | Resolver, tri-state flag, and promoted-closure parity coverage. |
| `.skilled/skills/system-skilled-advisor/runtime/tests/compiled-routing-consumption.vitest.ts` | Automated test | Advisor-side attach/consume/invalidate coverage shared by every eligible hub. |

---

## 4. SOURCE METADATA

- Group: Compiled Routing And Legacy Fallback
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `compiled-routing-and-legacy-fallback/compiled-routing-and-legacy-fallback.md`

Related references:
- [cli-executor-dispatch-routing.md](../cli-executor-dispatch-routing/cli-executor-dispatch-routing.md) — the registry-driven routing this directive resolves ahead of.
- [feature-flag-governance.md](../../../system-spec-kit/feature-catalog/governance/feature-flag-governance.md) — `SPECKIT_COMPILED_ROUTING` flag governance (phased defaults, eligibility, serving status, drift, kill-switch).
- [advisor-recommend.md](../../../system-skilled-advisor/feature-catalog/cli-surface/advisor-recommend.md) — how `advisor_recommend` attaches or omits `compiledRoute`.
