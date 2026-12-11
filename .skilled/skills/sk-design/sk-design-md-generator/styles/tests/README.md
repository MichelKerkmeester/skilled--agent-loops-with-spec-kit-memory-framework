# styles/tests

## 1. OVERVIEW

The automated test suites for the styles library. Run with `node --test` on Node 22 or later.

## Contents

- `engine/`: flat-file retrieval engine tests.

## Architecture fit

`engine/index.mjs` aggregates the suite: `node --test engine/index.mjs`.
