#!/usr/bin/env bash
# Runs the SKD-015 command sequence exactly as the scenario file writes it,
# from the repository root, and echoes each step number before its output.
set -u
cd "$(git -c core.fsmonitor=false rev-parse --show-toplevel)" || exit 1
step() { echo "--- step $1"; }
step 1;  T=$(mktemp -d)
step 2;  U=$(mktemp -d)
step 3;  S=$(mktemp -d)
step 4;  mkdir -p "$U/.skilled" && printf 'v1\n' > "$U/.skilled/README.md"
step 5;  git -C "$U" init -q && git -C "$U" add -A && git -C "$U" -c user.name=Fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false commit -q -m old
step 6;  OLD=$(git -C "$U" rev-parse HEAD)
step 7;  printf 'v2\n' > "$U/.skilled/README.md" && git -C "$U" -c user.name=Fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false commit -q -am new
step 8;  NEW=$(git -C "$U" rev-parse HEAD)
step 9;  git -C "$U" archive -o "$T.tar" "$OLD" && tar -xf "$T.tar" -C "$T" && rm "$T.tar"
step 10; git -C "$T" init -q && mkdir -p "$T/specs/track" "$T/skilled-overlays/repin-runs/old-run" && printf 'project spec\n' > "$T/specs/track/spec.md" && printf '{}\n' > "$T/skilled-overlays/repin-runs/old-run/report.json"
step 11; printf '%s\n' "{\"schemaVersion\":1,\"pin\":{\"upstream\":\"fixture\",\"checkout\":\"$U\",\"commit\":\"$OLD\"},\"layoutLinks\":[],\"overlays\":[],\"regenerate\":[],\"verifyGenerated\":[]}" > "$T/skilled-overlays/overlay-manifest.json"
step 12; node .skilled/commands/doctor/scripts/overlay-engine.cjs repin --upstream "$U" --to "$NEW" --stage "$S" --root "$T"
step 13; echo $?
step 14; for p in .git specs skilled-overlays/repin-runs/old-run; do if [ -e "$S/$p" ]; then echo "staged $p"; else echo "absent $p"; fi; done
step 15; cat "$S/.skilled/README.md"
step 16; cat "$T/.skilled/README.md"
step 17; ls "$T/skilled-overlays/repin-runs"
step 18; rm -rf "$T" "$U" "$S"
