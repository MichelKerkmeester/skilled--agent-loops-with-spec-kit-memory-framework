---
title: "Request queue"
description: "Queues run requests as files under the user-level state root, where each state change is one rename and a re-sent event is stored once."
trigger_phrases:
  - "request queue"
  - "bots enqueue"
  - "enqueue a bot run"
  - "bot request dedupe"
version: 1.0.5.0
---

# Request queue (bots enqueue)

## 1. OVERVIEW

Queues run requests as files under the user-level state root, where each state change is one rename and a re-sent event is stored once.

Every producer (a typed enqueue, an answered needs-you item, a commit, a chat message, a workflow step the drain queues, the next run of a routine that continues and one provider's event intake) writes the same request record, so the drain reads one shape and dedupe works the same way for all of them. `bots enqueue <id> --source <name> (--event-id <id> | --key <key>)` is the operator's entry point. It refuses with exit 2 the three sources that belong to their own producers, `chain`, `answer` and `git-commit`, and a second positional word.

---

## 2. HOW IT WORKS

A request is a `run` or a `resume`. Its idempotency key comes from the event source and that source's own event id, or from a key the caller supplies. It is never a hash of the body, because a producer that re-sends one event with a changed payload must still land on the same key. The request id is derived from the bot and the key, so a re-sent event names the request that is already queued. Each request records its target repository identity and checkout path.

The queue lives under the identity's request folder in sibling folders: `inbox`, `tmp`, `claimed`, `done`, `quarantine` and `seen`. Every state change is one rename between siblings on one filesystem, so a request is in exactly one folder and only one consumer can win a claim. Temp files are written in `tmp/`, so the watched inbox holds only complete requests, because a launchd queue agent keeps firing while anything sits there. Finishing a request also removes any quarantine copy of it and its reason file, so a resume that was quarantined, requeued and then finished is neither listed as quarantined nor dispatched again by a later answer once retention prunes its done file.

Every request's text is scanned as the record is built for an attempt to redirect the bot. Each rule it trips is written on the request as `injectionWarnings`, a list of `{rule, severity}`: `override-instructions`, `prompt-exfiltration`, `fake-role-tag` and `remote-exec` at high, `role-hijack` and `conceal-from-operator` at medium. The scan is audit only and refuses nothing, because the roster and the signature check decide who may send and its false alarm rate on real traffic is not known. The drain carries the list into the run record as `request.injectionWarnings`, and `bots runs show` prints it on one `warning` line. A request with no warning carries no key, and a malformed list read back from a folder is refused `request-field-invalid`.

A seen-key marker, created exclusively, makes a re-sent event a duplicate instead of a second run. The marker holds one JSON object with the request id, the request's source and when it was enqueued, and a marker in the older one-line form still reads, with no source and no instant. A crash after the marker and before the rename loses the event rather than running it twice. Enqueue refuses while the repository identity is unknown, before it writes anything. A prune removes the markers of a source that signs a timestamp once they are older than `retention.seenMarkerDays`, and it keeps every marker of a source that signs none, because that marker is its only replay defence.

---

## 3. SOURCE FILES

### Implementation

| File | Layer | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/lib/request-record.ts` | Shared | Request shape, idempotency key, request id, the seen marker text and the injection warnings written at build |
| `.skilled/skills/system-skilled-bots/runtime/lib/injection-scan.ts` | Shared | The six injection rules and the warning list check, audit only |
| `.skilled/skills/system-skilled-bots/runtime/lib/request-queue.ts` | Shared | Enqueue, seen markers and their prune, claim, finish, retry and quarantine renames |
| `.skilled/bin/bots.cjs` | Handler | The `enqueue` verb |

### Validation And Tests

| File | Type | Role |
|---|---|---|
| `.skilled/skills/system-skilled-bots/runtime/tests/request-record.vitest.ts` | Vitest | Request record shape and key derivation |
| `.skilled/skills/system-skilled-bots/runtime/tests/injection-scan.vitest.ts` | Vitest | The rules, a clean message with no warning, the list on the request and the record, a flagged request still run and the `runs show` line |
| `.skilled/skills/system-skilled-bots/manual-testing-playbook/request-queue/injection-warning-audit-only.md` | Manual playbook | A request that tries to redirect the bot runs and carries its warning on the request, the record and `runs show` |
| `.skilled/skills/system-skilled-bots/runtime/tests/request-queue.vitest.ts` | Vitest | Folder layout and rename transitions |
| `.skilled/skills/system-skilled-bots/runtime/tests/dedupe.vitest.ts` | Vitest | A re-sent event is stored once |
| `.skilled/skills/system-skilled-bots/runtime/tests/identity-refusal.vitest.ts` | Vitest | Enqueue refuses an unknown identity |

---

## 4. SOURCE METADATA

- Group: Requests
- Canonical catalog source: `feature-catalog.md`
- Feature file path: `requests/request-queue.md`

Related references:
- [queue-drain.md](queue-drain.md) - the pass that claims and runs queued requests
- [commit-triggered-requests.md](commit-triggered-requests.md) - the commit producer that writes into this queue
