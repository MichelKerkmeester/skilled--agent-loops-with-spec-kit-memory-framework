# styles/library

## 1. OVERVIEW

The committed style-corpus **data** and its manifests. This is the content authority, and the flat
engine reads from here.

## Contents

- `bundles/`: the 1,290 per-style bundle folders (the raw corpus). See its own README.
- `manifests/`: the retrieval manifest (the flat engine's freshness/index contract).

## Architecture fit

Data only: no code (that is `../lib/`) and no tests (`../tests/`).
