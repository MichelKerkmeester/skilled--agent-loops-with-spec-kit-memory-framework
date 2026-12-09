#!/usr/bin/env python3
"""Writes the published terminal index tables and the one-page contact sheet of every picture.

Usage: publish-sheet.py <desktop run folder> <phone run folder> <screenshots folder>

The two run folders are capture outputs holding run.tsv and run-meta.txt. The tables are
printed to stdout between marker lines, so the narrative of index.md stays hand-written, and
the contact sheet is written to terminal-screen/contact-sheet.html with the terminal frames
first and the component pictures after them, so one page shows every picture.
"""
import html
import os
import sys

FIELDS = 9

# The face every terminal frame is drawn in, printed on the sheet beside the head and the binary.
FONT_LINE = 'font: JetBrainsMono Nerd Font 15, line height 1.33, run with --nerd-font'


def read_runs(folder):
    runs = []
    with open(os.path.join(folder, 'run.tsv'), encoding='utf-8') as handle:
        for line in handle:
            parts = line.rstrip('\n').split('\t')
            if len(parts) != FIELDS:
                raise SystemExit('publish-sheet: %s: a run line holds %d fields' % (folder, len(parts)))
            runs.append(parts)
    return runs


def read_meta(folder):
    with open(os.path.join(folder, 'run-meta.txt'), encoding='utf-8') as handle:
        return [line.rstrip('\n') for line in handle if line.strip()]


def cell(text):
    # An escape byte cannot sit in a table cell, so it is named, as the narrative explains.
    text = text.replace('\x1b', '<Esc>').replace('​', '<U+200B>').replace('|', '\\|')
    return text


def code(text):
    return '-' if text == '-' else '`%s`' % cell(text)


def table(runs, folder, window):
    head = '| Shot | State | Args | Env | Steps | Size | Settle | %s |' % ('Emulated | Window' if window else 'Mobile')
    rule = '|' + '---|' * (9 if window else 8)
    rows = [head, rule]
    for nn, state, args, env, steps, size, settle, picture, win in runs:
        name = '%s/%s' % (folder, os.path.basename(picture))
        cells = [nn, state, code(args), code(env), code(steps), size, settle, name]
        if window:
            cells.append(win)
        rows.append('| ' + ' | '.join(cells) + ' |')
    return '\n'.join(rows)


def figure(src, caption):
    return ('<div class="pair"><figure><img src="%s" alt="%s" loading="lazy"><figcaption>%s</figcaption>'
            '</figure></div>' % (html.escape(src), html.escape(caption), html.escape(caption)))


def page(meta, desktop, phone, components):
    parts = ['<!DOCTYPE html>', '<html lang="en">', '<head>', '<meta charset="utf-8">',
             '<title>bots screenshots</title>', '<style>', STYLE, '</style>', '</head>', '<body>',
             '<header>', '<h1>bots screenshots: every published picture</h1>']
    for line in meta:
        parts.append('<p class="meta">%s</p>' % html.escape(line))
    parts.append('<p class="meta">%s</p>' % html.escape(FONT_LINE))
    parts.append('<p class="meta">%d terminal frames, %d phone frames, %d component pictures</p>'
                 % (len(desktop), len(phone), len(components)))
    parts.append('</header>')
    parts.append('<h2>Terminal screen, desktop</h2>')
    parts.append('<main class="grid">')
    for nn, state, _a, _e, _s, size, settle, picture, _w in desktop:
        parts.append(figure('desktop/' + os.path.basename(picture), '%s %s %s %s' % (nn, state, size, settle)))
    parts.append('</main>')
    parts.append('<h2>Terminal screen, phone grids</h2>')
    parts.append('<main class="grid">')
    for nn, state, _a, _e, _s, size, settle, picture, _w in phone:
        parts.append(figure('mobile/' + os.path.basename(picture), '%s %s %s %s' % (nn, state, size, settle)))
    parts.append('</main>')
    parts.append('<h2>Components, gallery renders</h2>')
    parts.append('<main class="grid">')
    for name in components:
        parts.append(figure('../components/desktop/' + name, name[:-4]))
    parts.append('</main>')
    parts.extend(['</body>', '</html>', ''])
    return '\n'.join(parts)


STYLE = """:root { color-scheme: dark; }
* { box-sizing: border-box; }
body {
  margin: 0;
  padding: 24px;
  background: #1e1e1e;
  color: #d4d4d4;
  font: 14px/1.5 -apple-system, "Helvetica Neue", Arial, sans-serif;
}
header { margin: 0 0 24px; }
h1 { margin: 0 0 8px; font-size: 20px; font-weight: 600; }
h2 { margin: 32px 0 12px; font-size: 16px; font-weight: 600; }
.meta { margin: 0; font-family: Menlo, monospace; font-size: 12px; color: #a0a0a0; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(360px, 1fr)); gap: 16px; }
.pair { display: flex; gap: 8px; align-items: flex-start; }
figure {
  flex: 1 1 0;
  min-width: 0;
  margin: 0;
  padding: 8px;
  background: #262626;
  border: 1px solid #333333;
  border-radius: 6px;
}
figure img { display: block; width: 100%; height: auto; image-rendering: pixelated; }
figcaption {
  margin-top: 6px;
  font-family: Menlo, monospace;
  font-size: 11px;
  color: #a0a0a0;
  overflow-wrap: anywhere;
}"""


def main(argv):
    if len(argv) != 3:
        raise SystemExit('usage: publish-sheet.py <desktop run folder> <phone run folder> <screenshots folder>')
    desktop_dir, phone_dir, shots = argv
    desktop, phone = read_runs(desktop_dir), read_runs(phone_dir)
    if read_meta(desktop_dir) != read_meta(phone_dir):
        raise SystemExit('publish-sheet: the two sets name different heads or binaries')
    components = sorted(name for name in os.listdir(os.path.join(shots, 'components', 'desktop')) if name.endswith('.png'))
    sheet = page(read_meta(desktop_dir), desktop, phone, components)
    with open(os.path.join(shots, 'terminal-screen', 'contact-sheet.html'), 'w', encoding='utf-8', newline='\n') as handle:
        handle.write(sheet)
    print('<!-- desktop table -->')
    print(table(desktop, 'desktop', True))
    print('<!-- phone table -->')
    print(table(phone, 'mobile', False))


if __name__ == '__main__':
    main(sys.argv[1:])
