"""Reads a frame tmux saved with `capture-pane -e` into a grid of cells and writes one back.

A cell is its character and its style: foreground, background, bold, dim, italic, underline and
reverse. Only SGR sequences occur in a saved frame, so nothing else needs reading.
"""
import re

SGR = re.compile(r'\x1b\[([0-9;]*)m')
PLAIN = (None, None, False, False, False, False, False)


def style_after(style, params):
    fg, bg, bold, dim, italic, under, rev = style
    codes = [int(p) if p else 0 for p in params.split(';')] if params != '' else [0]
    i = 0
    while i < len(codes):
        c = codes[i]
        if c == 0:
            fg, bg, bold, dim, italic, under, rev = PLAIN
        elif c == 1:
            bold = True
        elif c == 2:
            dim = True
        elif c == 3:
            italic = True
        elif c == 4:
            under = True
        elif c == 7:
            rev = True
        elif c == 22:
            bold = dim = False
        elif c == 23:
            italic = False
        elif c == 24:
            under = False
        elif c == 27:
            rev = False
        elif c == 39:
            fg = None
        elif c == 49:
            bg = None
        elif c in (38, 48) and i + 1 < len(codes):
            if codes[i + 1] == 2 and i + 4 < len(codes):
                value = ('rgb', codes[i + 2], codes[i + 3], codes[i + 4])
                i += 4
            elif codes[i + 1] == 5 and i + 2 < len(codes):
                value = ('idx', codes[i + 2])
                i += 2
            else:
                value = None
            if c == 38:
                fg = value
            else:
                bg = value
        elif 30 <= c <= 37 or 90 <= c <= 97:
            fg = ('idx', c - 30 if c < 90 else c - 82)
        elif 40 <= c <= 47 or 100 <= c <= 107:
            bg = ('idx', c - 40 if c < 100 else c - 92)
        i += 1
    return (fg, bg, bold, dim, italic, under, rev)


def read(path, cols):
    rows = []
    for line in open(path, encoding='utf-8').read().rstrip('\n').split('\n'):
        style = PLAIN
        cells = []
        at = 0
        for m in SGR.finditer(line):
            for ch in line[at:m.start()]:
                cells.append([ch, style])
            style = style_after(style, m.group(1))
            at = m.end()
        for ch in line[at:]:
            cells.append([ch, style])
        cells = cells[:cols] + [[' ', PLAIN] for _ in range(cols - len(cells))]
        rows.append(cells)
    return rows


def sgr(style):
    fg, bg, bold, dim, italic, under, rev = style
    parts = ['0']
    for flag, code in ((bold, '1'), (dim, '2'), (italic, '3'), (under, '4'), (rev, '7')):
        if flag:
            parts.append(code)
    for value, base in ((fg, '38'), (bg, '48')):
        if value is None:
            continue
        if value[0] == 'rgb':
            parts.append('%s;2;%d;%d;%d' % (base, value[1], value[2], value[3]))
        else:
            parts.append('%s;5;%d' % (base, value[1]))
    return '\x1b[' + ';'.join(parts) + 'm'


def write(rows):
    out = []
    for cells in rows:
        line = ''
        last = None
        for ch, style in cells:
            if style != last:
                line += sgr(style)
                last = style
            line += ch
        out.append(line + '\x1b[0m')
    return '\n'.join(out) + '\n'


def text(rows):
    return '\n'.join(''.join(c[0] for c in r).rstrip() for r in rows) + '\n'
