'use strict';

// Builds the deep_review.terminal_gates_recorded event from the terminal-gates
// output and the convergence stop decision, exactly as step_handle_convergence
// renders it.

const fs = require('node:fs');
const path = require('node:path');

const dir = __dirname;
const SESSION = 'fanout-vibe-2-1795942815799-kltu0c';
const ITERATION = 13;

const gates = JSON.parse(fs.readFileSync(path.join(dir, '.terminal-gates.json'), 'utf8'));
const convergence = JSON.parse(fs.readFileSync(path.join(dir, '.conv-13.json'), 'utf8'));
const stopReason = convergence.stop_decision.stopReason;

const event = {
  stem: 'deep_review.terminal_gates_recorded',
  scope: {
    runId: SESSION,
    sessionId: SESSION,
    generation: 1,
    iterationId: `iteration-${ITERATION}`,
  },
  data: {
    stopReason,
    gateResults: gates.terminal_gate_results_json,
    failedRequiredGateIds: gates.failed_required_gate_ids,
    appendPosition: ITERATION,
  },
};

fs.writeFileSync(path.join(dir, '.terminal-gates-event.json'), JSON.stringify(event, null, 2));
process.stdout.write(`stopReason=${stopReason} failed=${JSON.stringify(gates.failed_required_gate_ids)}\n`);
