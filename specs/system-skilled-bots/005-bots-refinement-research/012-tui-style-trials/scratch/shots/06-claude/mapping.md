The values below came from the fixed table, applied with no colour choice of my own.

## Inks

| role | hex |
| --- | --- |
| dim | #b0aea5 |
| accent | #faf9f5 |
| working | #b0aea5 |
| needs_you | #d97757 |
| error | #e5534b |
| failed | #e5534b |
| stale | #e3dacc |
| scheduled | #87867f |
| done | #87867f |
| stopped | #87867f |
| recurring | #87867f |
| tile_ink | #faf9f5 |
| tile_band | #3d3d3a |
| code | #faf9f5 |
| keyword | #f5e3c7 |
| literal | #b0aea5 |
| added | #e3dacc |
| tab_ink | #faf9f5 |
| tab_fill | #3d3d3a |

## Surfaces (dark)

| plane | fill | text | muted | question | working | failed |
| --- | --- | --- | --- | --- | --- | --- |
| chrome | #1f1e1d | #faf9f5 | #b0aea5 | #e08a6d | #faf9f5 | #f06a62 |
| raised | #262624 | #faf9f5 | #b0aea5 | #e3906f | #faf9f5 | #f2716a |
| selection | #3d3d3a | #faf9f5 | #cfcdc4 | #eda083 | #faf9f5 | #ff958e |

Applied in `src/style/sheet.rs` only: the third argument of every `tiers(...)` call in `SHEET`'s `colors: Inks` block and in `SHEET.surfaces.dark`. `text` and `unknown` stay `DEFAULT`, the 16-colour and 256-colour arguments are untouched, and `LIGHT` with `surfaces.light` is unchanged.

One structural note: `stale` had no third argument to change, being `stale: YELLOW`, so it became `tiers(YELLOW, YELLOW, hex("#e3dacc"))` to carry the table's value while keeping its 16-colour and 256-colour words at yellow. That single new call is why `grep -c 'hex('` reads 67 after the edit against 66 before.

Consequence for the copy: the in-file test `dark_page_inks_hold_the_agent_app_roles` still asserts the previous palette and now fails on the rgb expectations (`dim at truecolor`: Rgb(176, 174, 165) against Rgb(175, 175, 175)); the 256-colour expectations still pass. It was left alone because the instruction was to change only the third argument of `tiers(...)`.
