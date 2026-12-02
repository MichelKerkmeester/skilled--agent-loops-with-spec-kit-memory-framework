const fs = require('fs');
const path = require('path');

const here = __dirname;
let repo = here;
while (!fs.existsSync(path.join(repo, '.skilled')) && repo !== path.dirname(repo)) {
  repo = path.dirname(repo);
}
const topicFile = path.join(
  repo,
  'specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture/research/fanout-research-topic.txt'
);
const templateFile = path.join(
  repo,
  '.skilled/skills/system-deep-loop/deep-research/assets/deep-research-config.json'
);

const topic = fs.readFileSync(topicFile, 'utf8').trim();
const config = JSON.parse(fs.readFileSync(templateFile, 'utf8'));

config.topic = topic;
config.maxIterations = 5;
config.convergenceThreshold = 0.05;
config.antiConvergence = {
  minIterations: 3,
  convergenceMode: 'default',
  depthMode: 'default',
  stopPolicy: 'max-iterations',
};
config.stuckThreshold = 3;
config.maxDurationMinutes = 240;
config.maxToolCallsPerIteration = 24;
config.progressiveSynthesis = true;
config.specFolder =
  'specs/system-skilled-bots/003-openbot-parity-build/020-terminal-ux-build/010-ui-architecture';
config.createdAt = new Date().toISOString();
config.status = 'initialized';
config.executionMode = 'auto';
config.executor = {
  kind: 'cli-pi',
  model: 'deepseek-v4.1-flash-1017',
  reasoningEffort: 'max',
  serviceTier: null,
  sandboxMode: 'danger-full-access',
  timeoutSeconds: 900,
};
config.lineage = {
  sessionId: 'fanout-pi-1796250711087-ks73d0',
  parentSessionId: null,
  lineageMode: 'new',
  allowedModes: ['new', 'resume', 'restart', 'completed-continue'],
  deferredModes: ['fork'],
  generation: 1,
  continuedFromRun: null,
};
config.fanout_lineage_artifact_dir = here;
config.nextRunAt = null;
config.remainingDelayMs = null;

fs.writeFileSync(path.join(here, 'deep-research-config.json'), JSON.stringify(config, null, 2) + '\n');
fs.mkdirSync(path.join(here, 'iterations'), { recursive: true });
fs.mkdirSync(path.join(here, 'deltas'), { recursive: true });
fs.mkdirSync(path.join(here, 'prompts'), { recursive: true });
console.log('config written; keys=' + Object.keys(config).length + '; topicChars=' + topic.length);
