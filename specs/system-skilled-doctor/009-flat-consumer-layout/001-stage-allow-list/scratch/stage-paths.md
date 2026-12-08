# Paths a staged re-pin reads

Read from `repinRun` and `repinUnderLock` in `.skilled/commands/doctor/scripts/overlay-engine.cjs` on 2026-12-08, before the change.

| Reader | What it opens in the staged tree | Covered by |
|--------|-----------------------------------|------------|
| `createContext` | `.skilled-overlays.json` at the tree root, then the overlay folder's manifest, state and lock | the setting file, the overlay folder |
| `analyze`, `writeBackup`, `upstreamLosses`, `repinWrites` (apply) | every overlay `destination` and remove-root `paths`, and the overlay sources | the top level of each destination and path, the overlay folder |
| layout-link checks | each `layoutLinks[].path` and `replaces.path` | the top level of each link path |
| `unownedDrift`, `treeShapeProblems`, `repinWrites` (copy) | paths under the repin roots | `repin.roots` |
| `rootFileChanges` | upstream only; it names `rootFiles` | `repin.rootFiles` (copied anyway) |
| `notCopiedChanges` | `lstat` of the top-level entry of each upstream change outside the roots: is it a real entry or a link | each such top-level entry copied by kind only, a folder empty |
| run record | `pathExists(repin-runs/<new id>)` to pick a free id, then writes the new run; no past run is read | `repin-runs/` left out |

Not read in a stage: `regenerate` and `verifyGenerated` are skipped (`repinWrites`), and `generated` feeds only the commit-time write check (`writeCheckSettings`).
