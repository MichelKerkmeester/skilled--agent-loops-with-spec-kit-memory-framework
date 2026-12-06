# Q163 screens: the theme follow through mode-2031 reports

Real frames of the release binary at commit `f7e222f807d`, taken with the child's capture harness
(`scratch/capture/capture.sh --set q163 --no-window`). Each shot ran in its own private tmux server
against the crate's fake CLI on a pane whose background tmux reports as `#1e1e1e`, and was rendered
to PNG in SF Mono. The `.txt` beside each PNG is the same frame as text, and the `.ans` keeps its
colour sequences. The harness's `report light` and `report dark` steps write `CSI ? 997 ; 2 n` and
`CSI ? 997 ; 1 n` to the screen with `send-keys -H`, the bytes a terminal sends when it switches.

| Shot | Size | What it shows |
|---|---|---|
| `emulated/01-follow-dark-100x30.png` | 100x30 | The Chat tab on the dark start, `abc` typed |
| `emulated/02-follow-light-100x30.png` | 100x30 | One second after a light report written just before `def`, with `ghi` pasted after it |
| `emulated/03-follow-dark-again-100x30.png` | 100x30 | One second after a dark report followed by `jkl` |

The colour sequences show the follow. Shot 01 draws its fills in `48;2;48;48;48` and
`48;2;58;58;58` and its quiet ink in `38;2;168;168;168`. Shot 02 draws the same parts in
`48;2;218;218;218`, `48;2;208;208;208` and `38;2;88;88;88`, the light side's pairs, and shot 03 draws
the dark start's values again. The composer reads `abc`, `abcdefghi` and `abcdefghijkl`, and no row
of any shot holds `997` or `[?`. The PNG renderer paints its own dark page under every shot, so
shot 02's light fills stand on a dark page there; in a real light terminal the page is light.
