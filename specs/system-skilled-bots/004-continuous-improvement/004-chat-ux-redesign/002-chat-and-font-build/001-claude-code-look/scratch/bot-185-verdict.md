# BOT-185 verdict, the chat draws as an open transcript

Run of `.skilled/skills/system-skilled-bots/manual-testing-playbook/terminal-screen/claude-code-look.md`,
both executor variants, 2026-12-07 about 18:08 local. Each run went in a detached tmux session on a
clean environment (`env -i HOME PATH TERM LANG VARIANT`) because the recursion guard refuses a bots
run inside an AI session. The scenario's own bash block ran unmodified, appended only with its
artifact copy step.

## 1. Verdicts

| Variant | Verdict | Executor the run used | Signal lines held |
|---|---|---|---|
| `stub` | **PASS** | `cli-codex` through the stand-in shim at `$W/bin/codex` | 17 of 17 |
| `external` | **PASS** | `cli-pi` on llmgateway `glm-5.3-flash` | 17 of 17 |

Pass in the scenario means every expected line holds in the variant run, and every one did. A skip
required no tmux, no cargo, a failing release build, a refused run, or for the external variant a
missing or logged-out `pi`. None of those happened, so this report holds no SKIP row.

## 2. What the external bot ran on

The model was **`glm-5.3-flash` on provider `llmgateway`**, as the run record shows. The receipt is
the pi session log the dispatch wrote inside the external world's checkout:

`~/.pi/agent/sessions/--private-var-folders-3c-zfqcqsts0kn19cgblj82gqhm0000gn-T-tmp.tf8SNW8WoD-checkout--/2026-12-07T17-08-33-785Z_1f3c9ea9-4634-4f07-bed0-5dd9e59947b2.jsonl`

Its assistant message carries the provider's own accounting, which a stand-in could not produce:

```
line6 type=message ts=2026-12-07T17:08:35.058Z role=assistant model=glm-5.3-flash
      usage={"input":1695,"output":58,"reasoning":55,"totalTokens":1753,...} stop=stop
      text="look answer"
```

Three things make that log the external run's own record rather than a stray session. Its folder name
holds `tmp.tf8SNW8WoD`, which is the world path the external log printed (`world: /private/var/folders/3c/zfqcqsts0kn19cgblj82gqhm0000gn/T/tmp.tf8SNW8WoD`).
There is no session folder for the stub world `tmp.rvPlyIky2S`, which is what a stub run should look
like. And the user turn in it carries the `pb-look` conversation with `<human> hello look`, the same
line the scenario sends.

Caveat on provenance: the bots-side run record under `$W/skilled/.../runs/20261207T170833Z-fc7cc524/`
is gone, because the scenario's teardown runs `rm -rf "$W"` after the artifact copy. The surviving
run record is the pi session log above. The BOT.md that drove it was
`runtime: {kind: cli-pi, model: glm-5.3-flash}` with a body instructing one line, `look answer`.

The external reply was exactly one line, so failure-triage item 4 (reply longer than one line) did not
trigger.

## 3. Stub variant, every expected signal with its proof

Turn 1 and 2, at 132x30. Proofs are `stub.log` lines and rows of `stub/wide.txt`.

1. `found: look answer`: stub.log `found: look answer`, printed by `wait_for`.
2. The row holding `hello look` has `▎` before it: stub.log and wide.txt row 19, `│   ▎ hello look`.
3. The row holding the reply has `●` before it: row 22, `│   ● look answer`.
4. No row holds `┌` or `└`: stub.log `box corners: 0`, over the whole 30-row frame.
5. A row reads `╭─ pb-look` as the input's top edge: row 25, `│   ╭─ pb-look ─────...─────╮`.
6. The row under the input's bottom edge holds `main`, `2 messages` and `Enter send`: the bottom edge
   is row 27 (`╰─────╯`) and row 28 reads `│     main  ·  2 messages  ·  Enter send  Ctrl+J new line  Esc leave`.
7. Row 1 carries exactly one background escape, the one in front of ` 4 Chat `: stub.log
   `row 1 fills: 1` and the printed escape `^[[48;2;95;95;95m 4 Chat `, whose text follows the escape
   directly.
8. The last row carries no background escape: stub.log `last row fills: 0`, read from row 30 of
   `wide.ans`.

Turn 3, at 80x24.

9. The status row holds `main` and `2 messages` and no `Enter`: narrow.txt row 22,
   `     main  ·  2 messages`. That row holds no `Enter` on its face, and the key row moved to row 24.

Turn 4, after ten draft lines.

10. The input's top edge reads `↑ 4 more lines`: draft.txt row 20,
    `│   ╭─ pb-look ─────...───── ↑ 4 more lines ─╮`.
11. The draft shows six rows and counts the rest: stub.log `draft rows shown: 6`, matching draft.txt
    rows 21 to 26 (`draft line 5` through `draft line 10`) under the count of 4 held back.

Turn 5, under `--nerd-font`.

12. U+F06A9 before `pb-look` and U+E0A0 before `main`: stub.log `bot icon: 1  branch icon: 1`. I
    rechecked the bytes myself, and row 28 of nerd.txt holds `ee 82 a0 20 6d 61 69 6e`, U+E0A0 then
    ` main`, while the input top edge holds `f3 b0 9a a9 20 70 62 2d 6c 6f 6f 6b`, U+F06A9 then
    ` pb-look`.
13. Neither code point draws without the flag: my own count over `stub/wide.txt` from turn 1 gave
    `boticon=0` and `branchicon=0`.

Turn 6, under `--ascii`.

14. Your line's mark is `|`: ascii.txt row 19, `|   | hello look`.
15. The reply's mark is `+`: row 22, `|   + look answer`.
16. The input's top-left corner is `+`: row 25, `|   +- pb-look ─────...─────+`.
17. No non-ASCII cell: stub.log `non-ascii cells: 0`, from `LC_ALL=C grep -c '[^ -~]'`.

## 4. External variant, every expected signal with its proof

Same checks over `external.log` and `external/*.txt`, which are that run's own artifacts.

Turn 1 and 2, at 132x30.

1. `found: look answer`: external.log `found: look answer`.
2. The row holding `hello look` has `▎` before it: wide.txt row 19, `│   ▎ hello look`.
3. The row holding the reply has `●` before it: row 22, `│   ● look answer`.
4. No row holds `┌` or `└`: external.log `box corners: 0`.
5. A row reads `╭─ pb-look` as the input's top edge: row 25, `│   ╭─ pb-look ─────...─────╮`.
6. The row under the input's bottom edge holds `main`, `2 messages` and `Enter send`: bottom edge row
   27, status row 28 `│     main  ·  2 messages  ·  Enter send  Ctrl+J new line  Esc leave`.
7. Row 1 carries exactly one background escape, the one in front of ` 4 Chat `: external.log
   `row 1 fills: 1` and `^[[48;2;95;95;95m 4 Chat `.
8. The last row carries no background escape: external.log `last row fills: 0`.

Turn 3, at 80x24.

9. The status row holds `main` and `2 messages` and no `Enter`: narrow.txt row 22,
   `     main  ·  2 messages`.

Turn 4, after ten draft lines.

10. The input's top edge reads `↑ 4 more lines`: draft.txt row 20,
    `│   ╭─ pb-look ─────...───── ↑ 4 more lines ─╮`.
11. The draft shows six rows and counts the rest: external.log `draft rows shown: 6`.

Turn 5, under `--nerd-font`.

12. U+F06A9 before `pb-look` and U+E0A0 before `main`: external.log `bot icon: 1  branch icon: 1`. My
    own byte read of nerd.txt row 28 gave `ee 82 a0 20 6d 61 69 6e`, and the input top edge gave
    `f3 b0 9a a9 20 70 62 2d 6c 6f 6f 6b`.
13. Neither code point draws without the flag: my own count over `external/wide.txt` gave
    `boticon=0` and `branchicon=0`.

Turn 6, under `--ascii`.

14. Your line's mark is `|`: ascii.txt row 19, `|   | hello look`.
15. The reply's mark is `+`: row 22, `|   + look answer`.
16. The input's top-left corner is `+`: row 25, `|   +- pb-look ─────...─────+`.
17. No non-ASCII cell: external.log `non-ascii cells: 0`.

## 5. Why the two frame sets are not byte identical

`cmp` reports all five frames differ between the variants, and every difference is a volatile age
stamp that the screen repaints, not a look difference. The wide frame differs on row 1 only,
`read 2s ago` against `read 3s ago`. The other frames differ on `read Ns ago` and on the side panel's
`Run ended Ns ago`. No glyph, edge, mark, status field or fill differs, so the look holds on both
executor paths.

## 6. Timing and caveats

Both runs were quick: the stub run ended 12s after launch and the external run 14s, with the external
model turn taking 1.235s from user message to assistant message.

Two caveats. The release build was a cache hit both times (`Finished release profile ... in 0.15s` and
`0.16s`), so the frames were drawn by a binary cargo considered current for the checked-in sources, not
by a from-scratch compile. And the frames were read at whatever moment the block's `sleep 1` landed,
which is why the age stamps vary.

## 7. Artifacts

`stub.log`, `external.log`, and `stub/` and `external/` each holding `wide.txt`, `narrow.txt`,
`draft.txt`, `nerd.txt` and `ascii.txt`. `block.sh` is the exact script both runs executed.
