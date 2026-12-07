#!/usr/bin/env python3
"""Writes a capture set's index and contact sheet from its run record.

The capture step records one line per shot and three lines of run metadata. This writer turns
that record into the two files a reader opens: a markdown index with one row per shot, and a
self-contained HTML page that shows every frame beside its real-window shot. It reads nothing
else, so a set can be re-sheeted without re-running a capture, and it writes no file outside
the set's own folder.
"""

import html
import os
import sys
import tempfile

# The run record's field count, so a short line is named instead of silently shifting a column.
RUN_FIELDS = 9

# The metadata line count the index and the page both print.
META_LINES = 3

# The index table, with the rule derived from the header so the two can never disagree.
TABLE_HEADER = '| Shot | State | Args | Env | Steps | Size | Settle | Emulated | Window |'
TABLE_RULE = '|' + '---|' * (TABLE_HEADER.count('|') - 1)

# A dark page, because every frame is a dark terminal and a light page would glare beside it.
PAGE_STYLE = """\
:root { color-scheme: dark; }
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
}
"""


class SheetError(Exception):
    """A problem with the run record or with the folder that holds it."""


def read_text(path):
    """Reads a file as text, replacing any byte that is not valid UTF-8."""
    try:
        with open(path, 'r', encoding='utf-8', errors='replace') as handle:
            return handle.read()
    except OSError as error:
        raise SheetError('cannot read %s: %s' % (path, error))


def write_text(path, text):
    """Writes text as UTF-8 with plain newlines, so a re-run produces the same bytes."""
    try:
        with open(path, 'w', encoding='utf-8', newline='\n') as handle:
            handle.write(text)
    except OSError as error:
        raise SheetError('cannot write %s: %s' % (path, error))


def child_folder():
    """Returns the folder that holds the harness and the capture sets."""
    harness = os.path.dirname(os.path.abspath(__file__))
    return os.path.dirname(os.path.dirname(harness))


def read_meta(folder):
    """Reads the run metadata lines, so the index and the page carry the same head and outcome."""
    path = os.path.join(folder, 'run-meta.txt')
    lines = [line.rstrip('\r') for line in read_text(path).split('\n')]
    lines = [line for line in lines if line.strip()]
    if len(lines) != META_LINES:
        raise SheetError('%s holds %d lines, expected %d' % (path, len(lines), META_LINES))
    return lines


def read_runs(folder):
    """Reads the run record as a list of field lists, ordered by shot number."""
    path = os.path.join(folder, 'run.tsv')
    runs = []
    for number, line in enumerate(read_text(path).split('\n'), start=1):
        if not line.strip():
            continue
        fields = line.split('\t')
        if len(fields) != RUN_FIELDS:
            raise SheetError('%s line %d holds %d fields, expected %d'
                             % (path, number, len(fields), RUN_FIELDS))
        runs.append(fields)
    # A shot number runs past 99, so a shorter number sorts first and 100 never lands before 11.
    runs.sort(key=lambda fields: (len(fields[0]), fields[0]))
    return runs


def escape_cell(text):
    """Escapes a table cell, so a pipe inside a step never splits the row.

    A mouse report's escape byte and a zero-width space are named, because neither shows in a
    rendered table.
    """
    return text.replace('|', '\\|').replace('\x1b', '<Esc>').replace('\u200b', '<U+200B>')


def window_source(cell):
    """Returns the window PNG a cell names, or None when the cell names none."""
    if not cell.startswith('window/'):
        return None
    return cell.split(' ', 1)[0]


def build_index(name, meta, runs):
    """Builds the markdown index, one row per shot in shot order."""
    lines = ['# Captures: %s' % name, '']
    lines.extend(meta)
    lines.append('')
    lines.append(TABLE_HEADER)
    lines.append(TABLE_RULE)
    for nn, state, args, env, steps, size, settle, emulated, window in runs:
        lines.append('| %s | %s | %s | %s | `%s` | %s | %s | %s | %s |' % (
            escape_cell(nn),
            escape_cell(state),
            escape_cell(args),
            escape_cell(env),
            escape_cell(steps),
            escape_cell(size),
            escape_cell(settle),
            escape_cell(emulated),
            escape_cell(window),
        ))
    return '\n'.join(lines) + '\n'


def build_page(name, meta, runs):
    """Builds the self-contained page, one card per frame with its window shot beside it."""
    parts = [
        '<!DOCTYPE html>',
        '<html lang="en">',
        '<head>',
        '<meta charset="utf-8">',
        '<title>Captures: %s</title>' % html.escape(name),
        '<style>',
        PAGE_STYLE.rstrip('\n'),
        '</style>',
        '</head>',
        '<body>',
        '<header>',
        '<h1>Captures: %s</h1>' % html.escape(name),
    ]
    for line in meta:
        parts.append('<p class="meta">%s</p>' % html.escape(line))
    parts.append('</header>')
    parts.append('<main class="grid">')
    for nn, state, args, env, steps, size, settle, emulated, window in runs:
        if emulated in ('', '-'):
            continue
        figures = [
            '<figure><img src="%s" alt="%s" loading="lazy">'
            '<figcaption>%s %s %s %s</figcaption></figure>'
            % (html.escape(emulated, quote=True),
               html.escape(state, quote=True),
               html.escape(nn),
               html.escape(state),
               html.escape(size),
               html.escape(settle))
        ]
        source = window_source(window)
        if source is not None:
            figures.append(
                '<figure><img src="%s" alt="%s"></figure>'
                % (html.escape(source, quote=True),
                   html.escape('%s window' % state, quote=True)))
        parts.append('<div class="pair">%s</div>' % ''.join(figures))
    parts.append('</main>')
    parts.append('</body>')
    parts.append('</html>')
    return '\n'.join(parts) + '\n'


def write_sheet(folder, name):
    """Writes the index and the contact sheet for one capture set and returns its runs."""
    if not os.path.isdir(folder):
        raise SheetError('the capture folder does not exist: %s' % folder)
    meta = read_meta(folder)
    runs = read_runs(folder)
    write_text(os.path.join(folder, 'index.md'), build_index(name, meta, runs))
    write_text(os.path.join(folder, 'contact-sheet.html'), build_page(name, meta, runs))
    return runs


def self_test():
    """Builds a two-shot sample folder, writes its sheet and checks both files."""
    try:
        from PIL import Image
    except ImportError as error:
        raise SheetError('self-test: PIL is not importable by %s: %s' % (sys.executable, error))
    with tempfile.TemporaryDirectory() as folder:
        emulated = os.path.join(folder, 'emulated')
        os.makedirs(emulated)
        for nn, state in (('01', 'first-run'), ('02', 'activity-rows')):
            Image.new('RGB', (8, 8), (30, 30, 30)).save(
                os.path.join(emulated, '%s-%s.png' % (nn, state)))
        write_text(os.path.join(folder, 'run.tsv'), '\n'.join([
            '\t'.join(['01', 'first-run', '-', '-', '-', '140x40', 'settled',
                       'emulated/01-first-run.png', '-']),
            '\t'.join(['02', 'activity-rows', '--ascii', 'NO_COLOR=1', 'key M-1 ; wait Activity',
                       '140x40', 'nosettle', 'emulated/02-activity-rows.png',
                       'window/02-activity-rows.png (140x40)']),
        ]) + '\n')
        write_text(os.path.join(folder, 'run-meta.txt'),
                   'Head: 0000000000000000000000000000000000000000\n'
                   'bots-ui: bots-ui 0.1.0\n'
                   'window: ok\n')
        write_sheet(folder, 'sample')
        index = read_text(os.path.join(folder, 'index.md'))
        page = read_text(os.path.join(folder, 'contact-sheet.html'))
        rows = [line for line in index.split('\n')
                if line.startswith('| ') and not line.startswith('| Shot')]
        if len(rows) != 2:
            raise SheetError('self-test: the index holds %d rows, expected 2' % len(rows))
        if 'Head:' not in index:
            raise SheetError('self-test: the index lost its Head line')
        if page.count('<img src="emulated/') != 2:
            raise SheetError('self-test: the page holds %d emulated images, expected 2'
                             % page.count('<img src="emulated/'))
        if page.count('<img src="window/') != 1:
            raise SheetError('self-test: the page holds %d window images, expected 1'
                             % page.count('<img src="window/'))
        if '<script' in page:
            raise SheetError('self-test: the page holds a script tag')
    print('self-test ok')
    return 0


def usage(problem):
    """Prints a usage problem, when there is one, and the three accepted forms."""
    if problem:
        sys.stderr.write('sheet: %s\n' % problem)
    sys.stderr.write('usage: sheet.py --set before|after\n'
                     '       sheet.py --dir <folder>\n'
                     '       sheet.py --self-test\n')
    return 2


def main(argv):
    """Writes one set's sheet, or runs the self-test, and returns the exit status."""
    try:
        if argv == ['--self-test']:
            return self_test()
        if len(argv) == 2 and argv[0] == '--set':
            if argv[1] not in ('before', 'after'):
                return usage('--set takes before or after, got: %s' % argv[1])
            write_sheet(os.path.join(child_folder(), 'captures', argv[1]), argv[1])
            return 0
        if len(argv) == 2 and argv[0] == '--dir':
            folder = os.path.abspath(argv[1])
            write_sheet(folder, os.path.basename(folder))
            return 0
        if not argv:
            return usage('')
        return usage('unknown arguments: %s' % ' '.join(argv))
    except SheetError as error:
        sys.stderr.write('sheet: %s\n' % error)
        return 1


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
