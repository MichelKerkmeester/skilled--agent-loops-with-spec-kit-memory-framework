#!/bin/bash
# Draws the component gallery, renders one picture per component of the reference and copies
# each into the skill's component folder.
#
# Every gallery entry is drawn on a desktop grid (no entry uses the 46x36 or 92x12 phone grid),
# so every picture goes to desktop/. A picture is not a proof, because a font differs by
# machine. The golden is the proof.

set -euo pipefail

H="$(cd "$(dirname "$0")" && pwd)"
R="$(git -C "$H" rev-parse --show-toplevel)"
CR="$R/.skilled/skills/system-skilled-bots/runtime/bots-tui"
SK="$R/.skilled/skills/system-skilled-bots"
REF="$SK/assets/screenshots/components/index.md"
DEST="$SK/assets/screenshots/components/desktop"
TARGET="${CARGO_TARGET_DIR:-$CR/target}"

cargo test -q --locked --manifest-path "$CR/Cargo.toml" --test gallery gallery_shows_every_component
GALLERY="$TARGET/tmp/gallery"

# The reference names its components in its table, one per numbered row.
names="$(sed -n 's/^| [0-9][0-9]* | \([a-z_]*\) | .*/\1/p' "$REF")"
count="$(printf '%s\n' "$names" | grep -c .)"
if [ "$count" -ne 29 ]; then
  printf 'shoot: the reference names %s components, not 29\n' "$count" >&2
  exit 1
fi

mkdir -p "$DEST"
for name in $names; do
  if [ ! -f "$GALLERY/$name.ans" ]; then
    printf 'shoot: the gallery wrote no frame for %s\n' "$name" >&2
    exit 1
  fi
  /usr/bin/python3 "$H/../capture/render.py" "$GALLERY/$name.ans" "$DEST/$name.png"
done
printf 'shoot: %s pictures in %s\n' "$count" "$DEST"
