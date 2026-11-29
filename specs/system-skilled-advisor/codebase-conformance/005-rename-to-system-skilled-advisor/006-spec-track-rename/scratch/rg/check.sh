#!/usr/bin/env bash
# Live and historical old-path counts for the advisor spec track move.
# Run from the repository root: bash <phase>/scratch/rg/check.sh [after-ref]
# Live rows must print 0 (L4 prints 1). Historical rows must print equal
# before and after values, except where the note on the row says otherwise.
set -euo pipefail

B=e74f59b5ce3
H="${1:-HEAD}"
P6=codebase-conformance/005-rename-to-system-skilled-advisor/006-spec-track-rename
OLD=system-skill-advisor
NEW=system-skilled-advisor

sum() { awk -F: '{s+=$NF} END{print s+0}'; }
LIVE_OUT=(
  ':!.skilled/skills/system-spec-kit/runtime/data/trigger-index.json'
  ':!.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json'
  ':!.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/generation-diagnostics.json'
  ':!.skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/phrase-variants.json'
  ':!.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json'
  ':!.skilled/skills/sk-doc/scripts/tests/code-folder/baseline-readme-verdicts.json'
)
INDEX_SET=(
  .skilled/skills/system-spec-kit/runtime/data/trigger-index.json
  .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/corpus-manifest.json
  .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/generation-diagnostics.json
  .skilled/skills/system-spec-kit/runtime/cli/retrieval/fixtures/phrase-variants.json
  .skilled/skills/sk-doc/scripts/tests/code-folder/baseline-readme-verdicts.json
)
count() { git grep -c -i "$1" "$2" -- "${@:3}" | sum; }
files() { git grep -l -i "$1" "$2" -- "${@:3}" | wc -l | tr -d ' '; }

echo "== LIVE"
echo "L1 tracked files under specs/$OLD: $(git ls-tree -r --name-only "$H" -- "specs/$OLD" | wc -l | tr -d ' ')"
echo "L2 identity and pointer rewrite still pending: $(node "specs/$NEW/$P6/scratch/rewrite-track-locators.mjs" --root "specs/$NEW" --from "$OLD" --to "$NEW")"
echo "L3 old-path text in the trigger index set and the README baseline: $(count "specs/$OLD" "$H" "${INDEX_SET[@]}")"
echo "L4 redirect rows specs/$OLD/ -> specs/$NEW/ (expect 1): $(git show "${H}:.skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json" | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>console.log(JSON.parse(s).rules.filter(r=>r.from==="specs/system-skill-advisor/"&&r.to==="specs/system-skilled-advisor/").length))')"
echo "L5 packet-level pointers naming the old track: $(git grep -h -E "packet_pointer: *\"?(specs/)?$OLD/" "$H" -- "specs/$NEW" ':!**/research/**' ':!**/review/**' ':!**/scratch/**' ':!**/logs/**' ':!**/templates/**' ':!**/results/**' | wc -l | tr -d ' ')"
echo "L6 deferred: specs/descriptions.json rows with an old specFolder (rebuild on main): $(git show "${H}:specs/descriptions.json" | grep -c "\"specFolder\": \"$OLD/" || true)"

echo "== HISTORICAL"
echo "H1 outside specs, live files excluded: before=$(count "specs/$OLD" $B . ':!specs' "${LIVE_OUT[@]}") after=$(count "specs/$OLD" "$H" . ':!specs' "${LIVE_OUT[@]}") files-before=$(files "specs/$OLD" $B . ':!specs' "${LIVE_OUT[@]}") files-after=$(files "specs/$OLD" "$H" . ':!specs' "${LIVE_OUT[@]}")"
echo "H2 cite-drift rows naming the old path (after = before + the new row): before=$(git grep -c "specs/$OLD" $B -- .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json | sum) after=$(git grep -c "specs/$OLD" "$H" -- .skilled/skills/sk-doc/shared/scripts/cite-drift-redirects.json | sum)"
echo "H3 other spec tracks, the description cache excluded: before=$(count "specs/$OLD" $B specs ":!specs/$OLD" ':!specs/descriptions.json') after=$(count "specs/$OLD" "$H" specs ":!specs/$NEW" ':!specs/descriptions.json')"
echo "H4 inside the track, metadata and this phase excluded (after = before - 1 live pointer + 1 parent phase-map row): before=$(count "specs/$OLD" $B "specs/$OLD" ':!*/graph-metadata.json' ':!*/description.json') after=$(count "specs/$OLD" "$H" "specs/$NEW" ':!*/graph-metadata.json' ':!*/description.json' ":!specs/$NEW/$P6")"
echo "H5 inside the track, old-track pointers outside packet-level docs: before=$(git grep -h -E "packet_pointer: *\"?(specs/)?$OLD/" $B -- "specs/$OLD" | wc -l | tr -d ' ') after=$(git grep -h -E "packet_pointer: *\"?(specs/)?$OLD/" "$H" -- "specs/$NEW" | wc -l | tr -d ' ') (after = before - 962 rewritten)"
