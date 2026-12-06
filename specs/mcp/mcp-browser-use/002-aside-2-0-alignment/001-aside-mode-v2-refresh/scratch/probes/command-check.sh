#!/usr/bin/env bash
# ───────────────────────────────────────────────────────────────
# COMPONENT: ASIDE COMMAND CHECK
# ───────────────────────────────────────────────────────────────
# Compares every `aside <command>` and `aside <group> <subcommand>` that the
# mode's SKILL.md and CLI reference show in code with the installed CLI's help.
# Prints one line per command and a final `checked=<n> missing=<n>` line.
# Exits 1 when a documented command is absent from the help.
#
# Usage: command-check.sh [file ...]
#   With no argument it reads the two core docs. Arguments replace that list,
#   which is how the check is shown to fail on a made-up command.

set -euo pipefail

ROOT="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
MODE="$ROOT/.skilled/skills/mcp-browser-use/mcp-aside-devtools"

if [ "$#" -gt 0 ]; then
  FILES=("$@")
else
  FILES=("$MODE/SKILL.md" "$MODE/references/aside-cli-reference.md")
fi

for tool in aside perl; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "$tool is not on PATH" >&2
    exit 2
  fi
done

# Help lists a command as a two-space-indented lowercase word. Top-level
# commands sit between the first group heading and the Notes block.
top_level="$(aside --help 2>&1 | awk '/^Run:/{on=1} /^Notes:/{on=0} on && /^  [a-z]/{print $1}')"
if [ -z "$top_level" ]; then
  echo "could not read any command from aside --help" >&2
  exit 2
fi

group_commands() {
  aside "$1" --help 2>&1 | awk '/^Commands:/{on=1; next} /^[A-Z]/{on=0} on && /^  [a-z]/{print $1}'
}

# Only code counts: fenced blocks and inline code spans. Prose such as a
# trigger phrase can say "aside navigate" without naming a command.
# A token followed by ":" "." or "/" is a URL or a path, not a command.
# A sentence that says there are "no typed" subcommands names commands the
# docs declare absent. Code after those words, up to the end of the sentence,
# is marked with "!" and must stay absent from the help.
mentions="$(perl -ne '
  if (/^\s*(```|~~~)/) { $fence = !$fence; next }
  my ($from, $to) = (-1, -1);
  if (/\bno typed\b/i) { $from = $-[0]; $to = index($_, ". ", $from); $to = length($_) if $to < 0 }
  my @spans;
  if ($fence) { @spans = ([0, $_]) } else { while (/`([^`]+)`/g) { push @spans, [$-[0], $1] } }
  for my $span (@spans) {
    my ($at, $c) = @$span;
    my $mark = ($from >= 0 && $at > $from && $at < $to) ? "!" : "";
    while ($c =~ /\baside ([a-z][a-z-]*)(?![\w:.\/-])(?: ([a-z][a-z-]*)(?![\w:.\/-]))?/g) {
      print defined $2 ? "$mark$1 $2\n" : "$mark$1\n";
    }
  }
' "${FILES[@]}" | sort -u)"

# No mention at all means the extractor read nothing, which is not a pass.
if [ -z "$mentions" ]; then
  echo "no aside command found in: ${FILES[*]}" >&2
  exit 2
fi

checked=0
missing=0
while IFS= read -r mention; do
  [ -n "$mention" ] || continue
  first="${mention%% *}"
  second=""
  if [ "$mention" != "$first" ]; then
    second="${mention#* }"
  fi

  checked=$((checked + 1))
  if [ "${mention#!}" != "$mention" ]; then
    name="${mention#!}"
    if printf '%s\n' "$top_level" | grep -qx -- "${name%% *}"; then
      echo "EXISTS  aside $name (documented as absent)"
      missing=$((missing + 1))
    else
      echo "absent  aside $name"
    fi
    continue
  fi
  if ! printf '%s\n' "$top_level" | grep -qx -- "$first"; then
    echo "MISSING aside $first"
    missing=$((missing + 1))
    continue
  fi

  subs="$(group_commands "$first")"
  # A command with no subcommands takes a prompt, code or a topic next, so a
  # second word there is an argument and only the command itself is checked.
  if [ -z "$second" ] || [ -z "$subs" ]; then
    echo "ok      aside $first"
    continue
  fi

  if printf '%s\n' "$subs" | grep -qx -- "$second"; then
    echo "ok      aside $first $second"
  else
    echo "MISSING aside $first $second"
    missing=$((missing + 1))
  fi
done <<EOF
$mentions
EOF

echo "checked=$checked missing=$missing"
[ "$missing" -eq 0 ]
