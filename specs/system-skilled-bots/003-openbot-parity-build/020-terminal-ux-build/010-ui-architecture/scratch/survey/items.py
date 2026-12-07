#!/usr/bin/env python3
"""Table every top-level item of a Rust file with the line range that holds it.

A later move step cuts a file by range, so each range must start at the first
doc comment or attribute above the declaration and stop on the line where the
item closes. Braces are counted by a small lexer, so a brace inside a string,
a char literal or a comment never shifts a range.

Usage: python3 items.py <file.rs>...
"""

import re
import sys

# A top-level item sits at column 0 and may carry a visibility marker.
DECL = re.compile(
    r'^(?P<vis>pub(?:\((?:crate|super)\))? )?'
    r'(?P<kind>fn|struct|enum|type|const|static|impl|mod|trait)\b'
)

IDENT = re.compile(r'[A-Za-z_][A-Za-z0-9_]*')

# Doc comments and attributes above a declaration belong to it, and a plain
# comment wedged between two attributes does too so a cut never strands one.
ANCHOR = re.compile(r'^\s*(?:///|#\[)')
RULE = re.compile(r'^\s*//\s*[\u2500\u2550=-]{3,}\s*$')


def lex_step(text, i):
    """Consume the comment, string or char literal at i.

    Returns (next_index, is_code). is_code is False when the span is a comment
    or a literal, so the caller skips its braces and its semicolons.
    """
    n = len(text)
    if text.startswith('//', i):
        nl = text.find('\n', i)
        return (n if nl < 0 else nl, False)
    if text.startswith('/*', i):
        level = 1
        j = i + 2
        while j < n and level:
            if text.startswith('/*', j):
                level += 1
                j += 2
            elif text.startswith('*/', j):
                level -= 1
                j += 2
            else:
                j += 1
        return (j, False)
    raw = raw_string_end(text, i)
    if raw is not None:
        return (raw, False)
    if text[i] == '"':
        return (quoted_end(text, i), False)
    if text[i] == "'":
        char_end = char_literal_end(text, i)
        if char_end is not None:
            return (char_end, False)
        return (i + 1, True)
    return (i, True)


def quoted_end(text, i):
    """Return the index just past the "..." string that opens at i."""
    n = len(text)
    i += 1
    while i < n:
        if text[i] == '\\':
            i += 2
            continue
        if text[i] == '"':
            return i + 1
        i += 1
    return n


def raw_string_end(text, i):
    """Return the index just past a raw string at i, or None when there is none.

    Handles r"...", r#"..."#, br#"..."# and their many-hash kin.
    """
    n = len(text)
    j = i
    if j < n and text[j] == 'b':
        j += 1
    if j >= n or text[j] != 'r':
        return None
    # A bare r is only a raw string when a quote follows its hashes, so an
    # identifier that merely ends in r falls through.
    if j > 0 and i > 0 and (text[i - 1].isalnum() or text[i - 1] == '_'):
        return None
    j += 1
    hashes = 0
    while j < n and text[j] == '#':
        hashes += 1
        j += 1
    if j >= n or text[j] != '"':
        return None
    close = '"' + '#' * hashes
    end = text.find(close, j + 1)
    return n if end < 0 else end + len(close)


def char_literal_end(text, i):
    """Return the index just past the char literal at i, or None for a lifetime.

    A single character such as 'x' or a backslash escape is a literal. A
    lifetime opens with the same apostrophe and runs into its name, so stepping
    one character is right for it.
    """
    n = len(text)
    if i + 1 >= n:
        return None
    if text[i + 1] == '\\':
        j = i + 1
        while j < n:
            if text[j] == '\n':
                return None
            if text[j] == '\\':
                j += 2
                continue
            if text[j] == "'" and j > i + 1:
                return j + 1
            j += 1
        return None
    if i + 2 < n and text[i + 2] == "'":
        return i + 3
    return None


def code_mask(text):
    """Mark each offset that sits in code rather than in a comment or literal."""
    n = len(text)
    mask = bytearray(n)
    i = 0
    while i < n:
        nxt, is_code = lex_step(text, i)
        if not is_code:
            i = nxt
            continue
        mask[i] = 1
        i = nxt + 1 if nxt == i else nxt
    return mask


def item_end(text, start, kind):
    """Return the index just past the brace or semicolon that closes the item.

    A const, a static and a type end on their semicolon, and neither a struct
    literal brace nor the semicolon in an array type ends them early, so parens
    and brackets count alongside braces here. A fn, struct, enum, impl, mod and
    trait end on the brace that matches the first `{`, or on a `;` when the item
    carries no body, as a tuple struct does.
    """
    braced = kind in ('fn', 'struct', 'enum', 'impl', 'mod', 'trait')
    n = len(text)
    depth = 0
    i = start
    while i < n:
        nxt, is_code = lex_step(text, i)
        if not is_code:
            i = nxt
            continue
        char = text[i]
        if char in '{([':
            if char == '{' and depth == 0 and braced:
                return brace_close(text, i)
            depth += 1
        elif char in '})]':
            depth -= 1
            if depth < 0:
                raise ValueError('unbalanced close at offset %d' % i)
        elif char == ';' and depth == 0:
            return i + 1
        i += 1
    raise ValueError('item opened at offset %d never closes' % start)


def brace_close(text, i):
    """Return the index just past the brace that matches the one at i."""
    n = len(text)
    depth = 0
    while i < n:
        nxt, is_code = lex_step(text, i)
        if not is_code:
            i = nxt
            continue
        char = text[i]
        if char == '{':
            depth += 1
        elif char == '}':
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError('brace never closes')


def item_name(kind, rest):
    """Name the item from the text that follows its keyword."""
    rest = rest.strip()
    if kind == 'impl':
        header = rest.split('{')[0].strip()
        if header.startswith('<'):
            return 'impl' + header
        return 'impl ' + header
    found = IDENT.match(rest)
    return found.group(0) if found else rest


def anchor_start(lines, index):
    """Find the first line of the doc comments and attributes above an item.

    A plain `//` note between two attributes belongs to the item, since leaving
    it behind would strand the attribute above it on whatever follows the cut.
    A section divider is never part of an item.
    """
    first = index
    seen_attr = False
    while first > 0:
        prev = lines[first - 1].strip()
        if ANCHOR.match(prev):
            seen_attr = seen_attr or prev.startswith('#[')
            first -= 1
        elif seen_attr and prev.startswith('//') and not RULE.match(prev):
            first -= 1
        else:
            break
    return first


def survey(path):
    with open(path, encoding='utf-8') as handle:
        text = handle.read()
    lines = text.split('\n')
    starts = []
    pos = 0
    for line in lines:
        starts.append(pos)
        pos += len(line) + 1
    mask = code_mask(text)

    rows = []
    for index, line in enumerate(lines):
        decl = DECL.match(line)
        if not decl or not mask[starts[index]]:
            continue
        first = anchor_start(lines, index)
        end = item_end(text, starts[index], decl.group('kind'))
        last = text.count('\n', 0, end)
        kind = decl.group('kind')
        vis = (decl.group('vis') or '').strip() or '-'
        name = item_name(kind, line[decl.end():])
        cfg = any(l.strip() == '#[cfg(test)]' for l in lines[first:index])
        if kind == 'mod' and cfg:
            name = 'mod ' + name + ' (cfg test)'
        rows.append((first + 1, last + 1, kind, vis, name))

    return rows


def render(path, rows):
    print('## %s' % path.rsplit('/', 1)[-1])
    print()
    print('| # | First | Last | Kind | Vis | Name |')
    print('| --- | --- | --- | --- | --- | --- |')
    for number, (first, last, kind, vis, name) in enumerate(rows, 1):
        print('| %d | %d | %d | %s | %s | %s |' % (number, first, last, kind, vis, name))
    print()
    print('items: %d' % len(rows))
    print()


def main(argv):
    if len(argv) < 2:
        sys.stderr.write('usage: python3 items.py <file.rs>...\n')
        return 2
    for path in argv[1:]:
        rows = survey(path)
        render(path, rows)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
