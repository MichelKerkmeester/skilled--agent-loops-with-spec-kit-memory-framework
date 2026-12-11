GATE 3 IS PRE-RESOLVED. DO NOT ASK THE DOCUMENTATION-SCOPE QUESTION.

You are a non-interactive dispatched worker. AI_SESSION_CHILD=1 and SYSTEM_SPEC_GATE_ENFORCE=0 are
set in your environment, which this repository's AGENTS.md defines as the autonomous child-dispatch
exemption: the spec-folder question is pre-resolved and MUST NOT be asked. No answer can reach you.
Your write authority is already bound. The spec folder is:
  specs/system-speckit/031-system-speckit-v4/050-ci-cleanup-pi-proof
Proceed directly to the work. Do not print A/B/C/D options. Do not stop to confirm anything.

PERSONA
You are @markdown, a LEAF documentation executor at depth 1. You apply literal text replacements to one
spec document and return one handback block. Nested dispatch is illegal: do not start another pi, cli or
agent process.

Repo root: the current working directory (all paths from there).
P = specs/system-speckit/031-system-speckit-v4/050-ci-cleanup-pi-proof

ROLE
First run the STEP 0 command exactly as written, if the body has one. Then apply the numbered EDITS below to the one TARGET file, exactly as written. Each EDIT gives the OLD text,
copied from the file as it is now, and the NEW text that replaces it. An INSERT gives an ANCHOR line
that exists in the file and the NEW lines to add directly after it.

DON'T
- No git state change of any kind. No nested CLI, no agent dispatch, no commands beyond STEP 0 and VERIFY.
- Do not reword, reorder or "improve" anything outside the EDITS. Do not touch any other file.
- If an OLD text or ANCHOR line is not found exactly once, skip that EDIT, do the rest, and report it
  under failures. Never guess a nearby match.

TARGET: P/implementation-summary.md

EDIT 1
OLD:     recent_action: "T001-T014 done: live Pi proof, six CI surfaces green, packet validates strict"
NEW:     recent_action: "T001-T016 done: main merged, merged tree verified"

EDIT 2
OLD:     next_safe_action: "Commit on the worktree branch, merge main, re-verify"
NEW:     next_safe_action: "Push after the operator's yes, watch CI, remove the worktree"

EDIT 3
OLD:     completion_pct: 80
NEW:     completion_pct: 90

EDIT 5
OLD: | The operator chose to publish local main as it stands, which carries the other session's two commits along with this phase |
NEW: | The operator chose to publish local main as it stands, which carries the other session's two commits along with this phase. The other session pushed them itself first, so this phase's push no longer carries them |

EDIT 6 (the guard row of the Verification table: replace it, then add three rows after it)
OLD: | `node .skilled/bin/compiled-route-guard.cjs` | STALE. One hub reports a stale manifest while the other five are fresh. Open until the post-merge re-mint under REQ-005 and AC-008 |
NEW: | `node .skilled/bin/compiled-route-guard.cjs` on the merged tree `0b39a1f6c3` | PASS. All seven hubs fresh, exit 0 |
| Hermes sync, frontmatter, graph compiler, freshness and link checks on the merged tree | PASS. 70 copies in sync, 0 violations, VALIDATION PASSED, 15/15 fresh, 0 broken, all exit 0 |
| Deep-loop contract tests and advisor routing and ratchet tests on the merged tree | PASS. 42 passed and 28 passed, exit 0 |
| `node .skilled/bin/compiled-route-admission.cjs --all` on the merged tree | WARN. Six hubs pass. sk-design reports 1 drift, the same as on origin/main, and CI runs this check with --warn-only |

EDIT 8 (INSERT one paragraph directly after this ANCHOR line, with one blank line before it)
ANCHOR: The live-proof captures and the dispatch trail first lived in scratch/. They moved to evidence/ before the commit, because the packet docs cite them and the spec-kit folder rules keep cited files out of scratch/.
NEW:

Main was merged into the worktree branch twice. The first merge, f127890ea7, was clean. The other session then pushed main to 80dc0a118d, and the second merge, 0b39a1f6c3, conflicted on the generated Hermes mirrors of cli-hermes, cli-opencode and cli-pi, because both sides had regenerated them. The conflict was resolved by taking main's copies and regenerating every Hermes mirror from the merged sources, which also refreshed the drifted sk-design mirror.

EDIT 9
OLD: T001-T012 are done and T013-T017 are open. Nothing is committed, merged or pushed yet.
NEW: T001-T016 are done and T017 is open. The work is committed and merged on the worktree branch, and nothing is pushed yet.

VERIFY - run these, paste each command with its result line
  grep -c 'STALE\|pending' specs/system-speckit/031-system-speckit-v4/050-ci-cleanup-pi-proof/implementation-summary.md   # expect 0
  grep -c '0b39a1f6c3' specs/system-speckit/031-system-speckit-v4/050-ci-cleanup-pi-proof/implementation-summary.md      # expect 2
  grep -c '<!-- /\?ANCHOR:' specs/system-speckit/031-system-speckit-v4/050-ci-cleanup-pi-proof/implementation-summary.md   # expect 12

HANDBACK - emit exactly this, last thing in your reply
PI_HANDBACK
status: <done|blocked>
summary: <two sentences>
files_changed: <count and path>
edits_applied: <the EDIT numbers applied>
edits_skipped: <none, or each EDIT number with the reason>
verification: <each VERIFY command with its result line>
failures: <none, or what blocked and where you stopped>
