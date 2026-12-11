# Fix plan

Target: topic cli-hub-rename; head: 737135ba9cf7a8b5c5530dac07868d70641ed39c

## In scope

### docs:.skilled/bin

- [ ] L1-1 P1 .skilled/bin/README.md:28 The text says the build and `--check` fail with a restore-folder path when authored source is missing; line 165 repeats this claim. In a recognized host repository, `--check` instead prints a host-ski
- [ ] L1-2 P1 .skilled/bin/README.md:28 The claim `Each failure names the manifest to copy or restore` is repeated at line 164, but the guard has failure paths for invalid manifests and inputs that do not compile without a manifest fix path
- [ ] L1-3 P1 .skilled/bin/README.md:164 The row lists `--warn-only` but describes the guard as failing on these conditions without explaining that this flag makes it exit 0 even when failures are reported. The code sets the flag and uses it

### docs:.skilled/skills

- [ ] L2-1 P1 .skilled/skills/sk-code/manual-testing-playbook/skill-advisor-integration/advisor-probe-battery.md:47 The row says "| N4 | sk-doc | doc structure | `Reorganize the cli-opencode README into Quick Start, Architecture, and Reference sections.` |", but the same document's note says this prompt routes to `
  fix: | N4 | sk-doc | doc structure | `Reorganize the cli-opencode README into Quick Start, Architecture, and Reference sectio -> | N4 | system-cli-orchestration | doc structure | `Reorganize the cli-opencode README into Quick Start, Architecture, an
- [ ] L3-1 P1 .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/compiled-routing-architecture.md:70 The resolver also requires the routed snapshot’s generation to match `manifest.selectedPolicy.generation`. A mismatch returns null and falls back to legacy routing. The later freshness note mentions t
  fix: Serves the compiled decision for a hub only when **both** hold: the runtime flag `SPECKIT_COMPILED_ROUTING` permits it ( -> Serves the compiled decision for a hub only when all three hold: the runtime flag `SPECKIT_COMPILED_ROUTING` permits it 
- [ ] L6-1 P1 .skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/hook-scenarios/turn-start-advisor-uptake.md:45 The failure triage says “Run the advisor on the prompt with `node .skilled/bin/skill-advisor.cjs advisor_recommend`.” That command supplies no prompt. The advisor tool requires `prompt` in its schema 
  fix: 3. Run the advisor on the prompt with `node .skilled/bin/skill-advisor.cjs advisor_recommend`. -> 3. Run `node .skilled/bin/skill-advisor.cjs advisor_recommend --json '{"prompt":"Improve this prompt so a coding agent c
- [ ] L7-1 P1 .skilled/skills/system-cli-orchestration/feature-catalog/compiled-routing-and-legacy-fallback/compiled-routing-and-legacy-fallback.md:26 The claim that `SPECKIT_COMPILED_ROUTING=0` is the only way to withhold compiled routing is wrong. The resolver also forces legacy for `false` and `off`, fails closed for unrecognized values, and requ
  fix: ; `SPECKIT_COMPILED_ROUTING=0` is the only way to withhold it. -> ; `SPECKIT_COMPILED_ROUTING=0`, `false`, or `off` forces legacy; unrecognized nonempty values fail closed to legacy, and
- [ ] L7-2 P1 .skilled/skills/system-cli-orchestration/feature-catalog/compiled-routing-and-legacy-fallback/compiled-routing-and-legacy-fallback.md:38 The `causeCode` mapping omits two current top-level outcomes: `stale-manifest` when the compiled manifest no longer matches policy, and `identity-mismatch` when the engine returns a different policy h
  fix: `missing-manifest` when no promoted manifest exists; `engine-throw` when the flag and manifest both authorize compiled s -> `missing-manifest` when the status probe cannot load a valid promoted manifest; `stale-manifest` when the compiled manif
- [ ] L3-2 P2 .skilled/skills/sk-doc/sk-create-skill/references/parent-skill/compiled-routing-architecture.md:71 The front door outputs the legacy sentinel with a `hubId` field as well as `servingAuthority`. The documented JSON example omits `hubId`, so a reader expecting that exact payload would get a different
  fix: prints either the compiled decision or a `{"servingAuthority":"legacy"}` sentinel, never throwing into the routing path. -> prints either the compiled decision or a `{"servingAuthority":"legacy","hubId":"<hub>"}` sentinel, never throwing into t
- [ ] L6-5 P2 .skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/manual-testing-playbook.md:336 The current-execution summary gives policy hash `177d0511...` at generation 5. The current compiled route returns hash `c681fe21bdeffca3827f15c108253d163ee723a681e2f79cff6f307f43848012` at generation 
  fix: policy hash `177d0511...` at generation `5` -> policy hash `c681fe21bdeffca3827f15c108253d163ee723a681e2f79cff6f307f43848012` at generation `5`
- [ ] L7-3 P2 .skilled/skills/system-cli-orchestration/manual-testing-playbook/compiled-routing/ordered-bundle-cli-transport-compiled-routing.md:63 The backticked failure label `resolver-missing` is not emitted by the current front door. It throws `no coherent compiled-routing layout` internally, catches the error, then prints the legacy sentinel
  fix: or the compiled path is structurally broken (`resolver-missing`). -> 
- [ ] L2-2 P1 .skilled/skills/sk-code/manual-testing-playbook/skill-advisor-integration/advisor-probe-battery.md:23 The doc says positives should have `passes_threshold` true at `--threshold 0.8`, and its command at line 71 supplies only that threshold. The advisor requires both confidence at or above the confidenc
- [ ] L6-2 P1 .skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/hub-routing/front-door-compiled-decision.md:55 The table tells the reader to “run the sync with `--finalize`.” `compiled-route-sync.cjs` requires a rollback-root argument and exits with usage error when it is absent (`.skilled/bin/compiled-route-s
- [ ] L6-4 P1 .skilled/skills/system-cli-orchestration/cli-mistral-vibe/manual-testing-playbook/hub-routing/front-door-compiled-decision.md:61 The triage says “the manifest is stale” when `match=false`. The resolver only compares the snapshot hash and generation with the manifest’s selected policy, then falls back to legacy on mismatch (`.sk

### unowned

- [ ] BAT-01 P1 -:- D2-old-names-absent failed (exit 1).

## Pre-existing or outside the scope

