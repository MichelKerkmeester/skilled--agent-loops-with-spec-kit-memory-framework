#!/usr/bin/env python3
"""Build the desktop-look mockups from the tagged frames beside this script.

Each frame in frames.md becomes an ANSI file, a plain text file carrying its caret line and a PNG
drawn by render_sfmono.py. A frame names its surfaces on a Fills line: rectangles that take the
chrome, raised or selection pair, or page to cut a rectangle back to the page. Inside a surface
every span resolves its ink against that surface's pair, the way the design's surface-scoped look
resolves a role, so a frame cannot draw page text on a fill. --check compares the files on disk
with what a build would write and writes nothing.
"""

import argparse
import os
import re
import struct
import subprocess
import sys

ESC = '\x1b'
RESET = ESC + '[0m'

# The cell render_sfmono.py draws: SF Mono at 15 points, two pixels to the point.
CELL_WIDTH = 18
CELL_HEIGHT = 36
PNG_SIZE_AT = 16

# The page the frame stands on. Dark is the renderer's own default, so its cells carry no colour.
LIGHT_PAGE = {'fg': '40;40;40', 'bg': '250;250;250'}

# The page roles a tag may name, with their foreground and weight, at the truecolor tier unless
# the name says 256 or 16 colours.
PAGE_ROLES = {
    'dark': {
        'm': ('128;128;128', ''), 'b': (None, '1'), 'd': (None, '2'),
        'q': ('234;88;12', ''), 'w': ('190;129;4', ''), 'f': ('228;0;20', ''),
        'Q': ('234;88;12', '1'),
    },
    'light': {
        'm': ('88;88;88', ''), 'b': (None, '1'), 'd': (None, '2'),
        'q': ('175;95;0', ''), 'w': ('135;95;0', ''), 'f': ('175;0;0', ''),
        'Q': ('175;95;0', '1'),
    },
}

# Roles drawn as raw SGR codes, the same on any page: the 16-colour, mono and tile forms.
RAW_ROLES = {
    'y': '33', 'Y': '1;33', 'r': '31',
    't': '1;38;2;0;0;0;48;2;179;219;244',
}

# The surface pairs of visual-spec.md section 3: fill, text, muted and the three hues.
SURFACES = {
    'dark': {
        'chrome': {'bg': '48;48;48', 'text': '228;228;228', 'm': '168;168;168',
                   'q': '234;88;12', 'w': '190;129;4', 'f': '255;95;95'},
        'raised': {'bg': '38;38;38', 'text': '208;208;208', 'm': '128;128;128',
                   'q': '234;88;12', 'w': '190;129;4', 'f': '255;95;95'},
        'selection': {'bg': '58;58;58', 'text': '238;238;238', 'm': '168;168;168',
                      'q': '255;135;0', 'w': '215;175;0', 'f': '255;95;95'},
    },
    'light': {
        'chrome': {'bg': '218;218;218', 'text': '28;28;28', 'm': '88;88;88',
                   'q': '175;95;0', 'w': '135;95;0', 'f': '175;0;0'},
        'raised': {'bg': '228;228;228', 'text': '28;28;28', 'm': '88;88;88',
                   'q': '175;95;0', 'w': '135;95;0', 'f': '175;0;0'},
        'selection': {'bg': '208;208;208', 'text': '8;8;8', 'm': '68;68;68',
                      'q': '135;95;0', 'w': '95;95;0', 'f': '135;0;0'},
    },
}
SURFACE_NAMES = ('chrome', 'raised', 'selection', 'page')

FRAME_ID = re.compile(r'^D[0-9]{2}$')
FRAME_NAME = re.compile(r'^[a-z0-9]+(-[a-z0-9]+)*$')
ROLE_TAG = re.compile(r'^([A-Za-z]|#[0-9a-f]{6}/#[0-9a-f]{6})$')
FENCE_OPEN = '```frame '
FENCE_CLOSE = '```'
NOTE_PREFIX = 'Note: '
FILLS_PREFIX = 'Fills: '
REQUIRED = ('id', 'name', 'cols', 'rows', 'caret', 'page', 'surfaces')


def fail(message):
    raise SystemExit('build: ' + message)


def parse_fields(text):
    fields = {}
    for part in text.split():
        if '=' not in part:
            fail('a frame field is not key=value: %r' % part)
        key, value = part.split('=', 1)
        fields[key] = value
    for key in REQUIRED:
        if key not in fields:
            fail('a frame has no %s field: %r' % (key, text))
    if FRAME_ID.fullmatch(fields['id']) is None or FRAME_NAME.fullmatch(fields['name']) is None:
        fail('a frame id or name holds an unsafe value: %r' % text)
    if fields['page'] not in ('dark', 'light'):
        fail('page is neither dark nor light: %s' % fields['id'])
    if fields['surfaces'] not in ('dark', 'light', 'none'):
        fail('surfaces is not dark, light or none: %s' % fields['id'])
    return fields


def parse_fills(text, frame_id, surfaces):
    fills = []
    for part in text.split(';'):
        part = part.strip()
        if not part:
            continue
        match = re.fullmatch(r'([a-z]+) ([0-9]+),([0-9]+),([0-9]+),([0-9]+)', part)
        if match is None or match.group(1) not in SURFACE_NAMES:
            fail('a fill is not "<surface> x,y,w,h": %r in %s' % (part, frame_id))
        if surfaces == 'none':
            fail('frame %s has surfaces=none and a fill' % frame_id)
        fills.append((match.group(1),) + tuple(int(match.group(n)) for n in range(2, 6)))
    return fills


def parse_frames(text):
    frames = []
    note = ''
    fills_text = ''
    lines = text.split('\n')
    index = 0
    while index < len(lines):
        line = lines[index]
        if line.startswith(NOTE_PREFIX):
            note = line[len(NOTE_PREFIX):]
        elif line.startswith(FILLS_PREFIX):
            fills_text = line[len(FILLS_PREFIX):]
        elif line.startswith(FENCE_OPEN):
            fields = parse_fields(line[len(FENCE_OPEN):])
            body = []
            index += 1
            while index < len(lines) and lines[index] != FENCE_CLOSE:
                body.append(lines[index])
                index += 1
            if index >= len(lines):
                fail('a frame fence is never closed: %s' % fields['id'])
            fills = parse_fills(fills_text, fields['id'], fields['surfaces'])
            frames.append({'fields': fields, 'note': note, 'fills': fills, 'body': body})
            note = ''
            fills_text = ''
        index += 1
    return frames


def split_row(row):
    """Returns the row's cells as (character, role) pairs."""
    cells = []
    index = 0
    while index < len(row):
        if row[index] == '{':
            bar = row.find('|', index + 1)
            close = row.find('}', bar + 1) if bar != -1 else -1
            if bar != -1 and close != -1 and ROLE_TAG.match(row[index + 1:bar]):
                role = row[index + 1:bar]
                for char in row[bar + 1:close]:
                    cells.append((char, role))
                index = close + 1
                continue
        cells.append((row[index], None))
        index += 1
    return cells


def surface_at(fills, x, y):
    found = 'page'
    for name, fx, fy, fw, fh in fills:
        if fx <= x < fx + fw and fy <= y < fy + fh:
            found = name
    return found


def cell_sgr(role, surface, fields):
    """The SGR codes of one cell: the surface's pair inside a fill, else the page's role."""
    page = fields['page']
    if role in RAW_ROLES:
        return RAW_ROLES[role]
    if role is not None and role.startswith('#'):
        # A drawn pair of its own, such as the turn band or a state chip, keeps its colours on
        # any surface, as a role with its own fill does in the app.
        fore, back = role[1:7], role[9:15]
        return '38;2;%d;%d;%d;48;2;%d;%d;%d' % tuple(
            int(h[i:i + 2], 16) for h in (fore, back) for i in (0, 2, 4))
    if role is not None and role not in PAGE_ROLES[page]:
        fail('frame %s names an unknown role %r' % (fields['id'], role))
    if surface != 'page':
        pair = SURFACES[fields['surfaces']][surface]
        key = {'m': 'm', 'd': 'm', 'q': 'q', 'Q': 'q', 'w': 'w', 'f': 'f'}.get(role, 'text')
        weight = '1;' if role in ('b', 'Q') else ''
        return '%s38;2;%s;48;2;%s' % (weight, pair[key], pair['bg'])
    codes = []
    if role is not None:
        fore, weight = PAGE_ROLES[page][role]
        if weight:
            codes.append(weight)
        if fore:
            codes.append('38;2;' + fore)
    if page == 'light':
        if role is None or PAGE_ROLES[page][role][0] is None:
            codes.append('38;2;' + LIGHT_PAGE['fg'])
        codes.append('48;2;' + LIGHT_PAGE['bg'])
    return ';'.join(codes)


def frame_rows(frame):
    fields = frame['fields']
    cols = int(fields['cols'])
    rows = int(fields['rows'])
    if len(frame['body']) > rows:
        fail('frame %s has more than %d rows' % (fields['id'], rows))
    ansi = []
    plain = []
    for y in range(rows):
        cells = split_row(frame['body'][y]) if y < len(frame['body']) else []
        if len(cells) > cols:
            fail('frame %s row %d is %d columns, wider than %d'
                 % (fields['id'], y + 1, len(cells), cols))
        cells += [(' ', None)] * (cols - len(cells))
        parts = []
        last = None
        for x, (char, role) in enumerate(cells):
            sgr = cell_sgr(role, surface_at(frame['fills'], x, y), fields)
            if sgr != last:
                parts.append(RESET + (ESC + '[' + sgr + 'm' if sgr else ''))
                last = sgr
            parts.append(char)
        parts.append(RESET)
        ansi.append(''.join(parts))
        plain.append(''.join(char for char, _ in cells))
    return ansi, plain


def caret_line(value):
    if value == 'none':
        return 'cursor 0 0 0'
    parts = value.split(',')
    if len(parts) != 2 or not all(part.isdigit() for part in parts):
        fail('a caret is neither none nor X,Y: %r' % value)
    return 'cursor %s %s 1' % (parts[0], parts[1])


def wanted_files(frame):
    ansi, plain = frame_rows(frame)
    caret = caret_line(frame['fields']['caret'])
    return {'.ans': '\n'.join(ansi) + '\n', '.txt': '\n'.join(plain + [caret]) + '\n'}


def png_size(path):
    if not os.path.exists(path):
        return None
    with open(path, 'rb') as handle:
        header = handle.read(PNG_SIZE_AT + 8)
    if len(header) < PNG_SIZE_AT + 8:
        return None
    return struct.unpack('>II', header[PNG_SIZE_AT:PNG_SIZE_AT + 8])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, 'frames.md'), encoding='utf-8') as handle:
        frames = parse_frames(handle.read())
    stale = 0
    for frame in frames:
        fields = frame['fields']
        stem = os.path.join(here, '%s-%s' % (fields['id'], fields['name']))
        files = wanted_files(frame)
        size = (int(fields['cols']) * CELL_WIDTH, int(fields['rows']) * CELL_HEIGHT)
        if args.check:
            found = []
            for suffix, text in files.items():
                path = stem + suffix
                disk = open(path, encoding='utf-8').read() if os.path.exists(path) else None
                if disk != text:
                    found.append(os.path.basename(path))
            if png_size(stem + '.png') != size:
                found.append(os.path.basename(stem + '.png'))
            if found:
                stale += 1
                print('stale %s' % ' '.join(found))
            continue
        for suffix, text in files.items():
            with open(stem + suffix, 'w', encoding='utf-8') as handle:
                handle.write(text)
        subprocess.run(['/usr/bin/python3', os.path.join(here, 'render_sfmono.py'),
                        stem + '.ans', stem + '.png'], check=True)
    if args.check:
        print('checked=%d stale=%d' % (len(frames), stale))
        return 1 if stale else 0
    print('built=%d' % len(frames))
    return 0


if __name__ == '__main__':
    sys.exit(main())
