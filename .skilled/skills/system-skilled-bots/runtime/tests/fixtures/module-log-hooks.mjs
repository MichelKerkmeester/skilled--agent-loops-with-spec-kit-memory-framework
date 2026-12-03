// Loaded by module-log-register.mjs into a bots CLI that a test starts, so every
// module the CLI process resolves is appended to the log file the register file
// names. Only file URLs are written, because a builtin or a package specifier
// names no module the runtime owns and a test asks which runtime modules a verb
// loaded.

import { appendFileSync } from 'node:fs';

let log = null;

export function initialize(data) {
  log = data?.log ?? null;
}

export async function resolve(specifier, context, next) {
  const result = await next(specifier, context);
  if (log !== null && result.url.startsWith('file:')) appendFileSync(log, `${result.url}\n`);
  return result;
}
