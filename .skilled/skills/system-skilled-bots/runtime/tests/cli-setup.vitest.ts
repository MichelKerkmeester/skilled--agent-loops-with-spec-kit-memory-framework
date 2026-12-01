// ───────────────────────────────────────────────────────────────────
// MODULE: CLI Setup Verb Tests
// ───────────────────────────────────────────────────────────────────
//
// The bots setup verb and the routes that reach it. Every assertion reads a
// shipped doctor asset or route manifest as text, so a route that drifts back
// to a writing form fails here without running setup on this machine.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { describe, expect, it } from 'vitest';
import { parse as parseYaml } from 'yaml';

const DOCTOR = join(import.meta.dirname, '..', '..', '..', '..', 'commands', 'doctor');

/** The two workflow assets that carry the read-only setup leg. */
const BOTS_WORKFLOWS = ['assets/doctor-bots-auto.yaml', 'assets/doctor-bots-confirm.yaml'];

/** One route row from the doctor manifest, narrowed to the fields these tests read. */
interface DoctorRoute {
  command: string;
  mutating: string;
  script_invocations?: string[];
}

/** Read one doctor file as text, so a missing or renamed file fails the test that needs it. */
function doctorFile(relative: string): string {
  return readFileSync(join(DOCTOR, relative), 'utf8');
}

describe('FS-11 the doctor routes reach bots setup and never run it', () => {
  it('the install checklist prints step 6 with a why line', () => {
    const lines = doctorFile('assets/doctor-install-presentation.txt').split('\n');
    const step = lines.indexOf('6) /doctor:bots --root <dir>   [class]');
    expect(step).toBeGreaterThanOrEqual(0);
    expect(lines[step + 1]?.startsWith('   Why: ')).toBe(true);
    expect(doctorFile('assets/doctor-install.yaml')).toContain('6) /doctor:bots --root <dir>');
  });

  it('the bots route runs the setup check leg read-only', () => {
    const manifest = parseYaml(doctorFile('_routes.yaml')) as { routes: DoctorRoute[] };
    const bots = manifest.routes.filter((route) => route.command === '/doctor:bots');
    expect(bots).toHaveLength(1);
    const [route] = bots;
    expect(route.mutating).toBe('read-only');
    const legs = (route.script_invocations ?? []).filter((leg) => leg.includes('bots.cjs setup --check --json'));
    expect(legs).toHaveLength(1);
  });

  it('the bots presentation names the setup command', () => {
    expect(doctorFile('assets/doctor-bots-presentation.txt')).toContain('node .skilled/bin/bots.cjs setup');
  });

  it('no doctor route or bots workflow runs setup in a writing form', () => {
    const manifest = parseYaml(doctorFile('_routes.yaml')) as { routes: DoctorRoute[] };
    const legs = manifest.routes.flatMap((route) =>
      (route.script_invocations ?? []).filter((leg) => leg.includes('bots.cjs setup')),
    );
    expect(legs.length).toBeGreaterThanOrEqual(1);
    for (const leg of legs) {
      expect(leg).toContain('bots.cjs setup --check');
    }
    // A workflow may name the command for the operator but may only run its --check form.
    const runs = /\brun node \.skilled\/bin\/bots\.cjs setup(?! --check)/i;
    for (const file of BOTS_WORKFLOWS) {
      const text = doctorFile(file);
      expect(text.match(runs), file).toBeNull();
      expect(text, file).toContain('bots.cjs setup --check --json');
    }
  });
});
