# Step 4 screens: compact tiles, the more-below marker, runtime fields, stop and the theme follow

Real frames of the release binary at commit `b524a2edafb`, taken with the child's capture harness
(`scratch/capture/capture.sh --set step-4 --no-window`). Each shot ran in its own private tmux
server against the crate's fake CLI and was rendered to PNG in SF Mono. The `.txt` beside each PNG
is the same frame as text, and the `.ans` keeps its colour sequences.

The runtime fields are not emitted by this tree's runtime yet, so shots 01, 02 and 04 read
`status-step4.json`, `activity-step4.json` and `refresh-step4.json`, which
`scratch/capture/make-refresh-step4.cjs` builds from the fake CLI's own payloads by adding a
working row's `progress`, a failed row's `reason` and `detail`, two bots `pb-alpha` and `pb-beta`
that share a first letter, and `waitingElsewhere: [{identity: local/other-repo, waiting: 2}]`.

| Shot | Size | What it shows |
|---|---|---|
| `emulated/01-activity-120x30.png` | 120x30 | The compact column naming `pb-alpha` and `pb-beta` `PA` and `PB` beside one-letter tiles, the working row's second line `last assistant 4s ago · 18.0 KB`, and `2 waiting elsewhere` at the tab strip's right end |
| `emulated/02-activity-80x24.png` | 80x24 | The same Activity list on a small terminal, the progress line under the working row and the failed row's `timeout · class runtime` |
| `emulated/03-chat-tall-80x24.png` | 80x24 | A forty-line reply shown from its start, ending on `↓ 27 more lines · Ctrl+O read all` |
| `emulated/04-menu-stop-100x30.png` | 100x30 | The command menu with `stop` right after `run`, `bots stop -- hello` |
| `emulated/05-follow-dark-100x30.png` | 100x30 | The Chat tab on a pane whose background tmux reports as `#1e1e1e`, `abc` typed |
| `emulated/06-follow-light-100x30.png` | 100x30 | The same screen four seconds after the pane switched to `#fafafa`, with `def` typed and `ghi` pasted across the switch |

Shots 05 and 06 show the follow in their colour sequences: the shot 05 frame draws its fills in
`48;2;48;48;48` and `48;2;58;58;58` and its quiet ink in `38;2;168;168;168`, and the shot 06 frame
draws the same parts in `48;2;218;218;218`, `48;2;208;208;208` and `38;2;88;88;88`. The composer
reads `abcdefghi` and no row holds `11;rgb`. The PNG renderer paints its own dark page under every
shot, so shot 06's light fills stand on a dark page there; in a real light terminal the page is
light.
