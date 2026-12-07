'use strict';

// One chain follower for the race test. It loads the runtime first, says it is
// ready, then spins on a start file, so two of these begin their pass within
// moments of each other rather than a module load apart. It completes one step
// of one chain run in its own process, so two of them race over that chain
// run's progress. It prints the pass's listed request ids as JSON.
// The test passes its own pid as the last argument, and the follower stops
// spinning once its parent is no longer that process, even when the test died
// while the follower was still loading, so an aborted case leaves no follower.

const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const [runtime, checkoutRoot, stateRoot, identity, workflowId, chainRunId, stepId, digest, readyFile, startFile, testPid] = process.argv.slice(2);

async function main() {
  const { register } = require(require.resolve('tsx/esm/api', { paths: [runtime] }));
  register();
  const drain = await import(pathToFileURL(path.join(runtime, 'lib', 'request-drain.ts')).href);
  const record = await import(pathToFileURL(path.join(runtime, 'lib', 'request-record.ts')).href);
  const chain = await import(pathToFileURL(path.join(runtime, 'lib', 'chain.ts')).href);
  const built = record.buildRequest({
    workflowId: 'manual-ok',
    source: 'chain',
    key: chain.chainKey(workflowId, chainRunId, stepId),
    target: { identity, path: checkoutRoot },
  });
  if (!built.ok) throw new Error(`request refused: ${built.reason}`);
  fs.writeFileSync(readyFile, String(process.pid));
  const deadline = Date.now() + 60_000;
  while (!fs.existsSync(startFile)) {
    if (Date.now() > deadline) throw new Error('start file never appeared');
    if (process.ppid !== Number(testPid)) throw new Error('the test process that started this follower is gone');
  }
  const result = drain.followChain(
    { checkoutRoot, stateRoot, identity, approvedDigest: (id) => (id === workflowId ? digest : null) },
    built.value,
    'race',
  );
  process.stdout.write(`${JSON.stringify(result)}\n`);
}

main().then(
  () => {
    process.exitCode = 0;
  },
  (error) => {
    process.stderr.write(`${error instanceof Error ? error.stack : String(error)}\n`);
    process.exitCode = 1;
  },
);
