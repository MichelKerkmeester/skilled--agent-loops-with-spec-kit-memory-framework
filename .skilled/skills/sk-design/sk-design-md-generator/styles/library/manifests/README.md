# styles/library/manifests

## 1. OVERVIEW

The flat engine's manifest(s) over the bundle corpus.

## Contents

- `retrieval-manifest.json`: the flat engine's freshness + index contract over `../bundles/`. It records
  per-bundle fingerprints so retrieval can fail closed on stale or missing content.

## Architecture fit

This retrieval manifest is the engine's contract: `style-library.mjs build --check` fails when it no
longer matches the corpus.
