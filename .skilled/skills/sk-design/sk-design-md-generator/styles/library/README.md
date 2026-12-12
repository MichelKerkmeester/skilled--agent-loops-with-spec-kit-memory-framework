# styles/library

## 1. OVERVIEW

The committed style corpus and its two manifests, side by side in one folder. This is the content
authority, and the flat engine reads from here.

## Contents

- `<slug>/`: the 1,341 per-style bundle folders. Each holds `DESIGN.md`, `design-tokens.json`,
  `tailwind-v4.css`, `css-variables.css`, `<slug>-canonical.json` provenance and a `source.md`.
- `crawl-manifest.json`: the extractor's crawl state, one row per Refero style.
- `retrieval-manifest.json`: the flat engine's freshness and index contract. It records per-bundle
  fingerprints so retrieval fails closed on stale or missing content.

## Do not hand-edit

The bundle folders are data, produced by the extractor (`../scripts/extract-refero.mjs`). Editing one by
hand desynchronizes it from the manifest fingerprints, and `style-library.mjs build --check` then fails.

## Architecture fit

Data only: no code (that is `../lib/`) and no tests (`../tests/`). The engine scans directories only, so
the manifest files and this README are never read as styles.
