# Iteration 3: Nearest-spec resolution in monorepos and git-revision spec diff

## Focus

Key Question 3: what do specloop's nearest-spec resolution in monorepos and git-revision spec diff offer that system-spec-kit's folder routing, trigger index, continuity and handover lack? Evidence reused: `find_root`/`missing_spec`/`top_of` (cli.py:87-112), `relative_spec`/`revision_text`/`side` (cli.py:590-615), `diff`/`changed_lines` (cli.py:630-656), diff command wiring (cli.py:928-930). Comparison surfaces: folder-routing.md (routing + alignment scoring), memory-system.md (trigger index, lookup exit behavior, anchors), track-roots.mjs (`resolveSpecsRoot`), repo-era.mjs (corpus enumeration), changelog v2.7.1.0 (CI changed-packet gate).

## Actions Taken

1. Read specloop `find_root`/`missing_spec`/`top_of` (cli.py:1-140) — nearest-spec resolution and miss-time repo-wide inventory.
2. Read specloop `relative_spec`/`revision_text`/`side`/`defined` (cli.py:575-634) — git-revision side resolution with verification guard.
3. Read specloop `changed_lines`/`diff` (cli.py:630-656) and diff parser wiring (cli.py:928-930, 958-959).
4. Read system-spec-kit folder-routing.md (full) — routing flow, alignment scoring, error listing.
5. Read system-spec-kit memory-system.md (full) — trigger index lookup contract, anchors, continuity ladder.
6. Read track-roots.mjs `resolveSpecsRoot` (427-439) and commit-view machinery (readCommitTracks, 326-359) — the existing CWD walk-up granularity and git-object reading.
7. Read repo-era.mjs specRootsFor (96-142) — existing packet enumeration capability.
8. Grepped system-spec-kit for `git diff|git show|rev-parse|revision diff` — checked for any existing revision-diff capability; confirmed only infra uses.
9. Read changelog v2.7.1.0.md:310-349 — the changed-packet gate ("lists changed packets with `git diff -z`") is a CI folder listing, not a content diff.

## Findings

1. **specloop's nearest-spec resolution is a deterministic CWD walk-up bounded by the git toplevel, with a repo-wide inventory on miss.** `find_root` walks `Path.cwd()` and every parent looking for `docs/spec.json`, stopping at the git toplevel; `missing_spec` falls back to `git ls-files -co --exclude-standard -- "*/docs/spec.json"` and prints every spec in the repository with a path relative to the caller's CWD, plus a hint to run inside one of those folders. Zero config, no index to rebuild, no freshness failure mode, works from a cold clone. system-spec-kit's only CWD walk-up is `resolveSpecsRoot` (track-roots.mjs:427-439), which stops at the `specs/` root — not at a packet — and serves track-root tooling, not routing. Packet-level routing is explicit CLI argument (authoritative) -> user prompt -> keyword-overlap alignment scoring with three tiers (folder-routing.md §2-4). There is no packet-granularity "nearest spec from here" primitive anywhere in the routing, lookup, or continuity path. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:92-112] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/track-roots.mjs:427-439] [SOURCE: .skilled/skills/system-spec-kit/references/structure/folder-routing.md:53-58]

2. **specloop's git-revision spec diff is semantic and node-key-based, with field-level was/now.** `diff` keys nodes by path (`key`), prints `+` added / `~` changed / `-` removed, and `changed_lines` emits per-field "was/now" pairs for title, description, text and tests, plus the proposal state. `side` accepts, in order: nothing (working tree), a directory (checkout folder), a file, or a git revision; `revision_text` verifies the revision with `git rev-parse --verify --quiet <rev>^{commit}` before `git show <rev>:<path>`, where the path is the spec file relative to the repository toplevel (`relative_spec`). Default is HEAD -> working tree. The default makes "what changed in the spec since the last commit" a one-command question. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:641-656] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:595-615]

3. **system-spec-kit has no semantic packet-state diff across git revisions, and nothing close.** A grep of the whole skill for `git diff|git show|rev-parse|revision diff` returns only infrastructure uses: hook working-dir guards, deploy-mcp.sh name-only path listings, create.sh/archive.sh root detection, and the CI changed-packet gate, which "lists changed packets with `git diff -z`" (changelog v2.7.1.0.md:329) — a folder-name listing for CI annotations, not a content diff. The pre-push gate does read commit views of tracks (readCommitTracks), but it compares declared children_ids against tree contents, not document state. Meanwhile the anchor grammar (exact `<!-- ANCHOR:id -->` / `<!-- /ANCHOR:id -->` pairs, memory-system.md §5) gives a natural field-level unit a spec-aware diff could diff, and the continuity writer already refreshes `_memory.continuity` on save — so a "since HEAD" diff would have real inputs but does not exist. [SOURCE: .skilled/skills/system-spec-kit/changelog/v2.7.1.0.md:329] [SOURCE: .skilled/skills/system-spec-kit/references/memory/memory-system.md:116-149] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/track-roots.mjs:326-359]

4. **Adopt: a nearest-packet resolution primitive as a fallback — never as the router.** specloop's model works because one git subtree holds exactly one `docs/spec.json`; Skilled holds many packets per track and many tracks under one `specs/` root, so "nearest packet from CWD" is ambiguous at the repo root, which is the common CWD. The primitive's real value is (a) miss-time candidate listing and (b) non-interactive leaf dispatch — subagents and fan-out lineages that cannot ask, exactly the situation this run is in. The authoritative router stays the explicit target / Gate 3 answer (folder-routing.md §2: "explicit target... always wins"). Implementation is cheap: extend `resolveSpecsRoot`'s walk-up (track-roots.mjs:427-439) one level further to the nearest folder with `spec.md`, reusing its git-top resolution. [SOURCE: .skilled/skills/system-spec-kit/references/structure/folder-routing.md:53-58] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/lib/track-roots.mjs:427-439] [INFERENCE: based on finding 1 and the repo layout observed at specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research]

5. **Adopt: repo-wide spec inventory on miss, exposed in the lookup path.** specloop's `git ls-files -co --exclude-standard` pattern (cli.py:108) is cheap, portable and tracks untracked files too. system-spec-kit already lists available folders in the continuity-save error path (folder-routing.md §11) and can enumerate every packet via the corpus walker (repo-era.mjs specRootsFor), but the Gate 1 trigger lookup exits `1` with an empty result and no candidates (memory-system.md §3: "Reading stdout alone cannot tell 1 from 2"), so a miss tells the agent nothing about where the spec actually lives. Exposing the existing inventory as the miss-time message closes that gap at near-zero cost — the data and the walker exist; only the lookup-miss rendering is missing. [SOURCE: .skilled/skills/system-spec-kit/references/structure/folder-routing.md:479-486] [SOURCE: .skilled/skills/system-spec-kit/references/memory/memory-system.md:87-94] [SOURCE: .skilled/skills/system-spec-kit/runtime/cli/spec/repo-era.mjs:96-142] [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:104-112]

6. **Not to adopt: (a) CWD-based resolution as the authority, (b) proposal-state mixing in the diff, (c) the single-file JSON diff shape.** (a) Per finding 4 — deterministic CWD routing would silently misroute in a multi-track monorepo; the session-scoped explicit answer must keep precedence. (b) specloop's diff prints pending proposal state ("proposal now: ...", cli.py:637) because its spec file mixes pending change state into the living spec; system-spec-kit separates pending work into tasks.md, and a diff that mixed plan state with applied state would conflate intent with reality — any adopted diff must compare applied state between committed revisions only. (c) the diff operates on one JSON document keyed by path; a packet is a folder of documents (spec/plan/tasks/acceptance-criteria/decision-record), so the unit must be per-document or per-anchor, where the anchor grammar (memory-system.md §5) is the field-level analog of specloop's was/now. Any adoption must also keep the `rev-parse --verify` guard — an unverified `git show` is the failure mode the guard exists to prevent. [SOURCE: /private/tmp/claude-501/-Users-michelkerkmeester-MEGA-Development-Skilled/e3296234-54dc-4c25-9de9-b889180d1a51/scratchpad/specloop-src/specloop_cli/cli.py:630-638] [SOURCE: .skilled/skills/system-spec-kit/references/memory/memory-system.md:116-149] [INFERENCE: based on findings 2, 3 and the packet layout at specs/system-speckit/spec-authoring-and-continuity/008-specloop-learnings-research]

## Questions Answered

- What do specloop's nearest-spec resolution in monorepos and git-revision spec diff offer that system-spec-kit's folder routing, trigger index, continuity and handover lack? — answered: (1) a deterministic packet-granularity nearest-spec primitive bounded by the git toplevel (system-spec-kit's walk-up stops at the specs root); (2) a repo-wide spec inventory rendered on miss (the lookup miss path returns nothing); (3) a semantic, verified git-revision diff of spec state (system-spec-kit has only a CI-level changed-folder listing). Adoption boundaries: primitive as fallback only; diff on applied state, per-document/per-anchor, never proposal-state.

## Questions Remaining

- Which specloop mechanisms could become new or stronger validate.sh rules (for example checked definitions or verified behavior-to-test links), and at what cost? (Key Question 4)
- Which specloop mechanisms should Skilled NOT adopt, and why? (Key Question 5 — partially pre-answered by the per-iteration "not to adopt" sections; full synthesis pending)

## Ruled Out

- Reading `lookup-trigger-index.mjs` source: its miss behavior (exit 1, empty output) and exit taxonomy are already specified in memory-system.md §3; a source read would add no evidence for this question.
- Reading the remaining specloop cli.py ranges (299-575, 739-855): the diff machinery (575-656), resolution (87-112) and parser wiring (855-965) are fully captured by the reads above; the middle ranges serve `propose`/`todo`/`export` (Key Questions 2 and 4 territory, already covered or deferred).

## Edge Cases

- Ambiguous input: none — the focus named its evidence anchors and both mechanisms were read directly.
- Contradictory evidence: none — the changelog "lists changed packets with `git diff -z`" hit was checked and resolved: it is a CI folder listing, not a content diff (finding 3).
- Missing dependencies: none — all sources readable.
- Partial success: none.

## Assessment

- New information ratio: 0.83 (4 of 6 findings fully new; findings 4 and 6 are partially new adoption judgments extending findings 1-3)
- Questions addressed: 1 (Key Question 3)
- Questions answered: 1 (Key Question 3)

## Reflection

- What worked and why: reading the resolution and diff machinery as complete function units (find_root/missing_spec; relative_spec/revision_text/side/diff together) made the mechanism concrete in two reads; the negative claim (no revision diff) was verified by grep before asserting, which is what kept finding 3 honest — the one `git diff` hit in the changelog could have flipped it.
- What did not work and why: nothing failed; the deliberate skip (lookup-trigger-index.mjs source) was covered by memory-system.md's explicit exit contract.
- What I would do differently: the next iteration (Key Question 4) should read `validator-registry.json` directly rather than grep it for ids — the strategy's exhausted-approaches note from iteration 1 says the file uses a different schema, and a direct read is the same cost.

## Recommended Next Focus

Key Question 4: which specloop mechanisms could become new or stronger validate.sh rules (checked definitions, verified behavior-to-test links), and at what cost? Read `runtime/cli/lib/validator-registry.json` directly (schema differs from id-based expectations, per iteration-1 exhausted-approaches) and map specloop's `check_links`/`locate`/`test` verification (cli.py:257-268, 447-451) onto validate.sh's existing rule families, with iteration-1 findings A (AC test links) and B (checked glossary) as the running adoption candidates.