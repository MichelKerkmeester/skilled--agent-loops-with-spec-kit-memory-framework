# Review Record

Two Fable medium review rounds read this phase. Round one read `git diff e85ab8a0a19...4e8be2516c7` and returned VERDICT revise with 7 P1 and 5 P2. Round two read `git diff 4e8be2516c7..3350e3e2bba` and returned VERDICT revise with 1 P1 and 8 P2. Each row below is one finding, the commit that fixed it, the test or check that pins it and whether that test fails with the fix reverted. The rows the close fixed name its commit, `0c8534153b4`.

| Commit | Finding | Regression test | Fails when reverted | Model | Effort | Verdict |
|--------|---------|-----------------|---------------------|-------|--------|---------|
| `fe3ab897036` | r1-1 P1: the fill followed a symbolic link out of the bot folder | The three link-shape tests in `WF-13 refuses a bot id that is not a valid id` | Yes. With the lstat walk reverted all three fail | fable | medium | pass |
| `05263ffbb4b` | r1-2 P1: four noun aliases pulled other bot modes into create | The six `alias-noun-` cases in the hub's `canary-cases.v1.json` | Yes. With the four aliases restored all six miss | fable | medium | pass |
| `c4d42e7fbd3` | r1-3 P1: the precheck path was unquoted and no value rule held | `refuses a value that would run a shell command in the precheck and writes nothing` | Yes. It fails with the value rule removed | fable | medium | pass |
| `f1956abec01` | r1-4 P1: no test pinned the line-break refusal | The LF and CR tests in `WF-13 refuses a value that could change the frontmatter` | Yes. Both failed with the line-break check removed before the value rule landed. The value rule now refuses a line break too | fable | medium | pass |
| `5c66eb96839` | r1-5 P1: the create route stated none of the refusals | None, route prose | Not applicable, prose | fable | medium | pass |
| `caabc833bb8` | r1-6 P1: the command index row named no recipe option | None, docs | Not applicable, docs | fable | medium | pass |
| `05263ffbb4b` | r1-7 P1: the hub alias pages named no recipe phrase | None, docs and a re-mint | Not applicable, docs. The seven generic phrases it added were cut in `d54989480c4` | fable | medium | pass |
| `d4099c60729` | r1-8 P2: four pages described create as template only | None, docs | Not applicable, docs | fable | medium | pass |
| `2fb66e343fd` | r1-9 P2: seven helper guards had no test | The six tests in `WF-13 guards refuse a bad fill or a broken recipe` | Yes. Each guard removed alone fails its test. The unknown recipe test fails once both `recipe-files-missing` refusals are removed | fable | medium | pass |
| `0c8534153b4` | r1-10 P2: `Base:` still named the pre-merge base | V-RT in `acceptance-criteria.md` | Not applicable. V-RT prints `0` with `Base:` at `e85ab8a0a19` | fable | medium | pass |
| `b1bc7fff64a` | r1-11 P2: the WF-12 advisor miss was not recorded | None, docs | Not applicable, docs. Known Limitation 3 was rewritten from a fresh measurement at the close | fable | medium | pass |
| `0c8534153b4` | r1-12 P2: the summary and the acceptance rows read as planned | Strict validation and the `Unmet` count | Not applicable, docs | fable | medium | pass |
| `d54989480c4` | r2-1 P1: seven generic create phrases reached the advisor and took other hubs' requests | The advisor measurement in Known Limitation 3 of `implementation-summary.md` | Yes. With the seven phrases in the hub metadata the bots hub won `build a workflow for spec planning` at 0.8424, and after the prune that prompt is back on `system-spec-kit` | fable | medium | pass |
| `bc3c49806b8` | r2-2 P2: the queue name sat unquoted in a flow mapping | `keeps a queue name with a comma inside the trigger name` | Yes. It fails with the quotes removed | fable | medium | pass |
| `bc3c49806b8` | r2-3 P2: the precheck quotes and the recipe name guard had no test | `quotes an artifact path that holds a space in the precheck` and `refuses a recipe name that reaches another recipe folder` | Yes. Each fails with its quotes or its guard removed. The exclusive write flag only matters in a race, so it is untested by design | fable | medium | pass |
| `64ef4af0041` | r2-4 P2: two recipe noun aliases pulled other bot modes into create | The four `alias-recipe-` cases in the hub's `canary-cases.v1.json` | Yes. With the old aliases all four miss. The given fix still sent the gallery prompt to create, so the alias is `a bot from a recipe` and `recipe gallery` is gone | fable | medium | pass |
| `854e231cf95` | r2-5 P2: five more lines described create as template only | None, docs | Not applicable, docs | fable | medium | pass |
| `bc1e9b6c3f3` | r2-6 P2: the gallery page named none of the new refusals | None, docs | Not applicable, docs | fable | medium | pass |
| `0c8534153b4` | r2-7 P2: `Base:` still named the pre-merge base | V-RT in `acceptance-criteria.md` | Not applicable. V-RT prints `0` | fable | medium | pass |
| `0c8534153b4` | r2-8 P2: the summary and the acceptance rows read as planned | Strict validation and the `Unmet` count | Not applicable, docs | fable | medium | pass |
| `0c8534153b4` | r2-9 P2: the Key Decisions row named phrases that did not ship | None, docs | Not applicable, docs | fable | medium | pass |
| `2fd66fb6c59` | r3 narrow re-review of the r2 P1 and the alias change: 0 findings | The advisor scored at head against the base and `3350e3e2bba`, 19 prompts; the 79 canary cases at head and at `e85ab8a0a19` | Yes. Every non-bot prompt keeps its base route and confidence, and the canary outcomes match the base with the same three misses | fable | medium | pass |
