# Codex CLI: how it keeps conversation history

This reads the vendor snapshot at `specs/system-skilled-bots/context/codex-main/codex-rs` only, at commit state as checked in. Everything below is cited to `file:line` inside that tree. No build, test or binary was run, so nothing here is observed behaviour. The unit of history in Codex is a **thread**, and a thread is identified by a UUID, never by a chat-app key. There is no channel adapter anywhere in the tree, so point 7 answers UNKNOWN almost in full.

## 1. Identity, start and reset

A conversation is a `ThreadId`, which wraps a `Uuid` and is generated as UUIDv7 (`protocol/src/thread_id.rs:11-32`). A second identifier, `RolloutId`, is a type alias of `ThreadId` (`protocol/src/thread_id.rs:20-25`). Their relationship is documented on the filename type: for an ordinary rollout one ID serves as both thread and rollout ID, and a reverted thread appends an underscore and a distinct rollout ID after the stable thread ID (`rollout/src/rollout_file_name.rs:10-20`).

The persisted header is `SessionMeta`. Its identity fields are `session_id` (documented as equal to the root thread's ID, `protocol/src/protocol.rs:3609-3612`), `id: ThreadId` (the stable thread ID, `protocol/src/protocol.rs:3612`), `forked_from_id` (`protocol/src/protocol.rs:3613-3614`), `parent_thread_id` (`protocol/src/protocol.rs:3622-3623`) and the two owner fields `creator_user_id` and `creator_account_id`, scoped by `account_scoped` (`protocol/src/protocol.rs:3600-3611`). `creator_account_id` is documented as never updated on resume. Those two fields are the only notion of "whose conversation this is" in the tree, and they are ChatGPT account identifiers, not channel user identifiers.

There are four ways a conversation starts (`history/src/lib.rs:712-718`, the `InitialHistory` enum): `New`, `Cleared`, `Resumed(...)` and `Forked(...)`.

Reset paths:

- **Revert** creates a brand new immutable rollout file that references a retained prefix, and the only mutable step is the SQLite rollout-path pointer for that thread (`thread-store/src/local/revert_thread.rs:14-18`). The old file stays on disk intact. The new file records the inherited prefix in `SessionMeta.history_base` (`protocol/src/protocol.rs:3667-3669`).
- **Fork** copies history into a new thread and records the parent in `forked_from_id` plus, optionally, `attached_thread` and `forked_from_ordinal_exclusive` (`protocol/src/protocol.rs:3613-3621`).
- **New context window** is a model-callable tool `new_context`, whose description is explicit that it starts a new context window and does not clear or reset environment state (`core/src/tools/handlers/new_context_window_spec.rs:6-14`). This advances a window counter rather than changing the thread identity (`core/src/state/auto_compact_window.rs:76-83`).
- A plain "new chat" is simply a new `ThreadId`, which is out of scope for this reading because it is a client decision.

There is no channel, chat id, group id or channel-user key anywhere in this identity model. `SessionSource` is a closed enum of `Cli`, `VSCode`, `Exec`, `Mcp`, `Custom(String)`, `Internal(...)`, `SubAgent(...)` and `Unknown` (`protocol/src/protocol.rs:3292-3304`), so a host embeds itself as `Custom("something")` and still gets a UUID-keyed thread.

## 2. Storage format and location

Storage is one JSONL file per rollout, plus a family of SQLite databases that index it. It is append-only in the live path and rewritten only by maintenance.

**The JSONL file.** Each line is one `RolloutLine` with `timestamp`, an optional `ordinal` and a flattened `RolloutItem` (`history/src/lib.rs:688-697`). The item is an internally tagged enum whose tag is `type`, with variants `session_meta`, `response_item`, `compacted`, `turn_context`, `token_usage_record`, `world_state`, `retained_context`, `event_msg`, `interagent_communication`, `dynamic_tools_updated`, `security_risk_score` and `realtime_item` (`history/src/rollout_payload.rs:68-96`, `history/src/lib.rs:446-473`). Response items carry their host metadata in a sibling `metadata` field rather than inside the payload (`history/src/rollout_payload.rs:76-80`).

**The path.** `$CODEX_HOME/sessions/YYYY/MM/DD/rollout-<timestamp>-<ids>.jsonl`, where the timestamp renders as `YYYY-MM-DDTHH-MM-SS` and the ids render as `thread_id` or `thread_id_rollout_id` (`rollout/src/recorder.rs:1668-1692`, `rollout/src/rollout_file_name.rs:39-74`). Archived threads live under `archived_sessions/` instead of `sessions/` (`rollout/src/lib.rs:88-89`, `rollout/src/recorder.rs:1555-1561`). `CODEX_HOME` is an environment variable, and its documented fallback is a default home directory (`utils/home-dir/src/lib.rs:6-40`).

**Append, not rewrite, in the live path.** The writer opens the file with `read(true).append(true).create(true)` (`rollout/src/recorder.rs:1708-1720`). Appends go through a bounded channel of 256 commands to a background task so I/O does not block the caller (`rollout/src/recorder.rs:1019-1035`). A per-thread writer lock and a process-scoped maintenance lock keep appends and rewrites from colliding (`rollout/src/maintenance.rs:1-51`).

**Compaction appends a record and does not delete old lines.** Compaction writes one `compacted` line whose `CompactedItem` carries `message`, an optional `replacement_history`, guardian and retained-context checkpoints, window ids, the compaction response id and resume metadata (`history/src/lib.rs:615-635`). Replay from disk uses only the newest compaction as the replay bound, and the comment states that an older compaction cannot replace history that a newer one may have changed (`core/src/session/rollout_reconstruction.rs:62-93`). So the file grows monotonically and the pre-compaction lines stay readable on disk forever.

**Rewrites that do exist.** Cold rollouts are zstd-compressed to a `.jsonl.zst` sibling after seven days, at compression level 3 (`rollout/src/compression.rs:29`, `rollout/src/compression.rs:370-373`). Readers transparently handle plain and compressed representations (`rollout/src/compression.rs:63-79`). Legacy rollout migration also publishes a replacement by rename (`rollout/src/maintenance.rs:1-8`).

**The SQLite side.** The runtime uses a fixed set of databases under the SQLite home: `state_5.sqlite`, `logs_2.sqlite`, `goals_1.sqlite`, `memories_1.sqlite`, `memories_v2_1.sqlite`, `queue_1.sqlite` and `thread_history_1.sqlite` (`state/src/sqlite.rs:50-55`, `state/src/sqlite.rs:153-161`).

- `threads` holds one row per thread with `id`, `rollout_path`, timestamps, `source`, `model_provider`, `cwd`, `title`, `sandbox_policy`, `approval_mode`, `tokens_used`, `archived`, git fields and, since later migrations, `rollout_slug`, `preview`, `thread_source`, `is_pinned`, `originator`, creator identity and section (`state/migrations/0001_threads.sql:1-25`, `state/migrations/0009_stage1_outputs_rollout_slug.sql`, `state/migrations/0030_threads_thread_source.sql`, `state/migrations/0032_threads_preview.sql`, `state/migrations/0043_threads_is_pinned.sql`, `state/migrations/0053_threads_originator.sql`, `state/migrations/0056_threads_creator_identity.sql`, `state/migrations/0045_threads_section.sql`).
- `thread_history_1.sqlite` projects the log into `thread_turns` and `thread_items`, each keyed by `(thread_id, turn_id, ...)` with a `rollout_ordinal` for page ordering, plus `thread_history_projection_state` tracking the next byte offset and ordinal to project (`state/thread_history_migrations/0001_thread_history.sql:1-38`). Items that are user messages get a partial index (`state/thread_history_migrations/0002_thread_items_item_type.sql:1-9`).
- `queue_1.sqlite` holds `queued_items` keyed by thread with a `queue_order` (`state/queue_migrations/0001_queued_items.sql:1-11`).
- `thread_read_receipts` stores unread position per thread (`state/migrations/0061_thread_read_state.sql:1-8`).

Memory lives outside the chat log entirely, as files plus its own database. The memory root is `$CODEX_HOME/memories` for v1 and a versioned directory name for v2 (`memories/read/src/lib.rs:13-15`, `protocol/src/memory_version.rs:17-21`). Inside it: `MEMORY.md` for v1, `memory_summary.md` for v2, `raw_memories.md` rebuilt from stage-1 outputs and a `rollout_summaries/` directory of one markdown file per thread (`memories/write/src/lib.rs:38-43`, `memories/write/src/storage.rs:12-92`). `stage1_outputs` in the memories database holds `thread_id`, `source_updated_at`, `raw_memory`, `rollout_summary`, `rollout_slug` and usage counters (`state/memory_migrations/0001_memories.sql:1-16`).

## 3. What reaches the model on each turn

The model request is built from the whole in-memory history vector after normalization, and the only bounded step is compaction. There is no sliding window of the last N messages.

`ContextManager::for_prompt` clones the history, runs `normalize_history`, replaces unresolvable media and projects file audio, then returns every remaining item (`core/src/context_manager/history.rs:928-952`). `normalize_history` only enforces three structural invariants: every tool call has an output, every paired output has a call, and unsupported image or audio content is stripped (`core/src/context_manager/history.rs:1395-1414`). It never drops older messages for length.

Cut points, in order of what a caller will actually hit:

- **Per tool output, live history only.** Truncation is applied when an item is recorded, using the model's truncation policy, and the comment is explicit that truncation applies only to live history while full payloads are preserved in the rollout (`core/src/context_manager/history.rs:781-787`). The default policy is 10 000 bytes (`protocol/src/openai_models.rs:1252`), and `TruncationPolicy` is either `Bytes(n)` or `Tokens(n)` (`protocol/src/protocol.rs:3913-3946`).
- **Per tool output, persisted copy.** MCP results and command output are capped at 64 KiB in durable history, command output with an explicit truncation marker (`rollout/src/policy.rs:16-20`).
- **Per user message.** One user input is capped at 1 048 576 characters (`protocol/src/user_input.rs:10-11`).
- **Per request, by compaction.** Auto-compaction fires when usage reaches the auto-compact limit, which defaults to 90 percent of the resolved context window and is clamped down if a configured limit is lower (`protocol/src/openai_models.rs:581-592`, `core/src/session/context_window.rs:63-84`). Two independent caps apply: the buffered auto-compact limit, and the model's full context window scaled by `effective_context_window_percent` (`core/src/session/context_window.rs:86-96`, `core/src/session/context_window.rs:108-113`). A separate post-turn threshold can also trigger compaction (`core/src/session/context_window.rs:114-120`). The scope is configurable between total active tokens and tokens added after the current window's prefix (`core/src/session/context_window.rs:64-84`).

**What compaction produces.** The compaction prompt is a handoff instruction: progress and key decisions, important context and constraints, what remains, critical data and references (`prompts/templates/compact/prompt.md:1-9`). The prompt can be overridden per configuration, and the model's reply is prefixed with a fixed marker that later lets the code recognise a summary rather than a real user message (`core/src/compact.rs:127-133`, `prompts/templates/compact/summary_prefix.md:1`, `core/src/compact.rs:655-657`).

The replacement history is built as follows (`core/src/compact.rs:748-866`):

1. Every item pinned as always-retained is selected, which is driven by a `retain_across_windows` flag in the item metadata (`history/src/lib.rs:350-354`, `core/src/compact.rs:756-762`).
2. Recent user messages are then walked newest-first and kept until a budget of 20 000 tokens is exhausted (`core/src/compact.rs:70`, `core/src/compact.rs:763-777`). A message that does not fit is kept as empty or text-only content, truncating its text parts to the remaining budget and dropping its non-text parts, and its harness metadata is marked incomplete (`core/src/compact.rs:785-847`).
3. The summary is pushed last, as a `user`-role item with content kind `compaction_summary` (`core/src/compact.rs:856-865`, `core/src/context/compaction_summary.rs:21-40`). The summary text itself is not length-capped in this path, only the retained user messages are.
4. Canonical initial context is re-injected at the boundary before the last real user message, or before the summary or compaction item when no real user message survives (`core/src/compact.rs:684-734`, `core/src/compact.rs:108-121`).

So "how many past messages" has no fixed number. It is every item since the last compaction, minus normalized-out items, with a per-tool-output byte cap, replaced wholesale once the window crosses its limit.

**Memory kept apart from the chat log.** Memory is not a hidden message array. It is a folder of markdown files that the model reads with its own tools under a `memories` namespace (`ext/memories/src/lib.rs:17-22`, `memories/read/src/usage.rs:30-47`). The only memory content injected into instructions is `memory_summary.md`, truncated to 2 500 tokens and rendered into the developer instructions with the base path (`ext/memories/src/prompts.rs:33-64`, `ext/memories/src/lib.rs:18`). A dedicated `MemoryContextFragment` caps any memory instruction or extraction evidence at 8 900 bytes (`core/src/context/memory.rs:10-46`). Consolidation runs as its own thread source (`protocol/src/protocol.rs:3310-3329`) and is bounded by `max_raw_memories_for_consolidation`, defaulting to 256 and clamped to the range 1 to 4096 (`config/src/types.rs:64-67`).

## 4. Concurrency

Codex distinguishes three arrivals while a reply is running: steer into the live turn, queue for the next turn or replace the turn outright. It never merges two messages into one.

**Steer.** `start_or_steer_turn` starts a turn when idle and steers when a turn is active (`core/src/codex_thread.rs:667-681`). The result type makes the three outcomes explicit: `Started`, `Steered` or `NotSubmitted { reason }` (`protocol/src/turn_input.rs:336-355`). Steering is refused with a specific reason: `NoActiveTurn`, `ExpectedTurnMismatch`, `ActiveTurnNotSteerable`, `ActiveTurnOutputSchemaMismatch`, `NotIdle`, `PendingTriggerTurn`, `PlanMode`, `Superseded` or `ServerDraining` (`protocol/src/turn_input.rs:381-411`). A dedicated `steer_turn` will not create a turn at all (`core/src/codex_thread.rs:873`).

**Does the running reply see the later message.** Yes, on its next model step. Pending input is drained into history before the next model request is built (`core/src/session/turn.rs:545-560`), and the drain is only suppressed while the fresh turn input is still being sampled, or after an auto-compaction while a continuation is pending (`core/src/session/turn.rs:436`, `core/src/session/turn.rs:545-556`, `core/src/session/turn.rs:1009`). Steering therefore appears as a new input item inside the same turn, before the following sampling call, and not inside the response that was already streaming.

Whether the in-flight request is also cancelled depends on a feature flag. When `InstantInterrupt` is enabled, a turn-scoped preempt token is created and `watch_user_input` cancels the current sampling request as soon as a user message is pending (`core/src/session/step_context.rs:53-54`, `core/src/session/mod.rs:5059-5063`, `features/src/lib.rs:290-291`, `core/src/session/input_queue.rs:423-444`). Without it, the message waits in the queue for the next step. When several kinds of input are pending together, steering outranks mailbox delivery (`core/src/session/input_queue.rs:124-131`).

**Replace.** Starting a task through `spawn_task` first aborts every running task with `TurnAbortReason::Replaced` (`core/src/tasks/mod.rs:301-308`). That is the hard preemption path, used when a caller wants a new turn rather than a steer.

**Durable queue.** For messages that arrive while no turn is running and the caller does not want a steer, there is a persisted per-thread queue. `QueueStore` gives `enqueue`, `list_page`, `update`, `delete` and an atomic `reorder` (`thread-store/src/queue_store.rs:11-35`), the table keeps a `queue_order` (`state/queue_migrations/0001_queued_items.sql:1-11`), and the cap is 100 items per thread (`state/src/lib.rs:127`). Dispatch is a lifecycle hook: on thread idle the extension drains the queue, but it returns early when the idle cause was `Interrupted` (`ext/queue/src/service.rs:658-675`). There is also a CLI surface for it, `codex queue --thread <id> --message <text> [--resume]` (`cli/src/main.rs:205-206`, `cli/src/queue_cmd.rs:17-36`).

## 5. Retention, privacy and deletion

**Expiry.** No expiry exists for threads or rollout files. A targeted search for session pruning or rollout expiry found nothing. The only time-based cleanups in the tree are for other artifacts: the log database keeps 10 days and a 64 MiB budget with progressive halving (`state/src/runtime/logs_maintenance.rs:11-12`, `state/src/runtime/logs_maintenance.rs:77-95`), and memory extension resources keep 14 days (`memories/write/src/lib.rs:45-48`). Cold rollouts are compressed, not removed (`rollout/src/compression.rs:370-371`).

**Size caps.** Per user input 1 048 576 characters (`protocol/src/user_input.rs:11`). Per tool output 10 000 bytes in live history (`protocol/src/openai_models.rs:1252`) and 64 KiB in the persisted copy (`rollout/src/policy.rs:17-18`). Queue at 100 items (`state/src/lib.rs:127`). Listing scans stop at 10 000 files and report `reached_scan_cap` (`rollout/src/list.rs:151`, `rollout/src/list.rs:52-62`). There is no cap on rollout file size or on the number of rollouts.

**Redaction.** I found no redaction of message or tool content on the way to disk. The one sanitisation in the storage path is git remote URLs, whose credentials are removed before being stored as `SanitizedGitUrl` (`protocol/src/sanitized_git_url.rs:11-13`, `protocol/src/protocol.rs:3963-3979`). Whether some upstream layer redacts secrets before the item reaches persistence is UNKNOWN from this tree.

**Deletion.** `codex delete <session> [--force]` (`cli/src/main.rs:406-413`) goes through the `thread/delete` request (`app-server/src/request_processors/thread_delete.rs:1-118`), which resolves the spawn subtree, refuses to delete an ephemeral thread, requires saved side chats to be owned by this thread, and then calls the local store. The store takes per-thread lifecycle and writer locks, scans a rollout reference index, refuses while attached children exist or while any other rollout references the history, then deletes each rollout and finally the state rows (`thread-store/src/local/delete_thread.rs:149-207`). The state-side delete removes logs, queued items, versioned memory, goals, dynamic tools, spawn edges, model ids, read receipts and the thread row, and it comments that spawn edges and thread rows go last so a failed delete can be retried (`state/src/runtime/threads.rs:1201-1261`).

**Archive instead of delete.** `codex archive` and `codex unarchive` move a thread between the active and archived collections (`cli/src/main.rs:213-221`), which is a listing and layout concern rather than a data change.

**No persist at all.** `codex exec --ephemeral` runs without writing session files to disk (`exec/src/cli.rs:71-73`), and `thread/start` accepts an `ephemeral` flag (`app-server-protocol/src/protocol/v2/thread.rs:123`). Ephemeral threads are rejected by several stateful operations, for example goals (`app-server/src/request_processors/thread_goal_processor.rs:334`).

**Forget / reset.** `MEMORY.md` and `memory_summary.md` can be cleared through `clear_memory_roots_contents` (`memories/write/src/lib.rs:25-27`, `memories/write/src/control.rs:60`). Conversation-level reset is revert or fork, described in point 1. There is no per-message delete and no surgical edit of history.

**Export.** The TUI exports a thread transcript as Markdown to the clipboard or a file, with a replace-file conflict path (`tui/src/app/transcript_export.rs:1-40`, `tui/src/app_event.rs:261-265`).

## 6. Listing, search and resume

**Listing.** `ThreadsPage` returns items newest-first with an opaque cursor, the number of files scanned and a `reached_scan_cap` flag (`rollout/src/list.rs:52-70`). Two backends exist: SQLite when the state database is available, and a file scan fallback over `sessions/` by date directories or over the flat `archived_sessions/` (`rollout/src/recorder.rs:1555-1561`). The fallback search only filters on the sidecar thread title, and a comment notes this keeps pagination identical whether or not the state DB is present (`rollout/src/recorder.rs:1642-1660`).

**Thread names.** Names live in an append-only sidecar, `session_index.jsonl`, with a `.lock` sibling. The comment states updates are append-only and the most recent entry wins, and consumers scan from the end (`rollout/src/session_index.rs:1-33`, `rollout/src/session_index.rs:35-90`).

**Full-text search.** Search is a line-level scan of the rollout JSONL files, using a case-insensitive escaped literal regex over each raw line, honouring plain and compressed forms (`rollout/src/search.rs:54-60`, `rollout/src/search.rs:291-312`). Snippets are then extracted only from user and agent message items (`rollout/src/search.rs:319-340`). The richer `thread/search` protocol adds a search term, cursor, sort key and sort direction, source and archive filters, and returns a thread plus a snippet (`app-server-protocol/src/protocol/v2/thread.rs:1589-1698`). There are also occurrence-level search methods with text ranges (`app-server-protocol/src/protocol/v2/thread.rs:1750-1793`).

**Resume and crash recovery.** `codex resume` and `codex exec resume` both exist (`cli/src/main.rs:203-204`, `exec/src/cli.rs:206-207`), as does `codex fork` (`cli/src/main.rs:223-224`, `exec/src/cli.rs:209-210`). Resume builds `InitialHistory::Resumed` from the stored thread plus its rollout path (`core/src/thread_manager.rs:3462-3480`), then replays the rollout to rebuild history, window state and the various checkpoints (`core/src/session/rollout_reconstruction.rs:8-32`).

Crash tolerance is deliberate and cheap to imitate:

- The reader skips lines that fail JSON parsing or item decoding, counting them, and only fails on a file with no non-empty line at all (`rollout/src/recorder.rs:1128-1188`).
- The tail-oriented reader ends at the last complete newline, so a half-written final record is excluded rather than misparsed (`thread-store/src/local/original_history.rs:1-2`, `thread-store/src/local/original_history.rs:152-166`).
- The reverse JSONL scanner reports `Parsed` or `Rejected` per record instead of aborting (`rollout/src/reverse_jsonl_scanner.rs:11-21`).
- Corrupt SQLite files are moved aside into `db-backups/` and rebuilt, one database at a time, so the others keep their data (`state/src/runtime/recovery.rs:1-10`, `state/src/runtime/recovery.rs:17`).

**Iteration ordinals.** Records carry an optional `ordinal` and the crate exposes helpers to stamp and continue them, which is what makes a byte offset or ordinal a stable resume cursor (`history/src/lib.rs:688-697`, `rollout/src/lib.rs:41-44`, `rollout/src/ordinal.rs:1-131`).

## 7. Chat channels: Telegram, Slack, Signal, WhatsApp, Discord

UNKNOWN, and in fact absent. A case-insensitive search for `telegram`, `discord`, `whatsapp` and Signal across all `.rs`, `.toml` and `.md` files under `codex-rs` returned zero matches. Slack appears only as an MCP app connector used to search Slack messages, for example in tool catalogue tests (`tools/src/tool_discovery_tests.rs:30-36`) and connector policy tests (`connectors/src/app_tool_policy_tests.rs:326`). No code in this tree receives or sends a chat-platform message.

Concretely, the following have no representation in this tree:

- A channel-thread id such as a Telegram topic or a Slack thread timestamp. Thread identity is always a UUID (`protocol/src/thread_id.rs:11-32`).
- A group chat. There is a multi-agent `InterAgentCommunication` item (`history/src/lib.rs:473`) and an agent message board, but no chat-group concept.
- Message edits. History items are immutable once appended and the only rewrite is a whole-file maintenance rewrite.
- Deleted-message tombstones. Deletion is whole-thread only (`thread-store/src/local/delete_thread.rs:149-207`).

The single extension point is `SessionSource::Custom(String)` (`protocol/src/protocol.rs:3292-3304`). The tree already uses it for host embeddings: `INTERACTIVE_SESSION_SOURCES` lists `Cli`, `VSCode`, `Custom("atlas")` and `Custom("chatgpt")` (`rollout/src/lib.rs:90-97`), and host tests use `Custom("host")` and `Custom("codex-cloud-agent")` (`core/tests/suite/guardian_host.rs:94`, `core/tests/suite/guardian_automation_metrics_tests.rs:31`). A messaging bridge would have to own the channel-to-thread mapping itself.

## License

The root license file is `specs/system-skilled-bots/context/codex-main/LICENSE`, 201 lines, Apache License 2.0. There is no separate LICENSE inside `codex-rs`. Apache 2.0 permits reuse and reimplementation with attribution and the usual notice and change requirements, and it is compatible with a reimplementation in another language as long as attribution is kept.

Pieces small enough to reimplement from the ideas rather than by copying code:

- The filename grammar, 87 lines including the parser and renderer, is the cheapest thing to re-derive: timestamp prefix, dash, thread id, optional underscore rollout id, `.jsonl` suffix (`rollout/src/rollout_file_name.rs:39-74`).
- The append-only name sidecar, 364 lines, whose whole idea is one JSON object per line plus a lock file and newest-wins resolution (`rollout/src/session_index.rs`).
- The trailing-partial-line rule, 165 lines in the scanner plus a 15 line `complete_end` helper, which is a backwards scan for the last newline (`rollout/src/reverse_jsonl_scanner.rs`, `thread-store/src/local/original_history.rs:152-166`).
- The item-type policy that decides what is worth persisting, 298 lines, which is a match returning either persist, persist truncated or drop (`rollout/src/policy.rs`).
- The memory artifact layout, 242 lines: one `raw_memories.md` rebuilt from rows plus one markdown file per thread in `rollout_summaries/` (`memories/write/src/storage.rs`).
- The compaction prompt and summary marker are 9 and 1 lines (`prompts/templates/compact/prompt.md`, `prompts/templates/compact/summary_prefix.md`).

Pieces to imitate at a distance rather than reimplement line by line, because most of their bulk is vendor protocol types and retry plumbing: the 2 257 line recorder, the 1 448 line file compression worker, the 995 line compaction task and the 891 line thread-history projection.

## What fits a file-based orchestrator of headless CLI runs

The transferable core is small and needs no server.

**One append-only JSONL per conversation, with a filename that carries identity.** The grammar at `rollout/src/rollout_file_name.rs:62-74` and the date-sharded path at `rollout/src/recorder.rs:1668-1684` together give a directory of conversation logs that can be listed by `readdir` alone, with no index needed to answer "which conversations exist" and no lock needed to write.

**Compaction as an appended record, not a rewrite.** The single most valuable pattern here is that compaction never edits history. It appends one `compacted` record that carries a summary plus a bounded replacement slice, and replay starts from the newest such record (`history/src/lib.rs:615-635`, `core/src/session/rollout_reconstruction.rs:62-93`). A file-based orchestrator gets crash safety, an audit trail and cheap resume from one decision, and the replay rule is three lines: find the last `compacted` line, start there.

**A tri-state reply to a message that arrives mid-run.** Steer, queue or reject, with a named reason, is the right contract for a channel bridge (`protocol/src/turn_input.rs:336-355`, `protocol/src/turn_input.rs:381-411`). The queue cap of 100 and the "dispatch on idle, skip when interrupted" rule (`state/src/lib.rs:127`, `ext/queue/src/service.rs:658-675`) are two lines of policy each and remove the hardest failure mode, which is a bridge that replays a message into a run that was cancelled.

**Durable queue in the same SQLite file as the thread index.** One table with `(thread_id, queue_order)` and one revision trigger gives crash-safe ordering without a broker (`state/queue_migrations/0001_queued_items.sql:1-11`, `state/queue_migrations/0002_queued_thread_revisions.sql:1-34`). If a bot runs as a fresh process per message this is the whole concurrency story.

**Memory as markdown read on demand, not as hidden history.** `memory_summary.md` plus `raw_memories.md` plus per-thread summaries under `rollout_summaries/` (`memories/write/src/lib.rs:38-43`) costs a directory and gives a bot memory that survives a reset of the chat log, and the 2 500 token summary injection (`ext/memories/src/prompts.rs:33-64`) is the only prompt cost.

**Deletion that refuses to orphan.** The reference-index and attached-child checks before deleting a rollout (`thread-store/src/local/delete_thread.rs:149-207`) are worth copying in spirit even in a much smaller system, because a forked or reverted conversation shares a prefix with its parent and a naive unlink breaks the parent's replay.

**What does not transfer.** The whole channel layer does not exist here, so a Telegram or Slack bridge has to invent thread mapping, group handling, edit handling and deleted-message handling with no reference implementation in this tree. The `thread_history_1.sqlite` projection, the ~1 400 line compression worker and the multi-window auto-compaction state machine are all optimisations for a long-lived daemon and are avoidable for a process-per-message orchestrator that can afford to rescan a JSONL file.

## Files searched

Crates read in full or in the cited regions, all under `specs/system-skilled-bots/context/codex-main/codex-rs`:

- `rollout/src/`: `lib.rs`, `config.rs`, `recorder.rs`, `rollout_file_name.rs`, `ordinal.rs`, `policy.rs`, `maintenance.rs`, `compression.rs`, `compression/blocking_reader.rs`, `list.rs`, `search.rs`, `session_index.rs`, `reverse_jsonl_scanner.rs`, `state_db.rs`, `rollout_reference_index.rs`, `writer_lock.rs`, `model_context.rs`, `metadata.rs`.
- `history/src/`: `lib.rs`, `rollout_payload.rs`, `compaction_checkpoint.rs`, `compaction_resume_metadata.rs`.
- `state/src/`: `lib.rs`, `sqlite.rs`, `runtime.rs`, `runtime/recovery.rs`, `runtime/threads.rs`, `runtime/logs_maintenance.rs`, `runtime/queued_items.rs`, `runtime/memories.rs`, `paths.rs` and the `migrations/`, `thread_history_migrations/`, `queue_migrations/` and `memory_migrations/` directories.
- `core/src/`: `compact.rs`, `compact_token_budget.rs`, `context/compaction_summary.rs`, `context/memory.rs`, `context_manager/history.rs`, `context_manager/normalize.rs`, `session/mod.rs`, `session/turn.rs`, `session/turn_context.rs`, `session/step_context.rs`, `session/context_window.rs`, `session/input_queue.rs`, `session/rollout_reconstruction.rs`, `session/compaction_replacement.rs`, `session/sampling_interrupt.rs`, `state/auto_compact_window.rs`, `tasks/mod.rs`, `tasks/admission.rs`, `thread_manager.rs`, `codex_thread.rs`, `tools/handlers/new_context_window_spec.rs`, `session/session.rs`.
- `thread-store/src/`: `lib.rs`, `queue_store.rs`, `store.rs`, `local/delete_thread.rs`, `local/revert_thread.rs`, `local/original_history.rs`, `local/thread_history.rs`, `local/read_thread.rs`.
- `protocol/src/`: `protocol.rs`, `thread_id.rs`, `turn_input.rs`, `user_input.rs`, `openai_models.rs`, `rollout.rs`, `memory_version.rs`, `sanitized_git_url.rs`, `items.rs`.
- `memories/read/src/`: `lib.rs`, `usage.rs`, `citations.rs`. `memories/write/src/`: `lib.rs`, `storage.rs`, `control.rs`, `start.rs`, `phase1.rs`, `phase2.rs`, `prompts.rs`, `rollout_input.rs`.
- `ext/memories/src/`: `lib.rs`, `prompts.rs`. `ext/queue/src/`: `lib.rs`, `service.rs`.
- `app-server/src/request_processors/`: `thread_delete.rs`, `thread_queue_processor.rs`, `thread_goal_processor.rs`. `app-server-protocol/src/protocol/v2/thread.rs`, `app-server-protocol/src/protocol/common.rs`, `app-server-protocol/src/export.rs`.
- `cli/src/`: `main.rs`, `queue_cmd.rs`, `migrate_rollouts.rs`, `doctor/thread_inventory.rs`, `doctor.rs`. `exec/src/`: `cli.rs`, `remote.rs`.
- `tui/src/`: `app/transcript_export.rs`, `app_event.rs`, `resume_picker.rs`, `named_session_lookup.rs`.
- Supporting crates: `config/src/types.rs`, `config/src/config_toml.rs`, `features/src/lib.rs`, `prompts/src/compact.rs`, `prompts/templates/compact/prompt.md`, `prompts/templates/compact/summary_prefix.md`, `utils/home-dir/src/lib.rs`, `utils/output-truncation/src/`, `tools/src/tool_discovery_tests.rs`, `connectors/src/app_tool_policy_tests.rs`, `state/queue_migrations/`, `state/migrations/`.

Negative searches, run over the whole `codex-rs` tree, returning no matches: `telegram`, `discord`, `whatsapp`, `signal-cli`, `matrix-bot`, `irc client` and combined searches for rollout or session expiry and pruning.
