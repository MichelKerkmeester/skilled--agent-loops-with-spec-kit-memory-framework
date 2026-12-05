#!/bin/bash
# Counts the frames two capture takes draw alike, so the comparison can be rerun from the frames
# kept beside this script rather than from a session scratch folder.
#
# Usage: bash equality.sh <base frames dir> <end frames dir>
# Prints two counts over the .ans files both folders hold: equal with ages masked, and equal with
# ages, the wall-clock expiry and the temp root masked. The names still unequal under the second
# mask follow on one line. BSD sed has no \b, so the masks run in perl.

set -u

if [ "$#" -ne 2 ] || [ ! -d "$1" ] || [ ! -d "$2" ]; then
  printf 'usage: bash equality.sh <base frames dir> <end frames dir>\n' >&2
  exit 2
fi

ages() { perl -pe 's/\b[0-9]+[smhd]\b/AGE/g' "$1"; }
all() { perl -pe 's/\b[0-9]+[smhd]\b/AGE/g; s/until [0-9]{2}:[0-9]{2}/until HH:MM/g; s{/tmp/bc\.\w+}{/tmp/bc.ROOT}g' "$1"; }

total=0
same_ages=0
same_all=0
left=""
for a in "$1"/*.ans; do
  name="$(basename "$a")"
  b="$2/$name"
  [ -f "$b" ] || continue
  total=$((total + 1))
  if cmp -s <(ages "$a") <(ages "$b"); then
    same_ages=$((same_ages + 1))
  fi
  if cmp -s <(all "$a") <(all "$b"); then
    same_all=$((same_all + 1))
  else
    left="$left ${name%.ans}"
  fi
done

printf 'ages=%d/%d all=%d/%d left:%s\n' "$same_ages" "$total" "$same_all" "$total" "${left:- none}"
