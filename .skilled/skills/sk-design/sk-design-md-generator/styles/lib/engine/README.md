# styles/lib/engine

## 1. OVERVIEW

The flat-file retrieval engine and the facade over it. Every query and hydration reads the committed
flat files, and no database is involved.

## Key files

- `style-library.mjs`: the facade: `runQuery` / `runHydrate`. The single boundary every corpus consumer
  calls. It exports the default corpus and manifest paths, and hydration returns bundle-relative
  artifact paths.
- `rank-lexical.mjs`: orders the eligible set with a bounded scan of each DESIGN.md. Its limits cover
  the whole corpus and the largest DESIGN.md, and a scan a limit cuts short, or a document it clips,
  reports `degraded: true`.
- Flat-file lanes: `cards.mjs`, `eligibility.mjs`, `ordering.mjs`, `hydrate.mjs`, `manifest.mjs`,
  `corpus-use-proof.mjs`.

## Architecture fit

Eligibility-first, then ranking, then hydration: read from `../../library/`. Tests live in
`../../tests/engine/`.
