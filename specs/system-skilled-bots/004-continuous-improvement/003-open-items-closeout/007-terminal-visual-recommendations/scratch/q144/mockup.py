#!/usr/bin/env python3
"""Builds the two Q144 mockups from frames the real screen drew.

Neither proposal exists in the crate, so each mockup is spliced from captures of today's screen:
3.4 puts a one-line bots column in front of a frame the screen drew seven cells narrower, and
3.5 keeps the open groups of a tall frame and folds the quiet ones to their heading and count.
Every row that is not part of the proposal is the screen's own bytes. Each mockup is written as
an ANSI file, a plain text file and a PNG drawn by the same SF Mono renderer as the captures.

Usage: python3 mockup.py <renderer>
"""
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RENDER = sys.argv[1]
SGR = re.compile(r'\x1b\[[0-9;]*m')
RESET = '\x1b[0m'
QUIET = '\x1b[38;2;128;128;128m'
TILE = '\x1b[1m\x1b[38;2;0;0;0m\x1b[48;2;179;219;244m'
GLYPH = {
    'needs': '\x1b[1m\x1b[38;2;0;0;0m\x1b[48;2;234;88;12m●',
    'failed': '\x1b[1m\x1b[38;2;255;255;255m\x1b[48;2;228;0;20m✗',
    'working': '\x1b[38;2;190;129;4m◑',
    'done': QUIET + '✓',
    'stopped': QUIET + '⊘',
    'idle': QUIET + '◌',
}
# The attention order of the proposal: needs you, then failed, then working, then the rest.
FLEET = [
    ('H', 'needs'), ('D', 'needs'), ('I', 'needs'), ('D', 'failed'), ('N', 'working'),
    ('B', 'working'), ('A', 'stopped'), ('C', 'done'), ('R', 'done'), ('W', 'done'),
    ('S', 'idle'), ('U', 'idle'),
]
SELECTED = 0
WIDTH = 7


def lines(rel):
    with open(os.path.join(HERE, rel), encoding='utf-8') as f:
        return f.read().rstrip('\n').split('\n')


def compact_cell(row):
    """One row of the compact column: a select bar, the tile, the state glyph and the rule."""
    k = row - 2
    if k == 0:
        cell = ' ' + QUIET + '12' + RESET + '   '
    elif 2 <= k < 2 + len(FLEET):
        tile, state = FLEET[k - 2]
        bar = '▌' if k - 2 == SELECTED else ' '
        cell = bar + TILE + ' ' + tile + ' ' + RESET + ' ' + GLYPH[state] + RESET
    else:
        cell = ' ' * (WIDTH - 1)
    return cell + QUIET + '│' + RESET


def rule_with_tee(line):
    """Puts the column's tee into the first run of the rule under the tab bar."""
    return line.replace('───────', '──────┬', 1)


def compact(body_rel, frame_rel, rows):
    frame = lines(frame_rel)
    body = lines(body_rel)
    out = [frame[0], rule_with_tee(frame[1])]
    for r in range(2, rows - 3):
        out.append(compact_cell(r) + RESET + body[r])
    out.extend(frame[rows - 3:rows])
    return out


def fold(tall_rel, frame_rel, rows):
    """Keeps Needs you, Working and Failed open and folds the quiet groups to heading and count."""
    tall = lines(tall_rel)
    frame = lines(frame_rel)
    quiet = ('Scheduled', 'Done', 'Stopped', 'Recurring')
    loud = ('Needs you', 'Working', 'Failed')
    body = [tall[2]]
    current = None
    for line in tall[3:]:
        plain = SGR.sub('', line)
        head = plain.strip()
        name = next((q for q in quiet + loud if re.fullmatch(re.escape(q) + r' \d+', head)), None)
        if name is not None:
            current = name
            if name in quiet:
                body.append(line.replace(name, '▸ ' + name, 1))
            else:
                body.append(line)
            continue
        if plain.startswith(' ──'):
            break
        if current in loud:
            body.append(line)
    body_rows = rows - 5
    body = body[:body_rows] + [''] * (body_rows - len(body))
    return [frame[0], frame[1]] + body + frame[rows - 3:rows]


def write(name, frame):
    base = os.path.join(HERE, 'mockups', name)
    os.makedirs(os.path.dirname(base), exist_ok=True)
    with open(base + '.ans', 'w', encoding='utf-8') as f:
        f.write('\n'.join(l + RESET for l in frame) + '\n')
    with open(base + '.txt', 'w', encoding='utf-8') as f:
        f.write('\n'.join(SGR.sub('', l).rstrip() for l in frame) + '\n')
    subprocess.run(['/usr/bin/python3', RENDER, base + '.ans', base + '.png'], check=True)
    print('wrote', os.path.relpath(base + '.png', HERE))


write('M1-compact-column-100x30',
      compact('source/emulated/02-main-93x30.ans', 'today/emulated/02-main-100x30.ans', 30))
write('M2-compact-column-120x30',
      compact('source/emulated/03-main-113x30.ans', 'today/emulated/03-main-120x30.ans', 30))
write('M3-activity-fold-80x24',
      fold('source/emulated/01-activity-80x40.ans', 'today/emulated/01-activity-80x24.ans', 24))
