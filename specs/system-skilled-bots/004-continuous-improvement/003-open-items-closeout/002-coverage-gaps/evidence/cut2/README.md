# Cut 2 comparison shots retaken

Both binaries were built with `cargo build --release --locked` from `git archive` copies of `.skilled/crates/bots-tui` at `2c389fca444` (cut 2 base) and `eb97668426e` (cut 2 end), each with its own target folder in a session scratch folder. The harness is this child's copy in `scratch/capture/`, run with `--set before --no-window`, `BC_BIN`, `BC_SHOTS`, `BC_OUT` and 008's Menlo `render.py` as `BC_RENDER`. The fake CLI is the crate's `tests/fixtures`, unchanged between the two takes.

## The shot list

`scratch/capture/shots-cut2.tsv` comes from `scratch/capture/make-cut2.py`. It takes the rows of 020.008's before list and the steps and the expected text from 020.008's after list for the same state, because the after list was written against the redesigned screen. Size, scenario, env and args are the before list's on every row.

The list holds 86 rows. The before list's row 29, `chat-no-bot`, is dropped: it waits on `Chat · choose a bot` and expects `No bot chosen. Press b to choose one.`, and start-up always chooses a bot when any is listed (`runtime/bots-tui/src/update/chat.rs`, the start-up choice), so that state cannot be reached from start-up and the shot could only ever be taken at the timeout. The after list has no row for it for the same reason. Whether a later path reaches the `No bot chosen` welcome (`components/empty_state.rs`, `components/welcome.rs`), for example a chosen bot that disappears, is not traced here and is handed to child 009's screenshot refresh, or to child 007 if the state is to be removed.

## Counts

| Run | Binary | Rows | Settled | Nosettle | Taken at timeout | Record |
|---|---|---|---|---|---|---|
| Old list, first take | end `eb97668426e` | 87 | 25 | 3 | 59 | `old-list-end-run.tsv` |
| New list | end `eb97668426e` | 86 | 76 | 10 | 0 | `new-list-end-run.tsv` |
| New list | base `2c389fca444` | 86 | 76 | 10 | 0 | `new-list-base-run.tsv` |

The old list reproduces the 59 timeouts AC-013 recorded. The new list settles every shot on its own text on both binaries: 76 settle and stop, and the 10 the list marks `nosettle` (a spinner or a loading line) are saved the moment their text shows, which is the shot they are meant to be. A check of field 9, the expected text, against each saved frame's text found it in 86 of 86 frames on each binary.

## AC-013 equality

`equality.sh` holds the masks and takes two frame folders. The frames it compares are committed under `frames/base/` and `frames/end/`, 86 `.ans` files each, so the count reruns with:

```bash
bash equality.sh frames/base frames/end
```

which prints:

```text
ages=83/86 all=84/86 left: 33-chat-sending 34-chat-working
```

- Ages masked: 83 of 86 equal.
- Ages, the wall-clock expiry (`until HH:MM`) and the temp root (`/tmp/bc.ROOT`) masked: 84 of 86 equal.
- The two left are nosettle shots of a spinner: 33 and 34 differ by one spinner frame, which is timing and not drawing. `residual-diffs.txt` holds both diffs whole, base first and end second, with escapes stripped and the same masks applied.

Run over the first take's 87 frames, the same script printed `ages=81/87 all=84/87 left: 01-activity-loading 33-chat-sending 34-chat-working`, the counts recorded before this retake, so the script and the earlier prose agree. Shot 01 is a nosettle loading frame and differed then by whether the inbox read had landed when it was saved; this take caught both binaries at the same moment.

BSD `sed` has no `\b`, so a mask written as `sed -E 's/[0-9]+[smhd]\b/…/'` masks nothing on macOS. The script uses `perl`.
