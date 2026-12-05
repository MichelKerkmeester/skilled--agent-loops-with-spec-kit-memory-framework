#!/usr/bin/env python3
"""Builds every Q150 frame as .ans and .txt, then draws each to PNG.

Usage: python3 build.py <render_sfmono.py>
"""
import json
import os
import subprocess
import sys

from canvas import Look
import screens as S

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'frames')

# (name, direction, screen, cols, rows, page, tier, ascii, icons, kitty)
FRAMES = []
for d in ('A', 'B'):
    FRAMES += [
        ('%s1-main-132x30' % d, d, 'main', 132, 30, 'dark', 'rgb', False, False, False),
        ('%s2-main-120x30' % d, d, 'main', 120, 30, 'dark', 'rgb', False, False, False),
        ('%s3-activity-80x24' % d, d, 'main', 80, 24, 'dark', 'rgb', False, False, False),
        ('%s4-inbox-answer-132x30' % d, d, 'answer', 132, 30, 'dark', 'rgb', False, False, False),
        ('%s5-chat-132x30' % d, d, 'chat', 132, 30, 'dark', 'rgb', False, False, False),
        ('%s6-main-132x30-light' % d, d, 'main', 132, 30, 'light', 'rgb', False, False, False),
        ('%s7-chat-132x30-light' % d, d, 'chat', 132, 30, 'light', 'rgb', False, False, False),
        ('%s8-main-132x30-icons' % d, d, 'main', 132, 30, 'dark', 'rgb', False, True, False),
        ('%sF1-activity-80x24-256' % d, d, 'main', 80, 24, 'dark', '256', False, False, False),
        ('%sF2-activity-80x24-16' % d, d, 'main', 80, 24, 'dark', '16', False, False, False),
        ('%sF3-activity-80x24-mono' % d, d, 'main', 80, 24, 'dark', 'mono', False, False, False),
        ('%sF4-activity-80x24-ascii' % d, d, 'main', 80, 24, 'dark', 'rgb', True, False, False),
    ]
FRAMES.append(('A9-main-132x30-kitty', 'A', 'main', 132, 30, 'dark', 'rgb', False, False, True))


def build():
    os.makedirs(OUT, exist_ok=True)
    written = []
    for name, d, screen, cols, rows, page, tier, ascii, icons, kitty in FRAMES:
        look = Look(d, page=page, tier=tier, ascii=ascii, icons=icons)
        avatars = [] if kitty else None
        if screen == 'main' and d == 'A':
            cv = S.a_main(look, cols, rows, kitty=avatars)
        else:
            cv = S.BUILDERS[d][screen](look, cols, rows)
        base = os.path.join(OUT, name)
        with open(base + '.ans', 'w', encoding='utf-8') as handle:
            handle.write(cv.ansi())
        with open(base + '.txt', 'w', encoding='utf-8') as handle:
            handle.write(cv.text())
        if avatars:
            with open(base + '.kitty.json', 'w') as handle:
                json.dump({'avatars': avatars}, handle, indent=1)
        written.append(base + '.ans')
    return written


def body(text_rows):
    """The rows strictly inside the first rule box that opens in column 0 or 1, and its inner width."""
    top = next(i for i, r in enumerate(text_rows) if r[:2].strip() in ('╭', '╭─') or r[1:2] == '╭')
    left = text_rows[top].index('╭')
    bottom = next(i for i in range(top + 1, len(text_rows)) if text_rows[i][left:left + 1] == '╰')
    right = text_rows[top].index('╮', left)
    return bottom - top - 1, right - left - 1


def measure():
    """Rows and cells each 80x24 Activity frame gives the list, against the approved P8."""
    p8 = os.path.join(HERE, '..', 'q148', 'mockups', 'P8-all-activity-80x24')
    rows = [('P8 approved baseline', p8)]
    for name in ('A3-activity-80x24', 'B3-activity-80x24', 'AF2-activity-80x24-16',
                 'BF2-activity-80x24-16'):
        rows.append((name, os.path.join(OUT, name)))
    out = ['frame\tlist_rows\tinner_cols\ttext_cols\tansi_bytes\tfill_runs']
    for label, base in rows:
        text_rows = open(base + '.txt', encoding='utf-8').read().split('\n')
        inner_rows, inner_cols = body(text_rows)
        ans = open(base + '.ans', encoding='utf-8').read()
        fill_runs = ans.count('48;2;') + ans.count('48;5;')
        out.append('%s\t%d\t%d\t%d\t%d\t%d' % (label, inner_rows, inner_cols, inner_cols - 2,
                                                  len(ans.encode('utf-8')), fill_runs))
    with open(os.path.join(HERE, 'costs.tsv'), 'w') as handle:
        handle.write('\n'.join(out) + '\n')
    print('\n'.join(out))


def main(argv):
    if len(argv) != 1:
        sys.stderr.write(__doc__)
        return 2
    files = build()
    result = subprocess.run([sys.executable, os.path.join(HERE, 'render.py'), argv[0]] + files)
    if result.returncode:
        return result.returncode
    measure()
    return subprocess.run([sys.executable, os.path.join(HERE, 'compare.py')]).returncode


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
