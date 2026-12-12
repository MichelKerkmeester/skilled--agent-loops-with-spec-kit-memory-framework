---
title: "Deep Loop Mode Router"
description: "Routes deep-loop requests to the loop contract and returns a clear fallback when the intent is unknown."
trigger_phrases:
  - "deep-loop router"
  - "deep-loop routing"
importance_tier: normal
contextType: general
version: 1.0.0.0
router_state: active
skill_pointer: SKILL.md
---

# Deep Loop Mode Router

The machine router for [`SKILL.md`](./SKILL.md). The packet has one leaf, [`references/loop-contract.md`](./references/loop-contract.md), which loads on every invocation. No other packet resource is routed.

---

## 1. OVERVIEW

Requests reach this packet when the `loop` mode is selected to build or run bounded work. The router always loads the loop contract, which defines the owned goal row, work table, state log, runner commands and stop conditions. It then returns either the matched loop mode or `UNKNOWN_FALLBACK`.

---

## 2. INTENT MODEL

- **`LOOP_MODE`** (weight 4) fires on `/deep:loop`, `bounded verified loop`, `dynamic loop mode` or `create a loop in a packet`; it loads `references/loop-contract.md`.
- **`UNKNOWN_FALLBACK`** is returned when none of those signals match. The contract still loads because it is the `ALWAYS` leaf. Ask for the owning goal and the result the loop should deliver instead of guessing.

---

## 3. MACHINE ROUTER

The two outcomes are `LOOP_MODE` and `UNKNOWN_FALLBACK`. The contract is the only resource in either outcome and the only `ALWAYS` leaf.

```python
from pathlib import Path

SKILL_ROOT = Path(__file__).resolve().parent
RESOURCE_BASES = (SKILL_ROOT / "references",)
DEFAULT_RESOURCE = "references/loop-contract.md"

INTENT_SIGNALS = {
    "LOOP_MODE": {
        "weight": 4,
        "keywords": ["/deep:loop", "bounded verified loop", "dynamic loop mode", "create a loop in a packet"],
    },
}

RESOURCE_MAP = {
    "LOOP_MODE": ["references/loop-contract.md"],
}

LOADING_LEVELS = {
    "ALWAYS": [DEFAULT_RESOURCE],
}

UNKNOWN_FALLBACK_CHECKLIST = [
    "Confirm the packet, phase child or goal that owns the work",
    "State the result the loop should deliver",
]

def discover_markdown_resources() -> set[str]:
    return {
        path.relative_to(SKILL_ROOT).as_posix()
        for base in RESOURCE_BASES if base.exists()
        for path in base.rglob("*.md") if path.is_file()
    }

def _guard_in_skill(relative_path: str) -> str:
    resolved = (SKILL_ROOT / relative_path).resolve()
    resolved.relative_to(SKILL_ROOT)
    if resolved.suffix.lower() != ".md":
        raise ValueError(f"Only skill-local markdown resources are routable: {relative_path}")
    return resolved.relative_to(SKILL_ROOT).as_posix()

def route_loop_resources(task):
    inventory = discover_markdown_resources()
    loaded = []
    seen = set()

    def load_if_available(relative_path: str) -> None:
        guarded = _guard_in_skill(relative_path)
        if guarded in inventory and guarded not in seen:
            load(guarded)
            loaded.append(guarded)
            seen.add(guarded)

    for path in LOADING_LEVELS["ALWAYS"]:
        load_if_available(path)

    text = str(task).lower()
    matched = any(keyword in text for keyword in INTENT_SIGNALS["LOOP_MODE"]["keywords"])

    if matched and DEFAULT_RESOURCE in inventory:
        for path in RESOURCE_MAP["LOOP_MODE"]:
            load_if_available(path)
        return {"state": "LOOP_MODE", "resources": loaded}

    return {
        "state": "UNKNOWN_FALLBACK",
        "needs_disambiguation": True,
        "resources": loaded,
        "checklist": UNKNOWN_FALLBACK_CHECKLIST,
    }
```
