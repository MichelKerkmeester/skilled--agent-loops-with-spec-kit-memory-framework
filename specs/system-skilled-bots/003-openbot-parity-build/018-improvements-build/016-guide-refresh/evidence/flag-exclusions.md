# Flag exclusions

The flag check reads only `.skilled/bin/bots.cjs`, `scripts/bot-check.cjs`, `scripts/setup-bootstrap.cjs`, `runtime/lib/*.ts` and the crate sources. Two flags the guides name are defined outside that list, so the check leaves them out of its lookup.

| Flag | Where the guides use it | Where the code defines it (file and line) | Reason |
| --- | --- | --- | --- |
| `--param` | USER-GUIDE.md section 3.9 and Recipe 6 | `.skilled/skills/system-skilled-bots/scripts/recipe-instantiate.cjs:341` | The check's code list holds no `scripts/recipe-instantiate.cjs`, so the lookup cannot reach the parser branch that reads the flag. |
| `--recipe` | USER-GUIDE.md sections 3.9 and 12 | `.skilled/commands/bots/create.md:3` | The check's code list holds no command document, so the lookup cannot reach the argument hint that declares the flag. |
