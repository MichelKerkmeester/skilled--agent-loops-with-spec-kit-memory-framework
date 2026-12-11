Every value below came from the fixed table supplied with the task, applied to `src/style/sheet.rs` with no colour choices added.

## INKS (`SHEET.colors: Inks`)

| role | hex |
| --- | --- |
| dim | #818284 |
| accent | #00d892 |
| working | #00d892 |
| needs_you | #c58aff |
| error | #ff6285 |
| failed | #ff6285 |
| stale | #a3a4a5 |
| scheduled | #818284 |
| done | #818284 |
| stopped | #818284 |
| recurring | #818284 |
| tile_ink | #00d892 |
| tile_band | #002923 |
| code | #dedede |
| keyword | #c58aff |
| literal | #a3a4a5 |
| added | #00d892 |
| tab_ink | #dedede |
| tab_fill | #303235 |

`stale` is the one row whose table value is not in the file. It is written as `stale: YELLOW`, a bare word with no `tiers(...)` third argument to change, and giving it a `tiers(...)` wrapper would have raised the `hex(` count from 66 to 67, which the task's own invariant forbids. It was left untouched.

`text: DEFAULT` and `unknown: DEFAULT` were held as instructed.

## SURFACES (`SHEET.surfaces.dark`, one `pair(` per plane, tiers in order fill, text, muted, question, working, failed)

| plane | fill | text | muted | question | working | failed |
| --- | --- | --- | --- | --- | --- | --- |
| chrome | #181a1d | #dedede | #a3a4a5 | #c58aff | #00d892 | #ff6285 |
| raised | #1f2124 | #dedede | #a3a4a5 | #c58aff | #00d892 | #ff6285 |
| selection | #303235 | #dedede | #bababb | #c58aff | #00d892 | #ff7a96 |

`SHEET.surfaces.light` and `LIGHT` were left alone.
