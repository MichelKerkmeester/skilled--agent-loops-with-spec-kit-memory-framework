// ───────────────────────────────────────────────────────────────────
// MODULE: runtime/ Vitest Config
// ───────────────────────────────────────────────────────────────────
//
// The suite runs from this skill root (npm test) and collects only the
// *.vitest.ts files, the naming every Skilled runtime uses.
//
// The suite is two projects rather than one. A file that starts processes
// competes for cores, so those files run with fewer workers, and the files
// that start none run first.

import { configDefaults, defineConfig } from 'vitest/config';

/** The suite files that start no process, so they can run wide. */
export const LIGHT_FILES = [
  'tests/action-kind.vitest.ts',
  'tests/channel-setup.vitest.ts',
  'tests/cli-channel-setup.vitest.ts',
  'tests/conversation.vitest.ts',
  'tests/cron-translator.vitest.ts',
  'tests/definition.vitest.ts',
  'tests/dispatch.vitest.ts',
  'tests/label.vitest.ts',
  'tests/needs-you.vitest.ts',
  'tests/posture.vitest.ts',
  'tests/repo-config.vitest.ts',
  'tests/request-queue.vitest.ts',
  'tests/request-record.vitest.ts',
  'tests/routine-state.vitest.ts',
  'tests/routine.vitest.ts',
  'tests/secret-matcher.vitest.ts',
  'tests/setup-bootstrap.vitest.ts',
  'tests/setup-steps.vitest.ts',
  'tests/skills.vitest.ts',
  'tests/slot-lister.vitest.ts',
  'tests/switches.vitest.ts',
  'tests/suite-shape.vitest.ts',
];

/**
 * How many workers the process-starting project may use. Four workers leave
 * the suite waiting and eight slow each other's process starts.
 */
const PROCESS_WORKERS = 6;

/** Holds the Vitest config for the runtime suite. */
export default defineConfig({
  test: {
    testTimeout: 30_000,
    environment: 'node',
    projects: [
      {
        extends: true,
        test: {
          name: 'light',
          include: LIGHT_FILES,
          maxWorkers: 8,
          sequence: { groupOrder: 0 },
        },
      },
      {
        extends: true,
        test: {
          name: 'process',
          include: ['tests/**/*.vitest.ts'],
          exclude: [...configDefaults.exclude, ...LIGHT_FILES],
          maxWorkers: PROCESS_WORKERS,
          sequence: { groupOrder: 1 },
        },
      },
    ],
  },
});
