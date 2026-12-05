# Review record

Every review of this child, in order. The plan rounds below ran before any shot existed. Their last cell is the commit that fixed them, so no plan row ends in a verdict cell and none is counted by the before-set or after-set checks.

## Plan review rounds

| Round | Commit reviewed | Model | Effort | Verdict | Findings | Fixed in |
| --- | --- | --- | --- | --- | --- | --- |
| r1 | `7c60db54594` | fable | medium | revise | 18 (P1 and P2) | `f13abc162a9`, `c3cbcb6778f` |
| r2 | `c3cbcb6778f` | fable | medium | revise | 3 (1 P1, 2 P2) | `edeb30dac3e` |
| r3 | `edeb30dac3e` | fable | medium | revise | 2 (2 P1) | `71384e56697` |
| r4 | `71384e56697` | fable | medium | pass | 1 (1 P2) | `7568fc6bb53` |

## Before-set review rounds

Each round's last cell names the commit that fixed it, so these rows are not counted by the before-set or after-set checks either.

| Round | Commit reviewed | Model | Effort | Verdict | Findings | Fixed in |
| --- | --- | --- | --- | --- | --- | --- |
| r1 | `211659f8ff2` | fable | medium | revise | 7 (1 P1, 6 P2) | `40bcf40eb75` |
| r2 | `40bcf40eb75` | fable | medium | pass | 2 (2 P2) | the commit that follows `40bcf40eb75` |

## Before-set and after-set reviews

| Commit | Finding | Model | Effort | Verdict |
| --- | --- | --- | --- | --- |
| `40bcf40eb75` | Before set, round 2: 2 P2 (shell history from the window launcher, the no-automation note), both fixed in the commit that follows | fable | medium | pass |
| z2 r1: Opus medium review of the before and after sets at `ea6fdf3f5a2` | PASS, P0 0, P1 0, P2 2 (a stale sentence in the published index, T014 silent on the retaken phone pictures), both fixed in `60a1f81231e` | opus | medium | pass |
| z2 r2: narrow re-check of `60a1f81231e` | PASS, P0 0, P1 0, P2 0 | opus | medium | pass |
