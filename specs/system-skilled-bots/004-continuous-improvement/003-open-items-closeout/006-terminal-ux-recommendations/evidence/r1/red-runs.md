# Review r1 fixes: red runs

Each behaviour finding of review r1 was confirmed against the code at `b6e8e5172f9` with a test that failed first. The output below is the red run, `cargo test --locked --lib -- <name>`, taken before each fix. The walk test first passed by accident, because a failed bot placed before the others in the status payload keeps its place under the stable sort once seen; the test now puts it last, which is the order that makes the column skip, and then it failed as the review's probe did.

| Finding | Test | Red | Fix |
|---|---|---|---|
| P1-1 finish line named twice when the Activity read lands after the window | `a_finished_send_is_named_once_when_the_read_lands_late` (reads at 13 s and 16 s) | `left: Some(21000)`, `right: Some(15000)` at the 16 s read | A chat send records the bot and outcome it named (`State::announced`); the Activity read that sees that run end drops it whatever the window, and the note waits while the run still reads as working |
| P2-1 Alt+J skips bots once a shown bot stops being news | `alt_j_walks_past_an_unseen_bot_without_skipping` | walk `["w", "f", "w", "x", "y"]` against `["w", "f", "x", "y", "w"]` | A bot whose failed run was cleared by showing it keeps its rank until the next status read (`State::held_rank`) |
| P2-2 Alt+N drops a half-typed answer | `alt_n_keeps_a_half_typed_answer` | `left: ""`, `right: "ok"` | The typed line is kept by item (`State::answer_drafts`) and the prompt opens on it, in typing, when the walk returns |

P2-3 and P2-4 are wording: the USER-GUIDE rows and the crate README key table now carry the Option-as-Meta clause and the three Alt rows, `next_needs_you_steps_in_inbox_order_and_wraps` is `next_needs_you_steps_oldest_first_and_wraps`, and BOT-100's anchor row says oldest first. USER-GUIDE section 6.4 now names the kept draft and the cleared Inbox filter.

## Red output

```text
test update::attention_tests::alt_j_walks_past_an_unseen_bot_without_skipping ... FAILED
test update::attention_tests::a_finished_send_is_named_once_when_the_read_lands_late ... FAILED
thread 'update::attention_tests::alt_j_walks_past_an_unseen_bot_without_skipping' (280715316) panicked at src/update/attention_tests.rs:474:5:
assertion `left == right` failed
  left: ["w", "f", "w", "x", "y"]
 right: ["w", "f", "x", "y", "w"]
thread 'update::attention_tests::a_finished_send_is_named_once_when_the_read_lands_late' (280715315) panicked at src/update/attention_tests.rs:436:9:
assertion `left == right` failed: the read at 16000 named the run again
  left: Some(21000)
 right: Some(15000)
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 563 filtered out; finished in 0.00s
test update::attention_tests::alt_n_keeps_a_half_typed_answer ... FAILED
thread 'update::attention_tests::alt_n_keeps_a_half_typed_answer' (280734531) panicked at src/update/attention_tests.rs:491:5:
assertion `left == right` failed: the typed answer came back
  left: ""
 right: "ok"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 565 filtered out; finished in 0.01s
```
