Gate 3 is pre-resolved to specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build. Do not run validate.sh. Do not commit. Edit only the four files named below. One change: delete the `--diff-read` flag, which is written but never read.

File 1: .skilled/skills/system-deep-loop/deep-loop/scripts/loop.cjs
- Line 404: remove `, '--diff-read'` from the flag list array.
- Lines 416 to 419: delete the whole `if (flag === '--diff-read') { values[flag] = true; continue; }` block.
- Line 434: delete the line `diffRead: values['--diff-read'] === true,`.
- Line 791: delete the line `diff_read: options.diffRead,` (keep the cmd and exit fields of that verify object; make sure no trailing comma problem remains).

File 2: .skilled/commands/deep/assets/deep-loop.yaml
- Line 53, record_command: delete the text ` --diff-read` (leading space included). Nothing else.

File 3: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md
- Line 79: change "An object with `cmd`, `exit` and `diff_read`" to "An object with `cmd` and `exit`".
- Line 96: delete the text ` [--diff-read]` (leading space included).

File 4: .skilled/skills/system-deep-loop/deep-loop/scripts/tests/loop.test.cjs
- Line 64: change `{ cmd: null, exit: null, diff_read: false }` to `{ cmd: null, exit: null }`.
- Line 563: remove the argument `'--diff-read', ` from the array.
- Line 571: change `{ cmd: 'node inspect.cjs', exit: 0, diff_read: true }` to `{ cmd: 'node inspect.cjs', exit: 0 }`.

Then run both and print the output:
grep -n -e diff-read -e diff_read -e diffRead on the four files (must print nothing)
node --test .skilled/skills/system-deep-loop/deep-loop/scripts/tests/ (must print fail 0)
