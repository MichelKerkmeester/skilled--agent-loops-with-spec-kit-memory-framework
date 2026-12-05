# Review Record

Each cut was reviewed once in full and its fixes were re-read. Cut 1's Z2 round 1 ran on Fable 5.2 medium (`review-020-010-cut1-z2-r1.md`, REVISE with 0 P0, 4 P1 and 9 P2), its fix round landed and the Opus 5.5 medium round 2 re-check returned PASS with 0 P0, 0 P1 and 4 P2 (`review-020-010-cut1-z2-r2.md`). The four round 2 findings were settled in a polish round the coordinator read: N1 and N4 fixed, N2 and N3 recorded as known limits. Cut 2's Z2 is an Opus 5.5 medium read of the split from `2c389fca444` to `eb97668426e` (`review-020-010-cut2-z2-r1.md`, PASS with 0 P0, 0 P1 and 2 P2). Its three fix rows were built in the build of 020.011 and are in the integration head this unit closes at. Operator answer Q127 moved reviews from Fable to Opus 5.5 medium, so the review criterion accepts a `fable` or an `opus` row at medium effort, as 020.006 and 020.007 do. The reviews are in `.skilled/skills/.state/openbot-build/`.

| Finding | Where | Model | Effort | Verdict |
|---------|-------|-------|--------|---------|
| cut 1 z2 r1: `cd4893e3e24` to `87f448f4a6b` | REVISE, P0 0, P1 4, P2 9 | fable | medium | revise |
| F1 (P1): `super::super` and `crate as` passed the import check | `9af63f8fa21`, red by mutation before the fix | opus | medium | pass |
| F2 (P1): the ratatui column was not checked and `layout/` and `text/` were outside the look check | `e93eb1981d4`, red by mutation before the fix | opus | medium | pass |
| F3 (P1): the frame writer needed two runs for one frame | `0e07abfc69c`, one run now rewrites every frame | opus | medium | pass |
| F4 (P1): chat and expired notes did not follow the `note` role | `7f003bd5eb7`, golden unchanged, a bold `note` turns the chat and inbox frames red | opus | medium | pass |
| F5, F6, F7 (P2): the test-only cut, the look words, the empty walk, three untested rules, the border `match` | `43633100f00`, each form red by mutation | opus | medium | pass |
| F8, F11 (P2): tier tests, accessors with no caller | `a44395211ac` | opus | medium | pass |
| F9 (P2): distinct run glyphs, Mono symbols equal colour | `067d097c650` | opus | medium | pass |
| F10 (P2): palette test on the panel's own box | `e5bdbfd2690` | opus | medium | pass |
| F12 (P2): gallery README and stale comments | `0970385ecc1` and `43633100f00` | opus | medium | pass |
| F13 (P2): Mono and ASCII frames at 120x40 | `d737354687f`, written on `cd4893e3e24` and passing at the head | opus | medium | pass |
| cut 1 z2 r2: re-check of `c705341a768` to `ee3f471bbe9` | PASS, P0 0, P1 0, P2 4 | opus | medium | pass |
| N1 (P2): a wrapped test-only item hid the code after it | `465343af0fb`, red with both mutations first | opus | medium | pass |
| N2, N3 (P2): two import forms and two colour forms pass the scanners | `42303217b9b`, recorded as known limits in `implementation-summary.md` and at the top of `tests/architecture.rs` | opus | medium | pass |
| N4 (P2): the tier pick inside `Look::role` was unproven | `b764e6d421e`, red with the resolver forced to the 16 tier | opus | medium | pass |
| cut 2 z2 r1: `2c389fca444` to `eb97668426e` | PASS, P0 0, P1 0, P2 2 | opus | medium | pass |
| P2-1: 133 moved items made `pub(crate)` where the design planned 18 | Ruling: no narrowing, the count recorded as a known limit in `design/ui-architecture.md` section 11, `cefabe56671` | opus | medium | pass |
| P2-2: the grant confirm guard had no test | `grant_key_without_the_confirm_step_grants_nothing` in `src/update/overlay.rs`, `d7f09b375ef`. The update guard repeats the layout's own confirm check, so the test turns red only when both are removed. It passes in the whole suite at the close | opus | medium | pass |
| P2-2: the file list's `Ctrl+L` pass had no test | `file_list_passes_the_exit_redraw_and_suspend_keys` in `src/state/chat.rs`, `55a48111a55`, red with the `Ctrl+L` arm removed. It passes in the whole suite at the close | opus | medium | pass |
