#!/usr/bin/env node
// Build the deep_review.graph_convergence_evaluated event for one loop pass.
// Usage: node build-graph-event.cjs <convergence-output.json> <config.json> <registry.json> <state-log> <iteration> > event.json
'use strict';
const fs = require('node:fs');
const crypto = require('node:crypto');

const [convPath, configPath, registryPath, stateLogPath, iterationArg] = process.argv.slice(2);
const iteration = Number(iterationArg);
const conv = JSON.parse(fs.readFileSync(convPath, 'utf8'));
const config = JSON.parse(fs.readFileSync(configPath, 'utf8'));
const registry = JSON.parse(fs.readFileSync(registryPath, 'utf8'));

function canonical(value) {
  if (Array.isArray(value)) return '[' + value.map(canonical).join(',') + ']';
  if (value && typeof value === 'object') {
    return '{' + Object.keys(value).sort().map((k) => JSON.stringify(k) + ':' + canonical(value[k])).join(',') + '}';
  }
  return JSON.stringify(value);
}
const sha = (value) => crypto.createHash('sha256').update(typeof value === 'string' ? value : canonical(value)).digest('hex');

// Latest iteration's newFindingsRatio is the novelty signal for this pass.
let noveltyRatio = 0;
try {
  for (const line of fs.readFileSync(stateLogPath, 'utf8').split('\n')) {
    if (!line.trim()) continue;
    let row;
    try { row = JSON.parse(line); } catch { continue; }
    if (row && row.type === 'iteration' && typeof row.newFindingsRatio === 'number') {
      noveltyRatio = row.newFindingsRatio;
    }
  }
} catch { /* state log may not exist yet on pass 1 */ }

const signals = conv.graph_signals_json || {};
const blockers = Array.isArray(conv.graph_blockers_json) ? conv.graph_blockers_json : [];
const graphDecision = conv.graph_decision || 'CONTINUE';
const decisionCode = graphDecision === 'STOP_ALLOWED' ? 'converged' : graphDecision === 'STOP_BLOCKED' ? 'blocked' : 'continue';
const threshold = Number(config.convergenceThreshold) || 0.1;
const findingStabilityRatio = typeof signals.findingStability === 'number' ? signals.findingStability : null;
const findingStability = findingStabilityRatio === null ? 'unknown' : findingStabilityRatio >= threshold ? 'stable' : 'unstable';
const activeP0 = conv.stop_decision?.gates?.p0ResolutionGate?.activeP0;
const activeP1 = registry.findingsBySeverity?.P1;
const p0p1ResolutionState =
  typeof activeP0 === 'number' && typeof activeP1 === 'number'
    ? activeP0 + activeP1 === 0 ? 'resolved' : 'blocked'
    : 'unknown';
const policyFingerprint = sha({ convergenceThreshold: config.convergenceThreshold, stopPolicy: config.stopPolicy, convergenceMode: (config.antiConvergence && config.antiConvergence.convergenceMode) || 'default' });
let blockerIds = blockers.map((b) => (b && typeof b === 'object' ? b.type : b)).filter((v) => typeof v === 'string');
if (graphDecision === 'STOP_BLOCKED' && blockerIds.length === 0) blockerIds = ['graph_blocker'];

const ratio = (v) => (typeof v === 'number' && Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : 0);
const observationDigest = sha(signals);
const typedSignals = {
  noveltyRatio: ratio(noveltyRatio),
  coverageRatio: ratio(signals.dimensionCoverage),
  findingStabilityRatio: ratio(signals.findingStability),
  evidenceDensityRatio: ratio(signals.evidenceDensity),
  hotspotSaturationRatio: ratio(signals.hotspotSaturation),
  observationDigest,
};

const event = {
  stem: 'deep_review.graph_convergence_evaluated',
  scope: {
    runId: config.sessionId,
    sessionId: config.sessionId,
    generation: Number(config.generation) || 1,
    iterationId: `iteration-${iteration}`,
  },
  data: {
    rawSignals: typedSignals,
    weightedSignals: typedSignals,
    dimensionCoverageDigest: sha(registry.dimensionCoverage || {}),
    protocolCoverageDigest: sha(signals.protocolCoverage || {}),
    findingStability,
    p0p1ResolutionState,
    evidenceDensity: ratio(signals.evidenceDensity),
    hotspotSaturation: ratio(signals.hotspotSaturation),
    decision: decisionCode,
    policyFingerprint,
    blockerIds,
    stopCandidate: graphDecision === 'STOP_ALLOWED',
    graphDecision: decisionCode,
    graphDigest: observationDigest,
    signals,
    blockers,
  },
  eventId: `graph-${config.sessionId}-g${Number(config.generation) || 1}-i${iteration}`,
};
process.stdout.write(JSON.stringify(event));
