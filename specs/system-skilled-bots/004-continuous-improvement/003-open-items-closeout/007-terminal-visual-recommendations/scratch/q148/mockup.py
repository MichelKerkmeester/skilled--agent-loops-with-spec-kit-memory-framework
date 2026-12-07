#!/usr/bin/env python3
"""Builds the Q148 polish mockups from frames the real screen drew.

None of the six changes exists in the crate, so each mockup is put together from captures of
today's screen. The frame is cut into its panes: the bots column, the Activity list and the detail
band of the 132x30 frame, and the list of the 80x24 frame. Every line inside a pane is the screen's
own cells, and each change only restyles cells, moves lines or draws the rule and footer it names.
The Activity list is read from a taller capture with its blank rows dropped, which gives the same
lines as the 30-row frame plus the ones below it, so a change that frees a row shows what moves up.

Usage: python3 mockup.py <renderer>
"""
import os
import re
import subprocess
import sys

import grid

HERE = os.path.dirname(os.path.abspath(__file__))
RENDER = sys.argv[1]
Q144 = os.path.join(HERE, '..', 'q144')

TILE = ('rgb', 179, 219, 244)
ORANGE = ('rgb', 234, 88, 12)
RED = ('rgb', 228, 0, 20)
QUIET = ('rgb', 128, 128, 128)
KEY = ('rgb', 208, 208, 208)
BRIGHT = ('rgb', 228, 228, 228)
FRAME = ('rgb', 88, 88, 88)
ACCENT = TILE
PLAIN = grid.PLAIN
HEADING = re.compile(r'^(Needs you|Working|Scheduled|Done|Stopped|Failed|Recurring) \d+$')


def st(fg=None, bg=None, bold=False):
    return (fg, bg, bold, False, False, False, False)


def text_of(cells):
    return ''.join(c[0] for c in cells).strip()


def blank_row(n):
    return [[' ', PLAIN] for _ in range(n)]


def copy_row(cells):
    return [[c[0], c[1]] for c in cells]


def list_stream(path, cols, x0, x1, stop_at_rule):
    """The Activity list's lines from a tall capture, blank rows dropped."""
    rows = grid.read(path, cols)
    out = []
    for cells in rows[2:]:
        part = cells[x0:x1]
        t = text_of(part)
        if stop_at_rule and t.startswith('──'):
            break
        if t == '' or t.startswith('2 working ·') or t.startswith('Alt+1') or t.startswith('/ commands'):
            continue
        out.append(copy_row(part))
    return out


def narrow(cells, at):
    """Drops one cell of the blank gap between a row's name and its age, so a row fits inside a
    rule one cell narrower with its age still right-aligned."""
    if cells[at][0] == ' ':
        return cells[:at] + cells[at + 1:]
    return cells[:-1]


def mute_tiles(lines, keep_selected):
    for cells in lines:
        selected = keep_selected and cells[0][0] == '▌'
        for c in cells:
            if c[1][1] == TILE and not selected:
                fg, bg, bold, dim, it, un, rv = c[1]
                c[1] = (TILE, None, True, dim, it, un, rv)


def light_marks(lines):
    for cells in lines:
        for x, c in enumerate(cells):
            if c[0] in '●✗' and c[1][1] in (ORANGE, RED):
                band = cells[x + 1][1][1] if x + 1 < len(cells) else None
                c[1] = st(c[1][1], band, False)


def headings(lines, spaced):
    out = []
    first = True
    for cells in lines:
        if HEADING.match(text_of(cells)):
            for c in cells:
                if c[0] != ' ':
                    c[1] = st(BRIGHT, c[1][1], True)
            if spaced and not first:
                out.append(blank_row(len(cells)))
            first = False
        out.append(cells)
    return out


def footer_line(width):
    parts = [('Enter', 'answer'), ('↑↓', 'select'), ('Alt+1..4', 'tabs'), ('/', 'commands'),
             ('?', 'help'), ('Ctrl+D', 'exit')]
    cells = [[' ', PLAIN]]
    for i, (key, word) in enumerate(parts):
        if i:
            cells += [[ch, st(QUIET)] for ch in ' · ']
        cells += [[ch, st(KEY)] for ch in key]
        cells += [[ch, st(QUIET)] for ch in ' ' + word]
    return cells[:width] + blank_row(width - len(cells))


def status_line(width, row, drop_repeats):
    if not drop_repeats:
        return row
    cells = [[ch, st(QUIET)] for ch in ' read 0s ago']
    return cells + blank_row(width - len(cells))


def put(frame, y, x, cells):
    for i, c in enumerate(cells):
        if 0 <= x + i < len(frame[y]):
            frame[y][x + i] = [c[0], c[1]]


def title_cells(text, focused):
    ink = st(BRIGHT, None, True) if focused else st(QUIET)
    return [[ch, ink] for ch in ' ' + text + ' ']


def draw_box(frame, top, bottom, xs, focused_span, titles):
    """Draws the pane rules: verticals at xs, a top and a bottom rule, titles on the top rule."""
    lo, hi = focused_span
    for x in range(xs[0], xs[-1] + 1):
        ink = st(ACCENT) if lo <= x <= hi else st(FRAME)
        if x == xs[0]:
            a, b = '╭', '╰'
        elif x == xs[-1]:
            a, b = '╮', '╯'
        elif x in xs:
            a, b = '┬', '┴'
        else:
            a, b = '─', '─'
        frame[top][x] = [a, ink]
        frame[bottom][x] = [b, ink]
    for x in xs:
        ink = st(ACCENT) if lo <= x <= hi else st(FRAME)
        for y in range(top + 1, bottom):
            frame[y][x] = ['│', ink]
    for x, text, focused in titles:
        put(frame, top, x, title_cells(text, focused))


def main_frame(changes):
    W, H = 132, 30
    src = grid.read(os.path.join(Q144, 'today', 'emulated', '04-main-132x30.ans'), W)
    tall = list_stream(os.path.join(HERE, 'source', 'emulated', '01-main-132x40.ans'), W, 31, 80, False)
    side = [copy_row(r[0:30]) for r in src[2:27]]
    detail = [copy_row(r[80:132]) for r in src[2:27]]
    lst = tall
    footer = [copy_row(r) for r in src[27:30]]
    frame = [copy_row(r) for r in src[0:2]] + [blank_row(W) for _ in range(H - 2)]

    if 1 in changes:
        mute_tiles(side, True)
        mute_tiles(detail, False)
    if 5 in changes:
        light_marks(side)
        light_marks(lst)
        light_marks(detail)
    if 6 in changes:
        detail_title = 'hello'
        detail = detail[1:]
        # The header's bot count repeats the column's own count while the column shows.
        put(frame, 0, W - 9, [[' ', frame[0][W - 9][1]] for _ in range(9)])
    else:
        detail_title = 'hello · 1 needs you'
    if 4 in changes:
        footer = [status_line(W, footer[0], 6 in changes), footer_line(W)]
    elif 6 in changes:
        footer = [status_line(W, footer[0], True)] + footer[1:]
    body_top, body_end = 2, H - len(footer)

    if 2 in changes:
        # The rule under the tabs keeps only the active tab's underline, so two rules never stack.
        frame[1] = [[' ' if c[0] in '─┬' else c[0], c[1]] for c in frame[1]]
        side_title = text_of(side[0])
        list_title = 'Activity · ' + text_of(lst[0])
        side_body = [copy_row(r[1:]) for r in side[1:]]
        lst_body = lst[1:]
        if 3 in changes:
            lst_body = headings(lst_body, True)
        if 6 not in changes:
            detail = detail[1:]
        inner = body_end - body_top - 2
        for i in range(inner):
            y = body_top + 1 + i
            if i < len(side_body):
                put(frame, y, 1, side_body[i])
            if i < len(lst_body):
                put(frame, y, 31, narrow(lst_body[i], 30)[:48])
            if i < len(detail):
                put(frame, y, 81, detail[i][1:51])
        draw_box(frame, body_top, body_end - 1, [0, 30, 80, 131], (30, 80),
                 [(2, side_title, False), (32, list_title, True), (82, detail_title, False)])
    else:
        lst_body = headings(lst, 3 in changes)
        for i in range(body_end - body_top):
            y = body_top + i
            if i < len(side):
                put(frame, y, 0, side[i])
            frame[y][30] = ['│', st(QUIET)]
            if i < len(lst_body):
                put(frame, y, 31, lst_body[i])
            if i < len(detail):
                put(frame, y, 80, detail[i])
    for i, row in enumerate(footer):
        frame[body_end + i] = row
    return frame


def activity_frame(changes):
    W, H = 80, 24
    src = grid.read(os.path.join(Q144, 'today', 'emulated', '01-activity-80x24.ans'), W)
    lst = list_stream(os.path.join(Q144, 'source', 'emulated', '01-activity-80x40.ans'), W, 0, 80, True)
    footer = [copy_row(r) for r in src[21:24]]
    frame = [copy_row(r) for r in src[0:2]] + [blank_row(W) for _ in range(H - 2)]
    if 5 in changes:
        light_marks(lst)
    if 4 in changes:
        footer = [status_line(W, footer[0], 6 in changes), footer_line(W)]
    elif 6 in changes:
        footer = [status_line(W, footer[0], True)] + footer[1:]
    body_top, body_end = 2, H - len(footer)
    if 2 in changes:
        frame[1] = [[' ' if c[0] in '─┬' else c[0], c[1]] for c in frame[1]]
        title = 'Activity · ' + text_of(lst[0])
        body = headings(lst[1:], 3 in changes)
        for i in range(body_end - body_top - 2):
            if i < len(body):
                put(frame, body_top + 1 + i, 1, narrow(narrow(body[i], 60), 60)[:77])
        draw_box(frame, body_top, body_end - 1, [0, 79], (0, 79), [(2, title, True)])
    else:
        body = headings(lst, 3 in changes)
        for i in range(body_end - body_top):
            if i < len(body):
                put(frame, body_top + i, 0, body[i])
    for i, row in enumerate(footer):
        frame[body_end + i] = row
    return frame


def write(name, frame):
    base = os.path.join(HERE, 'mockups', name)
    os.makedirs(os.path.dirname(base), exist_ok=True)
    with open(base + '.ans', 'w', encoding='utf-8') as f:
        f.write(grid.write(frame))
    with open(base + '.txt', 'w', encoding='utf-8') as f:
        f.write(grid.text(frame))
    subprocess.run(['/usr/bin/python3', RENDER, base + '.ans', base + '.png'], check=True)
    print('wrote', os.path.relpath(base + '.png', HERE))


write('P0-unchanged-main-132x30', main_frame(set()))
write('P1-muted-tiles-132x30', main_frame({1}))
write('P2-pane-borders-132x30', main_frame({2}))
write('P3-group-headings-132x30', main_frame({3}))
write('P4-one-line-footer-132x30', main_frame({4}))
write('P5-light-marks-132x30', main_frame({5}))
write('P6-no-repeats-132x30', main_frame({6}))
write('P7-all-main-132x30', main_frame({1, 2, 3, 4, 5, 6}))
write('P8-all-activity-80x24', activity_frame({1, 2, 3, 4, 5, 6}))
