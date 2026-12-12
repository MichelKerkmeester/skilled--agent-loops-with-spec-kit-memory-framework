| id | after | executor | mutates | evidence bar | verify |
|---|---|---|---|---|---|
| review-area | | fanout-run.cjs with cli-pi DeepSeek V4.1 Flash max, cli-pi GLM 5.3 Flash max, cli-codex Luna xhigh fast and cli-devin SWE-2 max | yes | The cycle report records ranked P0/P1/P2 findings and each confirmed finding has code-read or failing-test evidence. | Review state is under review/cycle-NN; the orchestrator confirms each finding by reading code or running a failing test. |
| fix-area | review-area | Worker scripts in the overnight state folder and the orchestrator | yes | Each accepted fix has a failing-first test where applicable; the cycle row records fixed and held outcomes, commits and gate results. | suite-lock.sh <runtime> npm test; npm run typecheck; validate-playbook-package.cjs; strict packet validation as recorded in cycles.md. |

repeat: review-area, fix-area over runtime logic and CLI commands, docs and guides against code, slash commands and assets, CLI UX, tests
