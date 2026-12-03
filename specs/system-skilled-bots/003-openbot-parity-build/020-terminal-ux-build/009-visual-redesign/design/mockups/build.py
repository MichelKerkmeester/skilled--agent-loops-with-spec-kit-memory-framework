#!/usr/bin/env python3
"""Build the target mockups from the tagged frames beside this script.

Every frame in the frame document becomes an ANSI file, a plain text file carrying its caret line
and a PNG drawn by the capture renderer. The page beside them pairs each target with the before
shot of the same screen, the after shot the app drew of that screen and the matching Orca screen
in words. --after-dir names the folder the after shots are copied from and holds the app's own
after set beside this script by default. --check compares the files already on disk with that
output and writes nothing.
"""

import argparse
import html
import os
import re
import shutil
import struct
import subprocess

ESC = '\x1b'
RESET = ESC + '[0m'
LIGHT_BG = ESC + '[48;2;250;250;250m'
LIGHT_FG = ESC + '[38;2;40;40;40m'

# The cell the capture renderer draws, in whole pixels: SF Mono at 15 points, two pixels to the
# point, so a frame of cols by rows comes out cols * CELL_WIDTH wide and rows * CELL_HEIGHT tall.
CELL_WIDTH = 18
CELL_HEIGHT = 36

# A PNG holds its pixel width and height as two big-endian unsigned ints just past its signature
# and the IHDR chunk header, so one eight-byte slice reads both.
PNG_SIZE_AT = 16

# The role names a tag may name, each with the SGR code its span is drawn in.
ROLES = {
    'm': '38;2;128;128;128',
    'm5': '38;5;244',
    'd': '2',
    'b': '1',
    'a': '36',
    'A': '1;36',
    'y': '33',
    'Y': '1;33',
    'r': '31',
    'g': '32',
    'w': '38;2;190;129;4',
    'q': '38;2;234;88;12',
    'f': '38;2;228;0;20',
    't': '1;38;2;0;0;0;48;2;179;219;244',
    'q5': '38;5;166',
    'w5': '38;5;136',
    'f5': '38;5;160',
    't5': '1;38;5;16;48;5;153',
}

# A tag's role is a name above or a foreground and background colour pair.
ROLE_TAG = re.compile(r'^[A-Za-z0-9#/]+$')
ROLE_PAIR = re.compile(r'^#([0-9a-f]{6})/#([0-9a-f]{6})$')

# A frame's id, name and before shot name the files it writes, so each is held to a shape
# that cannot climb out of the folder.
FRAME_ID = re.compile(r'^M[0-9]{2}$')
FRAME_NAME = re.compile(r'^[a-z0-9]+(-[a-z0-9]+)*$')
BEFORE_NAME = re.compile(r'^[0-9]{2}-[a-z0-9]+(-[a-z0-9]+)*$')


def role_code(role):
    """Returns the SGR code a role is drawn in, or its colour pair as true colour."""
    if role in ROLES:
        return ROLES[role]
    pair = ROLE_PAIR.match(role)
    if pair is None:
        raise SystemExit('build: a tag names no known role: %r' % role)
    fore = pair.group(1)
    back = pair.group(2)
    return '38;2;%d;%d;%d;48;2;%d;%d;%d' % (
        int(fore[0:2], 16), int(fore[2:4], 16), int(fore[4:6], 16),
        int(back[0:2], 16), int(back[2:4], 16), int(back[4:6], 16))


REQUIRED_FIELDS = ('id', 'name', 'cols', 'rows', 'before', 'caret', 'light')

FENCE_OPEN = '```frame '
FENCE_CLOSE = '```'
NOTE_PREFIX = 'Note: '
ORCA_PREFIX = 'Orca: '
CLAUDE_PREFIX = 'Claude: '
DECLINED_PREFIX = 'DECLINED'
WEIGHED_PREFIX = 'WEIGHED'
WAITS_PREFIX = 'WAITS FOR'
HEAD_PREFIX = 'Head: '
HEAD_CHARS = 11
FRAME_FILE = 'frames.md'
PAGE_FILE = 'compare.html'
BEFORE_FOLDER = 'before'
NONE_BEFORE = 'none'
AFTER_FOLDER = 'after'
NO_AFTER = 'no after shot'
META_FILE = 'run-meta.txt'
TITLE = 'bots-ui redesign: before and after'

# The after shots sit beside this unit's captures, so the default resolves against the script and
# not against the directory a build happens to be started from.
AFTER_DIR_DEFAULT = os.path.join('..', '..', 'captures', 'after', 'emulated')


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
    # These three name files the build writes, so an unsafe value is refused before the join.
    for key, pattern in (('id', FRAME_ID), ('name', FRAME_NAME), ('before', BEFORE_NAME)):
        value = fields[key]
        if key == 'before' and value == NONE_BEFORE:
            continue
        if pattern.fullmatch(value) is None:
            raise SystemExit('build: a frame field holds an unsafe value: %s=%r' % (key, value))
    return fields


def parse_frames(text):
    """Reads every frame block with its note line, its Orca line and its Claude Code line."""
    frames = []
    note = ''
    orca = ''
    claude = ''
    lines = text.split('\n')
    index = 0
    while index < len(lines):
        line = lines[index]
        if line.startswith(NOTE_PREFIX):
            note = line[len(NOTE_PREFIX):]
            index += 1
            continue
        if line.startswith(ORCA_PREFIX):
            orca = line[len(ORCA_PREFIX):]
            index += 1
            continue
        if line.startswith(CLAUDE_PREFIX):
            claude = line[len(CLAUDE_PREFIX):]
            index += 1
            continue
        if not line.startswith(FENCE_OPEN):
            index += 1
            continue
        fields = parse_fields(line[len(FENCE_OPEN):])
        if not orca:
            raise SystemExit('build: a frame has no Orca line: %s' % fields['id'])
        body = []
        index += 1
        while index < len(lines) and lines[index] != FENCE_CLOSE:
            body.append(lines[index])
            index += 1
        if index >= len(lines):
            raise SystemExit('build: a frame fence is never closed: %s' % fields['id'])
        frames.append({'fields': fields, 'note': note, 'orca': orca,
                       'claude': claude, 'body': body})
        orca = ''
        claude = ''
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
                if ROLE_TAG.match(role) is not None:
                    role_code(role)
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
            parts.append(ESC + '[' + role_code(role) + 'm' + text + RESET)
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
    if len(frame['body']) > rows:
        raise SystemExit('build: frame %s has more rows than %d, at row %d'
                         % (fields['id'], rows, rows + 1))
    ansi = []
    plain = []
    for number, row in enumerate(frame['body'], 1):
        spans, text = split_row(row)
        if len(text) > cols:
            raise SystemExit('build: frame %s row %d is wider than %d columns'
                             % (fields['id'], number, cols))
        ansi.append(ansi_row(spans, cols, light))
        plain.append(text + ' ' * (cols - len(text)))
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


def after_names(frames, after_dir):
    """Returns the before shot names the after set holds, so only those pairs draw an after image."""
    names = set()
    for frame in frames:
        name = frame['fields']['before']
        if name == NONE_BEFORE or name in names:
            continue
        if os.path.exists(os.path.join(after_dir, name + '.png')):
            names.add(name)
    return names


def copy_after(after_dir, name, out_dir, copied):
    """Copies one after shot beside the page, once per distinct name."""
    if name in copied:
        return
    source = os.path.join(after_dir, name + '.png')
    if not os.path.exists(source):
        raise SystemExit('build: no after shot at %s' % source)
    folder = os.path.join(out_dir, AFTER_FOLDER)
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


def read_text(path):
    """Reads a file as UTF-8, or returns None when it is not on disk."""
    if not os.path.exists(path):
        return None
    with open(path, 'r', encoding='utf-8') as handle:
        return handle.read()


def read_bytes(path):
    """Reads a file's bytes, or returns None when it is not on disk."""
    if not os.path.exists(path):
        return None
    with open(path, 'rb') as handle:
        return handle.read()


def png_size(path):
    """Reads a PNG's pixel width and height, or returns None when it is not on disk."""
    if not os.path.exists(path):
        return None
    with open(path, 'rb') as handle:
        header = handle.read(PNG_SIZE_AT + 8)
    if len(header) < PNG_SIZE_AT + 8:
        return None
    return struct.unpack('>II', header[PNG_SIZE_AT:PNG_SIZE_AT + 8])


def check_frames(frames, out_dir, after_dir):
    """Reports every frame whose files on disk differ from what a build would write."""
    stale = 0
    for frame in frames:
        fields = frame['fields']
        stem = '%s-%s' % (fields['id'], fields['name'])
        ansi, plain = frame_rows(frame)
        # frame_rows already refused a size that is not a number, so these two parse.
        want_w = int(fields['cols']) * CELL_WIDTH
        want_h = int(fields['rows']) * CELL_HEIGHT
        found = []
        wanted = (('.ans', '\n'.join(ansi) + '\n'),
                  ('.txt', '\n'.join(plain + [caret_line(fields['caret'])]) + '\n'))
        for suffix, text in wanted:
            path = os.path.join(out_dir, stem + suffix)
            disk = read_text(path)
            if disk is None:
                found.append('%s is not on disk' % os.path.basename(path))
            elif disk != text:
                found.append('%s differs from the frames' % os.path.basename(path))
        png_path = os.path.join(out_dir, stem + '.png')
        size = png_size(png_path)
        if size is None:
            found.append('%s is not on disk' % os.path.basename(png_path))
        elif size != (want_w, want_h):
            found.append('%s is %dx%d, not %dx%d'
                         % (os.path.basename(png_path), size[0], size[1], want_w, want_h))
        if found:
            stale += 1
            print('stale %s %s' % (stem, ' and '.join(found)))
    stale += check_after_copies(frames, out_dir, after_dir)
    print('checked=%d stale=%d' % (len(frames), stale))
    return 1 if stale else 0


def check_after_copies(frames, out_dir, after_dir):
    """Reports every copied after shot that is missing or differs from the after set."""
    stale = 0
    held = after_names(frames, after_dir)
    seen = set()
    for frame in frames:
        name = frame['fields']['before']
        if name not in held or name in seen:
            continue
        seen.add(name)
        disk = read_bytes(os.path.join(out_dir, AFTER_FOLDER, name + '.png'))
        if disk is None:
            stale += 1
            print('stale after/%s.png is not on disk' % name)
        elif disk != read_bytes(os.path.join(after_dir, name + '.png')):
            stale += 1
            print('stale after/%s.png differs from the after set' % name)
    return stale


def page_text(head, frames, after_set):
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
        'figure.orca { flex: 0 0 260px; }',
        'img { max-width: 100%; border: 1px solid #333; }',
        'section { margin-bottom: 40px; }',
        'figcaption { color: #999; font-size: 12px; }',
        '@media (max-width: 1200px) { .row { flex-wrap: wrap; } }',
        '</style>',
        '</head>',
        '<body>',
        '<h1>%s</h1>' % TITLE,
        '<p>Left: the app today, captured at %s. Second: the 020.009 v3 target frame. '
        'Third: the app after the work, its after shot of the same screen. Right: the matching '
        'Orca screen in words, read from '
        'specs/system-skilled-bots/context/orca-main at pin 5c723d9c7a6f, and the Claude Code shape '
        'the frame follows, from research/claude-code-shapes.md. No screenshot of either is '
        'embedded. Each pair shows the same screen at the same size. A pair with no before shot or '
        'no after shot in the set says so in that cell. The before and target sides are drawn by '
        'the same renderer in SF Mono Medium 15 at line height 1, at two pixels to the point.</p>'
        % html.escape(head),
    ]
    for frame in frames:
        fields = frame['fields']
        ident = html.escape(fields['id'])
        name = html.escape(fields['name'])
        before = html.escape(fields['before'])
        note = frame['note']
        if note.startswith(DECLINED_PREFIX):
            section_class = 'pair declined'
            suffix = ' · declined by the operator, kept as a record'
        elif note.startswith(WEIGHED_PREFIX):
            section_class = 'pair weighed'
            suffix = ' · weighed, not proposed'
        elif note.startswith(WAITS_PREFIX):
            section_class = 'pair'
            suffix = ' · not drawn by this unit'
        else:
            section_class = 'pair'
            suffix = ''
        lines.append('<section class="%s" id="%s">' % (section_class, ident))
        lines.append('<h2>%s · %s · %sx%s%s</h2>'
                     % (ident, name, fields['cols'], fields['rows'], suffix))
        lines.append('<p class="note">%s</p>' % html.escape(note))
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
        if fields['before'] in after_set:
            lines.append('<figure><img src="after/%s.png" alt="After (app): %s">'
                         '<figcaption>after (app) · %s</figcaption></figure>'
                         % (before, before, before))
        else:
            lines.append('<figure><p class="none">%s</p>'
                         '<figcaption>after (app) · none</figcaption></figure>' % NO_AFTER)
        words = ('<figure class="orca"><figcaption>Orca · anatomy in words</figcaption>'
                 '<p class="note">%s</p>' % html.escape(frame['orca']))
        if frame['claude']:
            words += ('<figcaption>Claude Code · shape in words</figcaption>'
                      '<p class="note">%s</p>' % html.escape(frame['claude']))
        lines.append(words + '</figure>')
        lines.append('</div>')
        lines.append('</section>')
    lines.append('</body>')
    lines.append('</html>')
    return '\n'.join(lines) + '\n'


def main(argv):
    """Builds every frame and the page, or checks the files on disk, and returns the exit status."""
    parser = argparse.ArgumentParser(
        description='Build the target mockups from the tagged frames beside this script.')
    parser.add_argument('--render', help='path to the capture renderer')
    parser.add_argument('--before-dir', help='folder of before PNGs')
    parser.add_argument('--after-dir', default=AFTER_DIR_DEFAULT,
                        help='folder of after PNGs, the app after set beside this script by default')
    parser.add_argument('--check', action='store_true',
                        help='compare the files on disk with the frames and write nothing')
    args = parser.parse_args(argv)
    out_dir = os.path.dirname(os.path.abspath(__file__))
    after_dir = args.after_dir
    if not os.path.isabs(after_dir):
        after_dir = os.path.join(out_dir, after_dir)
    frames_path = os.path.join(out_dir, FRAME_FILE)
    if not os.path.exists(frames_path):
        raise SystemExit('build: no frame document at %s' % frames_path)
    with open(frames_path, 'r', encoding='utf-8') as handle:
        frames = parse_frames(handle.read())
    if not frames:
        raise SystemExit('build: no frame in %s' % frames_path)
    if args.check:
        return check_frames(frames, out_dir, after_dir)
    if not args.render or not args.before_dir:
        raise SystemExit('build: a build needs --render and --before-dir, or --check')
    head = read_head(args.before_dir)
    held = after_names(frames, after_dir)
    copied = set()
    after_copied = set()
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
        if fields['before'] in held:
            copy_after(after_dir, fields['before'], out_dir, after_copied)
        print('%s ok' % fields['id'])
    write_text(os.path.join(out_dir, PAGE_FILE), page_text(head, frames, held))
    print('frames=%d' % len(frames))
    return 0


if __name__ == '__main__':
    raise SystemExit(main(None))
