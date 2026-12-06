# 1. Build a throwaway skilled tree with no crate and a stub binary that speaks the payload contract.
REPO_ROOT="$(git rev-parse --show-toplevel)"
NODE="$(command -v node)"
BOTS_CLI="$REPO_ROOT/.skilled/bin/bots.cjs"
W="$(cd "$(mktemp -d)" && pwd -P)" && echo "world: $W"
mkdir -p "$W/tree" "$W/bin"
printf '#!/bin/sh\nif [ "$1" = "--version" ]; then echo "bots-ui 0.0.0 contract 1"; exit 0; fi\necho "stub argv: $*"\nexit 7\n' > "$W/bin/bots-tui"
chmod +x "$W/bin/bots-tui"
# 2. Turn 1: the tree holds no crate.
"$NODE" "$BOTS_CLI" ui --repo "$REPO_ROOT" --skilled-tree "$W/tree" < /dev/null; echo "exit=$?"
# 3. Turn 2: the crate folder exists and the binary does not.
mkdir -p "$W/tree/.skilled/skills/system-skilled-bots/runtime/bots-tui"
"$NODE" "$BOTS_CLI" ui --repo "$REPO_ROOT" --skilled-tree "$W/tree" < /dev/null; echo "exit=$?"
# 4. Turn 3: a stub binary named in the environment passes its exit code through.
BOTS_UI_BIN="$W/bin/bots-tui" "$NODE" "$BOTS_CLI" ui --repo "$REPO_ROOT" --skilled-tree "$W/tree"; echo "exit=$?"
# 5. Turn 4: the crate declares its licence.
rg -n '^license' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/Cargo.toml"; echo "exit=$?"
# 6. Turn 5: no copied header in the source.
rg -n 'openhuman' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/src"; echo "exit=$?"
rg -c 'GNU General Public License|GPL-' "$REPO_ROOT/.skilled/skills/system-skilled-bots/runtime/bots-tui/src"; echo "exit=$?"
# Last. Remove the throwaway world.
rm -rf "$W"
