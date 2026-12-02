#!/usr/bin/env python3
"""Build the target mockups from the tagged frames beside this script.

Every frame in the frame document becomes an ANSI file, a plain text file carrying its caret line
and a PNG drawn by the capture renderer. The page beside them pairs each target with the before
shot of the same screen.
"""

import argparse
import html
import os
import re
import shutil
import subprocess

ESC = '\x1b'
RESET = ESC + '[0m'
LIGHT_BG = ESC + '[48;2;250;250;250m'
LIGHT_FG = ESC + '[38;2;40;40;40m'

# The role letters a tag may name, each with the SGR code its span is drawn in.
ROLES = {
    'm': '2',
    'b': '1',
    'a': '36',
    'A': '1;36',
    'y': '33',
    'Y': '1;33',
    'r': '31',
    'g': '32',
    'w': '36',
}

REQUIRED_FIELDS = ('id', 'name', 'cols', 'rows', 'before', 'caret', 'light')

FENCE_OPEN = '```frame '
FENCE_CLOSE = '```'
NOTE_PREFIX = 'Note: '
HEAD_PREFIX = 'Head: '
HEAD_CHARS = 11
FRAME_FILE = 'frames.md'
PAGE_FILE = 'compare.html'
BEFORE_FOLDER = 'before'
NONE_BEFORE = 'none'
META_FILE = 'run-meta.txt'
TITLE = 'bots-ui redesign: before and after'


def parse_fields(text):
    """Splits the space-separated key=value pairs of a frame's opening line."""
    fields = {}
    for part in re.split(r'\s+', text.strip()):
        if not part:
            continue
        if '=' not in part:
            raise SystemExit('build: a frame field is not key=value: %r' % part)
        key, value = part.split('=', 1)
        fields[key] = value
    for key in REQUIRED_FIELDS:
        if key not in fields:
            raise SystemExit('build: a frame has no %s field: %r' % (key, text.strip()))
    return fields


def parse_frames(text):
    """Reads every frame block and the note above it from the frame document."""
    frames = []
    note = ''
    lines = text.split('\n')
    index = 0
    while index < len(lines):
        line = lines[index]
        if line.startswith(NOTE_PREFIX):
            note = line[len(NOTE_PREFIX):]
            index += 1
            continue
        if not line.startswith(FENCE_OPEN):
            index += 1
            continue
        fields = parse_fields(line[len(FENCE_OPEN):])
        body = []
        index += 1
        while index < len(lines) and lines[index] != FENCE_CLOSE:
            body.append(lines[index])
            index += 1
        if index >= len(lines):
            raise SystemExit('build: a frame fence is never closed: %s' % fields['id'])
        frames.append({'fields': fields, 'note': note, 'body': body})
        index += 1
    return frames


def split_row(row):
    """Splits one tagged row into its spans and its plain text."""
    spans = []
    plain = []
    index = 0
    while index < len(row):
        if row[index] == '{':
            bar = row.find('|', index + 1)
            close = row.find('}', bar + 1) if bar != -1 else -1
            if bar != -1 and close != -1:
                role = row[index + 1:bar]
                if role not in ROLES:
                    raise SystemExit('build: a tag names no known role: %r' % role)
                text = row[bar + 1:close]
                spans.append((role, text))
                plain.append(text)
                index = close + 1
                continue
        spans.append((None, row[index]))
        plain.append(row[index])
        index += 1
    return spans, ''.join(plain)


def ansi_row(spans, cols, light):
    """Draws one row as SGR text, padded to the frame width."""
    parts = []
    width = 0
    for role, text in spans:
        width += len(text)
        if role is None:
            parts.append(text)
        else:
            parts.append(ESC + '[' + ROLES[role] + 'm' + text + RESET)
    if width < cols:
        parts.append(' ' * (cols - width))
    body = ''.join(parts)
    if not light:
        return body
    return LIGHT_BG + LIGHT_FG + body.replace(RESET, RESET + LIGHT_BG + LIGHT_FG) + RESET


def frame_rows(frame):
    """Turns a frame's tagged body into its ANSI rows and its plain rows."""
    fields = frame['fields']
    try:
        cols = int(fields['cols'])
        rows = int(fields['rows'])
    except ValueError:
        raise SystemExit('build: a frame size is not a number: %s' % fields['id'])
    light = fields['light'] == 'yes'
    ansi = []
    plain = []
    for row in frame['body']:
        spans, text = split_row(row)
        ansi.append(ansi_row(spans, cols, light))
        plain.append(text + ' ' * (cols - len(text)) if len(text) < cols else text)
    while len(ansi) < rows:
        ansi.append(ansi_row([], cols, light))
        plain.append(' ' * cols)
    return ansi, plain


def caret_line(value):
    """Turns a frame's caret field into the caret line the renderer reads."""
    if value == 'none':
        return 'cursor 0 0 0'
    parts = value.split(',')
    if len(parts) != 2 or not all(part.isdigit() for part in parts):
        raise SystemExit('build: a caret is neither none nor X,Y: %r' % value)
    return 'cursor %s %s 1' % (parts[0], parts[1])


def write_text(path, text):
    """Writes text as UTF-8."""
    with open(path, 'w', encoding='utf-8') as handle:
        handle.write(text)


def read_head(before_dir):
    """Reads the short head from the run metadata beside the before set."""
    path = os.path.join(os.path.dirname(os.path.abspath(before_dir)), META_FILE)
    if not os.path.exists(path):
        raise SystemExit('build: no run metadata at %s' % path)
    with open(path, 'r', encoding='utf-8') as handle:
        for line in handle:
            if line.startswith(HEAD_PREFIX):
                value = line[len(HEAD_PREFIX):].strip()
                if value:
                    return value[:HEAD_CHARS]
    raise SystemExit('build: no head line in %s' % path)


def copy_before(before_dir, name, out_dir, copied):
    """Copies one before shot beside the page, once per distinct name, and nothing for none."""
    if name == NONE_BEFORE:
        return
    if name in copied:
        return
    source = os.path.join(before_dir, name + '.png')
    if not os.path.exists(source):
        raise SystemExit('build: no before shot at %s' % source)
    folder = os.path.join(out_dir, BEFORE_FOLDER)
    os.makedirs(folder, exist_ok=True)
    shutil.copyfile(source, os.path.join(folder, name + '.png'))
    copied.add(name)


def render_frame(render, ans_path, png_path):
    """Runs the capture renderer on one ANSI file."""
    try:
        subprocess.run(['/usr/bin/python3', render, ans_path, png_path], check=True)
    except subprocess.CalledProcessError as error:
        raise SystemExit(
            'build: the renderer failed on %s with status %d' % (ans_path, error.returncode))


def page_text(head, frames):
    """Builds the before and after page."""
    lines = [
        '<!DOCTYPE html>',
        '<html lang="en">',
        '<head>',
        '<meta charset="utf-8">',
        '<title>%s</title>' % TITLE,
        '<style>',
        'body { background: #111; color: #ddd; font-family: ui-monospace, SFMono-Regular, '
        'Menlo, Consolas, monospace; margin: 24px; }',
        'h1 { font-size: 20px; }',
        'h2 { font-size: 15px; }',
        '.note { color: #999; }',
        '.row { display: flex; flex-direction: row; gap: 16px; }',
        'figure { flex: 1; margin: 0; }',
        'img { width: 100%; border: 1px solid #333; }',
        'section { margin-bottom: 40px; }',
        'figcaption { color: #999; font-size: 12px; }',
        '</style>',
        '</head>',
        '<body>',
        '<h1>%s</h1>' % TITLE,
        '<p>Left: the 020.008 before shot taken at %s. Right: the 020.009 target frame. '
        'Each pair shows the same screen at the same size. A frame with no before shot says so '
        'on the left. The target frames render with the same renderer as the before set.</p>'
        % html.escape(head),
    ]
    for frame in frames:
        fields = frame['fields']
        ident = html.escape(fields['id'])
        name = html.escape(fields['name'])
        before = html.escape(fields['before'])
        lines.append('<section class="pair" id="%s">' % ident)
        lines.append('<h2>%s · %s · %sx%s</h2>'
                     % (ident, name, fields['cols'], fields['rows']))
        lines.append('<p class="note">%s</p>' % html.escape(frame['note']))
        lines.append('<div class="row">')
        if fields['before'] == NONE_BEFORE:
            lines.append('<figure><p class="none">No before shot in the set</p>'
                         '<figcaption>Before · none</figcaption></figure>')
        else:
            lines.append('<figure><img src="before/%s.png" alt="Before: %s">'
                         '<figcaption>Before · %s</figcaption></figure>'
                         % (before, before, before))
        lines.append('<figure><img src="%s-%s.png" alt="After: %s %s">'
                     '<figcaption>After · %s</figcaption></figure>'
                     % (ident, name, ident, name, ident))
        lines.append('</div>')
        lines.append('</section>')
    lines.append('</body>')
    lines.append('</html>')
    return '\n'.join(lines) + '\n'


def main(argv):
    """Builds every frame and the page, and returns the exit status."""
    parser = argparse.ArgumentParser(
        description='Build the target mockups from the tagged frames beside this script.')
    parser.add_argument('--render', required=True, help='path to the capture renderer')
    parser.add_argument('--before-dir', required=True, help='folder of before PNGs')
    args = parser.parse_args(argv)
    out_dir = os.path.dirname(os.path.abspath(__file__))
    frames_path = os.path.join(out_dir, FRAME_FILE)
    if not os.path.exists(frames_path):
        raise SystemExit('build: no frame document at %s' % frames_path)
    with open(frames_path, 'r', encoding='utf-8') as handle:
        frames = parse_frames(handle.read())
    if not frames:
        raise SystemExit('build: no frame in %s' % frames_path)
    head = read_head(args.before_dir)
    copied = set()
    for frame in frames:
        fields = frame['fields']
        stem = '%s-%s' % (fields['id'], fields['name'])
        ansi, plain = frame_rows(frame)
        ans_path = os.path.join(out_dir, stem + '.ans')
        txt_path = os.path.join(out_dir, stem + '.txt')
        png_path = os.path.join(out_dir, stem + '.png')
        write_text(ans_path, '\n'.join(ansi) + '\n')
        write_text(txt_path, '\n'.join(plain + [caret_line(fields['caret'])]) + '\n')
        render_frame(args.render, ans_path, png_path)
        copy_before(args.before_dir, fields['before'], out_dir, copied)
        print('%s ok' % fields['id'])
    write_text(os.path.join(out_dir, PAGE_FILE), page_text(head, frames))
    print('frames=%d' % len(frames))
    return 0


if __name__ == '__main__':
    raise SystemExit(main(None))
