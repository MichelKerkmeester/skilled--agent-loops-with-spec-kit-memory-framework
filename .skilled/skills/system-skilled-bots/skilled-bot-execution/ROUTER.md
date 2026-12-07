---
title: "Bots Run Router"
description: "Sibling router for skilled-bot-execution: the intent signals, the resource map and the no-match checklist a reader parses first."
trigger_phrases:
  - "skilled-bot-execution router"
  - "skilled-bot-execution routing"
importance_tier: normal
contextType: general
version: 1.0.4.0
router_state: active
skill_pointer: SKILL.md
---

# Bots Run Router

The machine router for [`SKILL.md`](./SKILL.md). `SKILL.md` keeps the short routing prose and the
link that points here. This file holds the declaration a reader parses to decide what loads.

---

## 1. OVERVIEW

### Purpose

A request reaches this packet when the `system-skilled-bots` hub's `skilled-bot-execution` signal selects it, or through `/bots:run`. The packet holds three reference leaves under `references/`: `references/run-queue-and-answer.md`, `references/approval-ladder.md` and `references/messaging-channels.md`. The router selects among them by intent, and `references/run-queue-and-answer.md` links on to the approval ladder.

The router answers one question: given a request, which packet-local resources load, in what order, and
what happens when nothing matches. Every path below stays inside this packet folder, and no resource
loads before an intent selects it.

### Usage

- Deciding which packet-local resources a run request loads.
- Checking what happens when no intent matches.

---

## 2. INTENT MODEL

- **`RUN`** fires on run the bot, run a bot, bots run, drain the bot queue, drain the bot, bots drain, enqueue a bot run, queue a bot run, bots enqueue, bot run request, run the nightly-digest bot, run my nightly bot, run the nightly bot, kick off the nightly-digest bot, bot once now, run the bot once and bot once at weight 4. It loads `references/run-queue-and-answer.md`.
- **`ANSWER`** fires on answer the bot, bots answer, bot's pending request, bot's needs-you, answer a needs-you and `~answer needs-you` at weight 4. It loads `references/run-queue-and-answer.md`.
- **`CHAT`** fires on bots chat, chat with the bot, chat with my bot, send a chat message to the bot, bot conversation, keep the bot thread, `~talk bot` and `~chat the bot` at weight 4. It loads `references/run-queue-and-answer.md`.
- **`CHANNEL`** fires on bots channel, link the bot to, link a chat channel to the bot, bot messaging channel, bot channel roster, bot answers on, manage bot channels and `~link chat` at weight 4. It loads `references/messaging-channels.md`.
- **`REMEMBER`** fires on bots remember, make the bot remember, the bot remember, bot memory, bot's memory, in the bot's memory, remember for the bot, fact for this bot, `~bot memory` and `~bot remember` at weight 4. It loads `references/run-queue-and-answer.md`.
- **`SKILL`** fires on bots skill propose, bot skill proposal, propose a bot skill from the run, propose a bot skill, skill from the finished bot run, skill from the bot run and add a skill to my bot at weight 4. It loads `references/run-queue-and-answer.md`.

A request that fires no intent returns `UNKNOWN_FALLBACK` with the checklist below.

---

## 3. MACHINE ROUTER

The one machine-readable projection of the intent model above. This section is the last in the file, and it holds the only pseudocode.

```python
from pathlib import Path

SKILL_ROOT = Path(__file__).resolve().parent
RESOURCE_BASES = (SKILL_ROOT / "references", SKILL_ROOT / "assets")
DEFAULT_RESOURCE = "references/run-queue-and-answer.md"
# Fallback-only: a zero-score route loads nothing and offers this file
# beside the disambiguation checklist; scored routes load exactly their map.
DEFAULT_RESOURCE_SEMANTICS = "fallback-only"

UNKNOWN_FALLBACK_CHECKLIST = [
    "Name the bot id, or the needs-you item id for an answer",
    "Name the repository the bot belongs to",
    "Say whether this is a single run, a queued request, a drain, an answer, a chat message, a channel setup, a memory write or a skill proposal",
]

INTENT_SIGNALS = {
    "RUN": {"weight": 4, "keywords": ["run the bot", "run a bot", "bots run", "drain the bot queue", "drain the bot", "bots drain", "enqueue a bot run", "queue a bot run", "bots enqueue", "bot run request", "run the nightly-digest bot", "run my nightly bot", "run the nightly bot", "kick off the nightly-digest bot", "bot once now", "run the bot once", "bot once"]},
    "ANSWER": {"weight": 4, "keywords": ["answer the bot", "bots answer", "bot's pending request", "bot's needs-you", "answer a needs-you", "~answer needs-you"]},
    "CHAT": {"weight": 4, "keywords": ["bots chat", "chat with the bot", "chat with my bot", "send a chat message to the bot", "bot conversation", "keep the bot thread", "~talk bot", "~chat the bot"]},
    "CHANNEL": {"weight": 4, "keywords": ["bots channel", "link the bot to", "link the bot to telegram", "link a chat channel to the bot", "bot messaging channel", "bot channel roster", "bot answers on", "manage bot channels", "~link chat"]},
    "REMEMBER": {"weight": 4, "keywords": ["bots remember", "make the bot remember", "the bot remember", "bot memory", "bot's memory", "in the bot's memory", "remember for the bot", "fact for this bot", "~bot memory", "~bot remember"]},
    "SKILL": {"weight": 4, "keywords": ["bots skill propose", "bot skill proposal", "propose a bot skill from the run", "propose a bot skill", "skill from the finished bot run", "skill from the bot run", "add a skill to my bot"]},
}

RESOURCE_MAP = {
    "RUN": ["references/run-queue-and-answer.md"],
    "ANSWER": ["references/run-queue-and-answer.md"],
    "CHAT": ["references/run-queue-and-answer.md"],
    "CHANNEL": ["references/messaging-channels.md"],
    "REMEMBER": ["references/run-queue-and-answer.md"],
    "SKILL": ["references/run-queue-and-answer.md"],
}

def discover_markdown_resources() -> set[str]:
    docs = []
    for base in RESOURCE_BASES:
        if base.exists():
            docs.extend(path for path in base.rglob("*.md") if path.is_file())
    return {doc.relative_to(SKILL_ROOT).as_posix() for doc in docs}

def _guard_in_skill(relative_path: str) -> str:
    resolved = (SKILL_ROOT / relative_path).resolve()
    resolved.relative_to(SKILL_ROOT)
    if resolved.suffix.lower() != ".md":
        raise ValueError(f"Only skill-local markdown resources are routable: {relative_path}")
    return resolved.relative_to(SKILL_ROOT).as_posix()

def select_resources_for_request(request, inventory):
    text = str(request).lower()
    selected = []
    for intent, cfg in INTENT_SIGNALS.items():
        if any(keyword in text for keyword in cfg["keywords"]):
            selected.extend(RESOURCE_MAP[intent])
    return [path for path in selected if path in inventory]

def route_resources(request):
    inventory = discover_markdown_resources()
    selected = select_resources_for_request(request, inventory)
    if not selected:
        return {"load_level": "UNKNOWN_FALLBACK", "needs_disambiguation": True, "resources": [], "checklist": UNKNOWN_FALLBACK_CHECKLIST, "suggested_fallback": DEFAULT_RESOURCE}

    loaded = []
    for relative_path in selected:
        guarded = _guard_in_skill(relative_path)
        if guarded in inventory and guarded not in loaded:
            load(guarded)
            loaded.append(guarded)
    return {"resources": loaded}
```
