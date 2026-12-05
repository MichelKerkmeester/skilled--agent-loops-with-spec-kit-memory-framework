#!/usr/bin/env bash
#
# Regenerates the two frame documents from what the crate's tests draw.
#
# Run it by hand after an intended change to a glyph or a column width. It turns the frame
# comparisons into writes, copies the documents to the packet files CI diffs, then reruns
# the suite plainly and names every test that is still red, so a test that spells a glyph
# in its own assertion is reported rather than silently rewritten.
#
# It never runs in CI. A writer in CI would make a design regression pass as a rewrite.

set -euo pipefail

# The script sits in design/, so the crate is one level up and the repository six.
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
crate="$(dirname -- "$here")"
root="$(cd -- "$here/../../../../../.." && pwd)"

design="$crate/design"
screen_design="$root/specs/system-skilled-bots/003-openbot-parity-build/003-terminal-screen/001-ux-and-component-map/design"
chat_design="$root/specs/system-skilled-bots/003-openbot-parity-build/010-conversations/001-chat-ux-and-pane-map/design"

# The write pass only has to draw every frame. A red test here is expected while the
# documents still hold the old rows, so its status is not this script's status.
BOTS_FRAMES_WRITE=1 cargo test --locked --no-fail-fast \
  --manifest-path "$crate/Cargo.toml" \
  --test panes --test chat --test answer_flow --test end_to_end || true

# Each crate document is a copy of one packet document, so the two move together.
copy_if_changed() {
  local from="$1"
  local to="$2"
  if cmp -s -- "$from" "$to"; then
    return
  fi
  cp -- "$from" "$to"
  printf 'copied %s\n' "$to"
}

copy_if_changed "$design/mockups.md" "$screen_design/mockups.md"
copy_if_changed "$design/chat-mockups.md" "$chat_design/mockups.md"

# A test that spells a glyph in its own assertion is not the writer's to change, so the
# leftovers are named instead of repaired, and their status is what this script returns.
status=0
run="$(cargo test --locked --no-fail-fast --manifest-path "$crate/Cargo.toml" \
  --lib --test architecture --test panes --test chat --test render_keys --test answer_flow \
  --test cli_client --test end_to_end --test gallery 2>&1)" || status=$?

printf '%s\n' "$run"
printf '%s\n' "$run" |
  awk '/^test .* \.\.\. FAILED$/ {
    name = $0
    sub(/^test /, "", name)
    sub(/ \.\.\. FAILED$/, "", name)
    print "still failing: " name
  }'
exit "$status"
