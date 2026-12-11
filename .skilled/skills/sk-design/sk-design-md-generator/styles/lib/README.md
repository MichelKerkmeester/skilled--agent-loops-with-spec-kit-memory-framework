# styles/lib

## 1. OVERVIEW

The importable source code for the styles library. Consumers import through this tree; nothing here is
generated or mutable.

## Contents

- `paths.mjs`: the single path seam. Every filesystem location (bundle root and manifests) resolves
  here, so the on-disk layout can move without editing the modules.
- `engine/`: the flat-file retrieval engine and the facade over it.

## Architecture fit

`engine/style-library.mjs` is the facade (`runQuery` / `runHydrate`) that all four design-mode corpus
consumers call. It reads flat files only. Data lives in `../library/` and tests in `../tests/`.
