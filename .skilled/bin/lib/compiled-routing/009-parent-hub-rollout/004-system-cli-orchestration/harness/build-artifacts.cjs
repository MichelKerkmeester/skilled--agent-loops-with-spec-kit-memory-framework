#!/usr/bin/env node
// ╔══════════════════════════════════════════════════════════════════════════╗
// ║ HARNESS: SYSTEM CLI ORCHESTRATION ARTIFACT BUILDER                   ║
// ╚══════════════════════════════════════════════════════════════════════════╝
'use strict';

// ─────────────────────────────────────────────────────────────────────────────
// 1. IMPORTS
// ─────────────────────────────────────────────────────────────────────────────

const fs = require('node:fs');
const path = require('node:path');

const {
  canonicalize,
  computeProjectionHash,
} = require('../../../003-contract-schemas/lib/canonical.cjs');
const {
  projectToRouteGold,
} = require('../../../005-decision-evaluator/lib/projector.cjs');
const {
  sealCertificate,
} = require('../../../008-calibration/002-rank-vs-calibrated-contract/lib/calibration-contract.cjs');
const {
  artifactBytes,
  compileRegistry,
  sha256,
} = require('../lib/registry-compiler.cjs');
const { evaluateRoute } = require('../lib/router.cjs');
const { generatePolicyCard } = require('../lib/policy-card.cjs');

// ─────────────────────────────────────────────────────────────────────────────
// 2. PATHS
// ─────────────────────────────────────────────────────────────────────────────

const PHASE_ROOT = path.resolve(__dirname, '..');

function findRepoRoot(start) {
  let current = path.resolve(start);
  for (;;) {
    if (fs.existsSync(path.join(current, '.opencode', 'skills'))) return current;
    const parent = path.dirname(current);
    if (parent === current) throw new Error('repository root was not found');
    current = parent;
  }
}

const REPO_ROOT = findRepoRoot(PHASE_ROOT);
const SKILL_ROOT = path.join(
  REPO_ROOT,
  '.opencode',
  'skills',
  'system-cli-orchestration',
);

// ─────────────────────────────────────────────────────────────────────────────
// 3. SOURCE AND PROJECTION HELPERS
// ─────────────────────────────────────────────────────────────────────────────

function readJson(filePath) {
  return JSON.parse(fs.readFileSync(filePath, 'utf8'));
}

function sourceInputs() {
  const paths = {
    'system-cli-orchestration/SKILL.md': path.join(SKILL_ROOT, 'SKILL.md'),
    'system-cli-orchestration/cli-claude-code/SKILL.md': path.join(
      SKILL_ROOT,
      'cli-claude-code',
      'SKILL.md',
    ),
    'system-cli-orchestration/cli-codex/SKILL.md': path.join(
      SKILL_ROOT,
      'cli-codex',
      'SKILL.md',
    ),
    'system-cli-orchestration/cli-cursor/SKILL.md': path.join(
      SKILL_ROOT,
      'cli-cursor',
      'SKILL.md',
    ),
    'system-cli-orchestration/cli-devin/SKILL.md': path.join(
      SKILL_ROOT,
      'cli-devin',
      'SKILL.md',
    ),
    'system-cli-orchestration/cli-opencode/SKILL.md': path.join(
      SKILL_ROOT,
      'cli-opencode',
      'SKILL.md',
    ),
    'system-cli-orchestration/cli-pi/SKILL.md': path.join(
      SKILL_ROOT,
      'cli-pi',
      'SKILL.md',
    ),
    'system-cli-orchestration/cli-deepseek-harness/SKILL.md': path.join(
      SKILL_ROOT,
      'cli-deepseek-harness',
      'SKILL.md',
    ),
    'system-cli-orchestration/cli-mistral-vibe/SKILL.md': path.join(SKILL_ROOT, 'cli-mistral-vibe', 'SKILL.md'),
    'system-cli-orchestration/hub-router.json': path.join(SKILL_ROOT, 'hub-router.json'),
    'system-cli-orchestration/mode-registry.json': path.join(
      SKILL_ROOT,
      'mode-registry.json',
    ),
  };
  return Object.fromEntries(Object.entries(paths).map(([sourceId, filePath]) => (
    [sourceId, fs.readFileSync(filePath)]
  )));
}

function loadSnapshot() {
  const fixture = readJson(path.join(PHASE_ROOT, 'fixtures', 'canary-cases.v1.json'));
  const sourceBytes = sourceInputs();
  const registry = JSON.parse(
    sourceBytes['system-cli-orchestration/mode-registry.json'].toString('utf8'),
  );
  const hubRouter = JSON.parse(
    sourceBytes['system-cli-orchestration/hub-router.json'].toString('utf8'),
  );
  const snapshot = compileRegistry({
    activationGeneration: fixture.activationGeneration,
    hubRouter,
    packetSkillMarkdown: Object.fromEntries(registry.modes.map((mode) => (
      [
        mode.workflowMode,
        sourceBytes[`system-cli-orchestration/${mode.packet}/SKILL.md`].toString('utf8'),
      ]
    ))),
    registry,
    skillMarkdown: sourceBytes['system-cli-orchestration/SKILL.md'].toString('utf8'),
    sourceBytes,
  });
  return { fixture, snapshot, sourceBytes };
}

function scorerScenario(entry) {
  return {
    classKind: 'routing',
    expectedIntent: entry.gold.expectedIntents[0],
    expectedIntents: entry.gold.expectedIntents,
    expectedResources: entry.gold.expectedResources,
    goldParseError: null,
    hasIntentGold: true,
    hasResourceGold: true,
    scenarioId: entry.id,
    source: { featureFile: 'system-cli-orchestration-canary', shape: 'sk-doc' },
  };
}

// Build-time expectation check: each case's declared action, selection kind,
// modes and intents are asserted against the evaluated decision, so a routing
// change that would rewrite the typed route gold fails the build instead of
// silently re-baselining it.
function assertGoldExpectations(entry, decision, projection) {
  const fail = (detail) => {
    const error = new Error(`gold mismatch for ${entry.id}: ${detail}`);
    error.code = 'GOLD_MISMATCH';
    throw error;
  };
  if (decision.action !== entry.expectedAction) {
    fail(`action ${decision.action} but expected ${entry.expectedAction}`);
  }
  if (entry.expectedSelectionKind
    && decision.action === 'route'
    && decision.route.selectionKind !== entry.expectedSelectionKind) {
    fail(`selection kind ${decision.route.selectionKind} but expected ${entry.expectedSelectionKind}`);
  }
  const modes = decision.action === 'route'
    ? decision.route.targets.map((target) => target.destinationId.workflowMode)
    : [];
  if (JSON.stringify(modes) !== JSON.stringify(entry.expectedModes || [])) {
    fail(`modes [${modes.join(', ')}] but expected [${(entry.expectedModes || []).join(', ')}]`);
  }
  // Negative gold carries the scorer labels `defer` and `none`, which name an
  // outcome rather than an intent, and the projector reports no intent for a
  // decision that does not route; only a routed decision has intents to compare.
  if (decision.action === 'route'
    && JSON.stringify(projection.observedIntents) !== JSON.stringify(entry.gold.expectedIntents)) {
    fail(`intents [${projection.observedIntents.join(', ')}] but expected [${entry.gold.expectedIntents.join(', ')}]`);
  }
}

function materializeFixtureInput(fixture, entry) {
  const input = JSON.parse(JSON.stringify(entry));
  const fixtureId = input.certificateFixture;
  const certificateState = input.certificateState || 'live';
  delete input.certificateFixture;
  delete input.certificateState;
  if (!fixtureId) return input;
  const certificate = sealCertificate(fixture.certificates[fixtureId]);
  input.certificateHandle = {
    state: certificateState,
    activeCertificateId: certificate.certificateId,
    certificate,
  };
  return input;
}

function typedGold(snapshot, fixture) {
  const cases = fixture.cases.map((entry) => {
    const result = evaluateRoute(snapshot, materializeFixtureInput(fixture, entry));
    const observed = projectToRouteGold(result.decision, { policy: snapshot.policy });
    assertGoldExpectations(entry, result.decision, observed);
    const row = {
      assertions: {
        // Every route target must be a destination that acts: a workflow acts on this workspace and
        // the transport acts on the external surface it bridges. Evidence and judgment roles are
        // never route targets, and neither is an actor-less destination.
        actorFirst: result.decision.action !== 'route'
          || result.decision.route.targets.every((item) => (
            item.role === 'actor' || item.role === 'transport'
          )),
        authorityWithheldUntilVerify: result.decision.action === 'route',
        negativeTargetFree: result.decision.action === 'route'
          || !Object.hasOwn(result.decision[result.decision.action], 'targets'),
      },
      decisionAction: result.decision.action,
      effectivePolicyHash: snapshot.policy.effectivePolicyHash,
      observedIntents: observed.observedIntents,
      observedResources: observed.observedResources,
      scenario: scorerScenario(entry),
      scenarioId: entry.id,
      schemaVersion: 'V1',
      targetQualifiedIds: result.decision.action === 'route'
        ? result.decision.route.targets.map((item) => (
          `${item.destinationId.skillId}/${item.destinationId.workflowMode}`
        ))
        : [],
      ...(result.decision.action === 'route'
        ? { selectionKind: result.decision.route.selectionKind }
        : {}),
    };
    row.projectionHash = computeProjectionHash('TypedRouteGoldV1', row);
    return row;
  });
  return { cases, schemaVersion: 'V1' };
}

function blastRadius(snapshot) {
  return {
    actorCount: snapshot.policy.destinations.filter((item) => item.role === 'actor').length,
    archetype: 'external-executor-dispatch',
    compositionRuleCount: snapshot.policy.compositionRules.length,
    crossHubJudgmentCount: 0,
    destinationCount: snapshot.policy.destinations.length,
    externalEffectCount: snapshot.destinationGraph.destinations.filter((item) => (
      item.effectClass === 'external-effect'
    )).length,
    hubId: snapshot.advisorProjection.hubId,
    schemaVersion: 'V1',
    servingAuthority: 'legacy',
    shadowOnly: true,
  };
}

function compiledArtifacts(snapshot, fixture) {
  return {
    'PolicyCardV1.md': Buffer.from(generatePolicyCard(snapshot), 'utf8'),
    'advisor-projection.json': artifactBytes(snapshot.advisorProjection),
    'blast-radius.json': artifactBytes(blastRadius(snapshot)),
    'destination-graph.json': artifactBytes(snapshot.destinationGraph),
    'policy.json': artifactBytes(snapshot.policy),
    'route-gold.typed.json': artifactBytes(typedGold(snapshot, fixture)),
  };
}

function activationArtifacts(snapshot, artifacts) {
  const prior = {
    schemaVersion: 'V1',
    selectedPolicy: { effectivePolicyHash: null, generation: 0 },
    servingAuthority: 'legacy',
    shadowOnly: true,
  };
  const candidate = {
    schemaVersion: 'V1',
    selectedPolicy: {
      effectivePolicyHash: snapshot.policy.effectivePolicyHash,
      generation: snapshot.policy.activationGeneration,
    },
    servingAuthority: 'legacy',
    shadowOnly: true,
  };
  const priorBytes = artifactBytes(prior);
  const candidateBytes = artifactBytes(candidate);
  const acceptance = {
    candidateArtifacts: Object.fromEntries(Object.entries(artifacts).map(([name, bytes]) => (
      [name, sha256(bytes)]
    ))),
    candidatePolicy: candidate.selectedPolicy,
    expectedCurrent: prior.selectedPolicy,
    expectedFencingEpoch: 0,
    graphHash: snapshot.destinationGraph.graphHash,
    priorManifestHash: sha256(priorBytes),
    schemaVersion: 'V1',
    servingAuthority: 'legacy',
    shadowOnly: true,
    sourceHashes: snapshot.sourceHashes,
  };
  return {
    'acceptance.json': artifactBytes(acceptance),
    'fence-state.json': artifactBytes({ fencingEpoch: 0, schemaVersion: 'V1' }),
    'manifest.candidate.json': candidateBytes,
    'manifest.json': priorBytes,
    'manifest.prior.json': priorBytes,
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// 4. WRITES
// ─────────────────────────────────────────────────────────────────────────────

function ensurePhasePath(filePath) {
  const relative = path.relative(PHASE_ROOT, filePath);
  if (relative.startsWith('..') || path.isAbsolute(relative)) {
    throw new Error(`artifact path escapes rollout root: ${filePath}`);
  }
}

function writeBytes(filePath, bytes) {
  ensurePhasePath(filePath);
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, bytes, { mode: 0o600 });
}

/**
 * Generate canonical compiled and activation artifacts inside the rollout root.
 *
 * @returns {Object} Build identity and artifact counts.
 */
function buildArtifacts() {
  const { fixture, snapshot } = loadSnapshot();
  const compiled = compiledArtifacts(snapshot, fixture);
  const activation = activationArtifacts(snapshot, compiled);
  for (const [name, bytes] of Object.entries(compiled)) {
    writeBytes(path.join(PHASE_ROOT, 'compiled', name), bytes);
  }
  for (const [name, bytes] of Object.entries(activation)) {
    writeBytes(path.join(PHASE_ROOT, 'activation', name), bytes);
  }
  return {
    activationArtifacts: Object.keys(activation).length,
    compiledArtifacts: Object.keys(compiled).length,
    effectivePolicyHash: snapshot.policy.effectivePolicyHash,
    graphHash: snapshot.destinationGraph.graphHash,
    status: 'built',
  };
}

// ─────────────────────────────────────────────────────────────────────────────
// 5. EXPORTS AND ENTRY POINT
// ─────────────────────────────────────────────────────────────────────────────

module.exports = {
  activationArtifacts,
  buildArtifacts,
  compiledArtifacts,
  loadSnapshot,
  scorerScenario,
  sourceInputs,
  typedGold,
};

if (require.main === module) {
  process.stdout.write(`${canonicalize(buildArtifacts())}\n`);
}
