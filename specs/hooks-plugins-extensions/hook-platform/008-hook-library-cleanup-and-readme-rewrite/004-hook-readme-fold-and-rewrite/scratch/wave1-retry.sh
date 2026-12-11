#!/usr/bin/env bash
# Run the four wave-one retries in parallel.
S="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  (bash "$S/dispatch.sh" run "$S/briefs/$b.md"; echo "$b exit: $?") &
done
wait
echo "WAVE1 RETRY DONE"
