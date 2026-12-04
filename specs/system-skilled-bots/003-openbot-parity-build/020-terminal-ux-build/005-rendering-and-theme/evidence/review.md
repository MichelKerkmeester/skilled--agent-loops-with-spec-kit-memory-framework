# Review Record

The build, diff `241727126ba..8b37148a121`, was read by a Fable 5.2 medium review (Z2 round 1). It returned VERDICT revise with 0 P0, 2 P1 and 6 P2. The review is `.skilled/skills/.state/openbot-build/review-020-005-z2-r1.md`. The fix round answered each finding with a new commit, red first, and added Q121 and plan rows 1, 2 and 6 under the coordinator's rulings. Each has a `z2-` row below with its fix commits.

A Fable 5.2 medium narrow re-review of the fix round, `7512c8fc69d` to `1d411c05a06` (Z2 round 2), returned VERDICT pass with 0 P0, 0 P1 and 5 P2. The review is `.skilled/skills/.state/openbot-build/review-020-005-z2-r2.md`. It read every round 1 finding closed, so each `z2-` row reads `pass`, ran 57 mutations, and named P2-1 to P2-5 and O-1 outside the diff.

The close batch answers those six and three confirmed trial-review findings (`unit-020-004-mouse-r2a-task.md` row 6), one commit each, red first, on `686d4fd871b`. Their `z2r2-` and `trial-` rows read `open` until the coordinator's narrow Opus 5.5 medium check (Q127). That check, `.skilled/skills/.state/openbot-build/review-020-005-close-narrow-r1.md`, read the nine commits `1d8b65ebc78` to `cccae563249` and returned PASS with 0 P0, 0 P1 and 4 P2, so those nine rows read `pass`. Its four P2 items are fixed in 020.004 round 2B and recorded in the `close-r1-` rows, which read `open` until a later narrow check. Under Q127 the review criterion accepts a `fable` or an `opus` row at medium effort.

| Finding | Fix | Model | Effort | Verdict |
|---------|-----|-------|--------|---------|
| build: the build diff `241727126ba..8b37148a121`, Z2 round 1, VERDICT revise with 0 P0, 2 P1 and 6 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-005-z2-r1.md`. Its findings and fix commits are the rows below | fable | medium | revise |
| z2-P1-1 P1: a one-word list item loses a character | `7512c8fc69d` and the indent rule of `ff26d2bc007`. Round 2 swept 6,669 renders with no text lost | fable | medium | pass |
| z2-P1-2 P1: the theme list opens on System after `--theme` | `7a92e012a5b`, held by `tx_17_the_theme_list_opens_on_the_launch_theme` | fable | medium | pass |
| z2-P2-1 P2: a wrapped code line coloured wrong | `c5cfa7cf1be`, held by `tx_19_a_wrapped_code_line_keeps_its_colours_on_the_next_row` | fable | medium | pass |
| z2-P2-2 P2: markers drawn in six reply shapes | `bbe537dcecd`, each shape with a `tx_04_` case | fable | medium | pass |
| z2-P2-3 P2: the wheel moves the screen under the theme list | `08fd231c1da`, held by `tx_17_the_wheel_does_nothing_under_the_theme_list` | fable | medium | pass |
| z2-P2-4 P2: fourteen behaviours pass with the behaviour removed | `07a82617ff3`, `9440011b34f`, `afd94093472`, `e229d4ead35`, `c4ddceeb2e3` and `f4ab4e76647`. Round 2 ran all fourteen mutations red | fable | medium | pass |
| z2-P2-5 P2: three module guides behind the build | `d276521ac8a` | fable | medium | pass |
| z2-P2-6 P2: four small rendering and highlighting edges | `ff26d2bc007` | fable | medium | pass |
| z2-Q121: a failure holds the finished-run line for five seconds | `5add30f21a1`, held by `tx_08_a_failure_holds_the_line_for_its_five_seconds` | fable | medium | pass |
| z2-plan-1: the chat composer draws in every state with a bot | `fc595781cd5`, held by `chat_composer_draws_in_every_state_with_a_bot` and the held test | fable | medium | pass |
| z2-plan-2: a refused chat read reads as a sentence with a next step | `db785a9f826`, held by `a_chat_read_refusal_reads_as_a_sentence_with_a_step` | fable | medium | pass |
| z2-plan-6: the composer's surroundings in one test | `1d411c05a06`, and the overdraw fix and the short-body pin of ADR-009 | fable | medium | pass |
| build: the fix round `7512c8fc69d..1d411c05a06`, Z2 round 2, VERDICT pass with 0 P0, 0 P1 and 5 P2 | The review is `.skilled/skills/.state/openbot-build/review-020-005-z2-r2.md`. Crate suite 914 passed, 0 failed, fmt and clippy clean, strict validation passed | fable | medium | pass |
| z2r2-P2-1 P2: three-star runs draw stars and `2 ** 3 ** 2` loses its operators | `1d8b65ebc78`, red first, `tx_04_three_star_runs_draw_no_star_and_a_spaced_pair_is_text` failed with `["*both*"]` | opus | medium | pass |
| z2r2-P2-2 P2: a fence under a numbered item four deep is text | `4103e7efa4e`, red first, `tx_04_a_fence_under_a_numbered_item_opens_a_block` failed with no block under `10. step` | opus | medium | pass |
| z2r2-P2-3 P2: a held composer is still offered typing and loses its step once rows are drawn | `ee5b5b1a376`, red first, `chat_a_held_composer_offers_no_typing_and_keeps_its_step` failed on `type + Enter` in the empty state. The footer was already conditioned on the hold by 020.004 round 2A | opus | medium | pass |
| z2r2-P2-4 P2: five behaviours pass with the behaviour removed | `7cf9d30ec53`, test only, seven mutations each red: the other fence character, the list reach, the newer failure, `identity-unknown`, and the paint clip, skip and caret shift | opus | medium | pass |
| z2r2-P2-5 P2: the records read the build's gate | The records commit of the close batch: the gate rows at 946 passed, plan rows 1, 2 and 6 and their files in the summary | opus | medium | pass |
| z2r2-O-1: the cursor hides at 24 columns when a draft row fills the width | `d2176a01c39`, red first, `chat_the_caret_wraps_to_a_new_row_when_the_draft_fills_its_row` failed with 4 words at 24x8 | opus | medium | pass |
| trial-1: `code_spans` named as the block path though no screen calls it | `ca46bfdaa1e`, kept as the gallery's helper, the guide's row and tree line and the doc comment corrected | opus | medium | pass |
| trial-2: a fence under a parent item after a dedent out of a nested item is text | `28a2e79b6ec`, red first, `tx_04_a_fence_after_leaving_a_nested_item_opens_under_its_parent` failed with no block | opus | medium | pass |
| trial-3: a bullet mark left alone at the end of a narrow row | `7ec50f59437`, red first, `tx_04_a_deep_item_on_a_narrow_row_keeps_its_mark_with_its_text` failed with `"        - "` | opus | medium | pass |
| close-r1-P2-1 P2: an opening three-star run whose bold closes first still draws stars, and the summary claimed openings | `68e68898a65`, records: the summary claims closing three-star runs only and names `***both** it*` as not claimed | opus | medium | open |
| close-r1-P2-2 P2: the spaced-pair rule held only by both guards together | `68e68898a65`, test only: `a** b**` and `**a **` in `tx_04_three_star_runs_draw_no_star_and_a_spaced_pair_is_text`; each guard removed alone turned it red | opus | medium | open |
| close-r1-P2-3 P2: a multi-line draft drew a blank row after a full non-last line | `68e68898a65`, red first: the two-line case of `chat_the_caret_wraps_to_a_new_row_when_the_draft_fills_its_row` failed with a blank row; the `wrap_draft` guard alone is now held; ADR-010 reading 2 updated | opus | medium | open |
| close-r1-P2-4 P2: ADR-010 said the held step shows in every state, and 24x8 draws none | `68e68898a65`: ADR-010 qualified, and `chat_a_held_composer_offers_no_typing_and_keeps_its_step` pins the 24x8 reading | opus | medium | open |
