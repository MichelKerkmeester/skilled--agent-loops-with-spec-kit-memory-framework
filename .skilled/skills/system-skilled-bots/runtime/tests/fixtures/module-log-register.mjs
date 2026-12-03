// Loaded with --import into a bots CLI that a test starts, so the process records
// every module URL it resolves into the file BOTS_TEST_MODULE_LOG names. A test
// reads that file to see which runtime modules a verb loaded, which is how a verb
// that should stay light is held to loading no runner.

import { register } from 'node:module';

register('./module-log-hooks.mjs', import.meta.url, { data: { log: process.env.BOTS_TEST_MODULE_LOG ?? null } });
