Gate 3 is pre-resolved to specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build. Do not run validate.sh. Do not commit. Edit only the two files named below. Insert text exactly as given.

File 1: .skilled/skills/system-deep-loop/deep-loop/references/loop-contract.md
(a) After the paragraph that ends with "must contain text." (near line 28), add a blank line and then this new paragraph:
The `verify` cell is one shell command that the AI runs exactly as written. It must exit nonzero when the evidence bar is unmet. A test suite that passes whether or not the row's work was done is not a verify for that row. Write the evidence bar as the yes or no question the row answers, and the verify as the command that answers it. An item done by hand gets a verify that checks what the operator left behind, such as `rg -n 'approved' decision-record.md`. Write a pipe inside a cell as `\|`.
(b) In the rotation example table (near line 49), in the `repair` row only: set the evidence bar cell to `no P0 or P1 finding remains in the area` and change the verify cell from `git diff --check` to `node inspect.cjs --fail-on p0,p1`.

File 2: .skilled/commands/deep/assets/deep-loop.yaml
Under step_draft_packet's requirements list (after the list item near line 9), add this list item with the same indentation as its siblings:
- "Write each verify cell as one command that exits nonzero when the row's evidence bar is unmet, as loop-contract.md requires."

Change nothing else. When done, print the changed lines.
