#!/usr/bin/env python3
"""Render a captured terminal pane to a PNG.

A capture is saved twice: once with the escape sequences the terminal wrote, and once as plain
text with the caret position appended as its last line. This renderer turns the first file into
a picture and takes the caret from the second, so the picture shows the cursor where the screen
really left it.

Every glyph is drawn inside the box of the cells it spans, which keeps a wide glyph from spilling
into its neighbour. A glyph the primary font lacks is looked for in the fallback font and scaled
down when it is bigger than its cell. A glyph neither font holds stops the run with its code
point named, because a silent blank cell would hide a real drawing fault.
"""

import math
import os
import sys
import tempfile
import unicodedata

try:
    from PIL import Image, ImageDraw, ImageFont
except ImportError as error:
    sys.stderr.write('render: PIL is not importable by %s: %s\n' % (sys.executable, error))
    sys.exit(1)


# The fonts, in the order a glyph is looked for: the JetBrainsMono Nerd Font faces, then Menlo,
# then Apple Symbols. The Nerd Font holds the icons the screen draws under --nerd-font.
NERD_PATH = os.path.expanduser('~/Library/Fonts/JetBrainsMonoNerdFont-Regular.ttf')
NERD_BOLD_PATH = os.path.expanduser('~/Library/Fonts/JetBrainsMonoNerdFont-Bold.ttf')
MENLO_PATH = '/System/Library/Fonts/Menlo.ttc'
FALLBACK_PATH = '/System/Library/Fonts/Apple Symbols.ttf'
FONT_SIZE = 14

# A code point no real font holds, so its rendering is the empty box a missing glyph draws.
NOTDEF_CODEPOINT = 0xF0000

# The canvas a glyph is stamped into when two renderings are compared, bigger than any glyph a
# cell can hold so a clipped stamp never makes two different glyphs look equal.
STAMP_WIDTH = 64
STAMP_HEIGHT = 40
STAMP_PAD = 4

# The default colours, then the sixteen the terminal names, then the cube and the grey ramp.
DEFAULT_FG = (212, 212, 212)
DEFAULT_BG = (30, 30, 30)
BASE_COLOURS = (
    (0, 0, 0),
    (205, 0, 0),
    (0, 205, 0),
    (205, 205, 0),
    (59, 142, 234),
    (205, 0, 205),
    (0, 205, 205),
    (229, 229, 229),
    (127, 127, 127),
    (255, 0, 0),
    (0, 255, 0),
    (255, 255, 0),
    (92, 92, 255),
    (255, 0, 255),
    (0, 255, 255),
    (255, 255, 255),
)
CUBE_LEVELS = (0, 95, 135, 175, 215, 255)

# The cell is a font line plus two spare pixels, so a glyph sits one pixel below the cell top.
TOP_PAD = 1

# A bold glyph is drawn twice, the second time one pixel across, which thickens its stems.
BOLD_OFFSET = 1

# A tab advances to the next stop. No capture is expected to hold one, but it must not draw.
TAB_STOP = 8

# The escape byte and the two codes the probe rows use to return to a known pen.
ESC = '\x1b'
BEL = '\x07'
RESET = '\x1b[0m'

# A full block, so a colour probe fills its cell and an exact pixel is always there to check.
BLOCK = '\u2588'

# The glyphs the screen draws on the captured screens. They are kept here so a font change shows
# up as a self-test failure rather than as a blank cell in a screenshot.
GLYPHS = (
    '\u2500 \u2502 \u250c \u2510 \u2514 \u00b7 \u2026 \u2191 \u2193 \u2192 \u2190 '
    '\u203a \u276f \u2713 \u2717 \u25cb \u21bb \u2013'
)

# The six box-drawing characters a terminal joins across cell edges, as the half of each axis each
# one draws. A font glyph leaves a gap between rows, so these are drawn as lines instead.
BOX_LINES = {
    '\u2500': ('full', None),
    '\u2502': (None, 'full'),
    '\u250c': ('right', 'lower'),
    '\u2510': ('left', 'lower'),
    '\u2514': ('right', 'upper'),
    '\u2518': ('left', 'upper'),
}

# One braille frame, which the primary font lacks and the fallback font holds.
BRAILLE = '\u280b'


class RenderError(Exception):
    """A frame that cannot be drawn, with the reason already written for the operator."""


class Pen:
    """The SGR state the next run of text is drawn with."""

    __slots__ = ('fg', 'bg', 'bold', 'dim', 'reverse')

    def __init__(self):
        """Starts at the default foreground and background with no attribute set."""
        self.fg = None
        self.bg = None
        self.bold = False
        self.dim = False
        self.reverse = False


class Cell:
    """One drawn column: the text it holds, the pen it was written with and how wide it is."""

    __slots__ = ('text', 'fg', 'bg', 'bold', 'dim', 'reverse', 'width')

    def __init__(self, text, pen, width):
        """Copies the pen, so a later escape never reaches a cell that is already placed."""
        self.text = text
        self.fg = pen.fg
        self.bg = pen.bg
        self.bold = pen.bold
        self.dim = pen.dim
        self.reverse = pen.reverse
        self.width = width


def build_palette():
    """Builds the 256 terminal colours: the sixteen named, the 6x6x6 cube and the grey ramp."""
    colours = list(BASE_COLOURS)
    for red in CUBE_LEVELS:
        for green in CUBE_LEVELS:
            for blue in CUBE_LEVELS:
                colours.append((red, green, blue))
    for step in range(24):
        level = 8 + 10 * step
        colours.append((level, level, level))
    return colours


XTERM = build_palette()


class Metrics:
    """The two fonts and the cell size every frame is drawn with."""

    def __init__(self):
        """Loads both fonts and measures one cell from the primary font."""
        self.font = ImageFont.truetype(NERD_PATH, FONT_SIZE)
        self.bold = ImageFont.truetype(NERD_BOLD_PATH, FONT_SIZE)
        self.menlo = ImageFont.truetype(MENLO_PATH, FONT_SIZE)
        self.fallback = ImageFont.truetype(FALLBACK_PATH, FONT_SIZE)
        self.cell_w = int(math.ceil(self.font.getlength('M')))
        self.cell_h = sum(self.font.getmetrics()) + 2
        self.notdef = {
            'primary': self.stamp(self.font, chr(NOTDEF_CODEPOINT)),
            'bold': self.stamp(self.bold, chr(NOTDEF_CODEPOINT)),
            'menlo': self.stamp(self.menlo, chr(NOTDEF_CODEPOINT)),
            'fallback': self.stamp(self.fallback, chr(NOTDEF_CODEPOINT)),
        }
        self.missing = {}

    def stamp(self, font, text):
        """Draws one glyph into a fixed canvas, so two renderings compare byte for byte."""
        canvas = Image.new('L', (STAMP_WIDTH, STAMP_HEIGHT), 0)
        ImageDraw.Draw(canvas).text((STAMP_PAD, STAMP_PAD), text, font=font, fill=255)
        return canvas.tobytes()

    def lacks(self, name, font, char):
        """Says whether a font draws a glyph as its notdef box, by comparing the renderings."""
        key = (name, char)
        if key not in self.missing:
            self.missing[key] = self.stamp(font, char) == self.notdef[name]
        return self.missing[key]

    def font_for(self, text, bold=False):
        """Picks the font for a cell and says whether it is a fallback one."""
        base = text[0]
        # A Nerd Font icon is drawn wider than one cell, so it goes through the stamp path that
        # scales it into the cells it spans.
        if (0xE000 <= ord(base) <= 0xF8FF or ord(base) >= 0xF0000) and not self.lacks('primary', self.font, base):
            return self.font, True
        if bold and not self.lacks('bold', self.bold, base):
            return self.bold, False
        if not self.lacks('primary', self.font, base):
            return self.font, False
        if not self.lacks('menlo', self.menlo, base):
            return self.menlo, True
        if not self.lacks('fallback', self.fallback, base):
            return self.fallback, True
        raise RenderError('no font holds U+%04X (%r)' % (ord(base), base))


METRICS = None


def load_metrics():
    """Loads the fonts once, so a run that renders many frames measures them once."""
    global METRICS
    if METRICS is None:
        METRICS = Metrics()
    return METRICS


def extended_colour(parts, index):
    """Reads the 5;n or 2;r;g;b tail of a 38 or 48 code and says how many parts it used."""
    if index + 1 >= len(parts):
        return None, 0
    kind = parts[index + 1]
    if kind == '5' and index + 2 < len(parts) and parts[index + 2].isdigit():
        number = int(parts[index + 2])
        if 0 <= number <= 255:
            return ('idx', number), 2
        return None, 2
    if kind == '2' and index + 4 < len(parts):
        channels = parts[index + 2:index + 5]
        if all(channel.isdigit() for channel in channels):
            return ('rgb', tuple(min(255, int(channel)) for channel in channels)), 4
        return None, 4
    return None, 0


def apply_sgr(params, pen):
    """Applies one SGR parameter list to the pen, ignoring every code it does not name."""
    parts = params.split(';') if params else ['0']
    index = 0
    while index < len(parts):
        code = int(parts[index]) if parts[index].isdigit() else 0
        if code == 0:
            pen.fg = None
            pen.bg = None
            pen.bold = False
            pen.dim = False
            pen.reverse = False
        elif code == 1:
            pen.bold = True
        elif code == 2:
            pen.dim = True
        elif code == 7:
            pen.reverse = True
        elif code == 22:
            pen.bold = False
            pen.dim = False
        elif code == 27:
            pen.reverse = False
        elif 30 <= code <= 37:
            pen.fg = ('idx', code - 30)
        elif code == 39:
            pen.fg = None
        elif 40 <= code <= 47:
            pen.bg = ('idx', code - 40)
        elif code == 49:
            pen.bg = None
        elif 90 <= code <= 97:
            pen.fg = ('idx', code - 90 + 8)
        elif 100 <= code <= 107:
            pen.bg = ('idx', code - 100 + 8)
        elif code in (38, 48):
            spec, used = extended_colour(parts, index)
            if spec is not None:
                if code == 38:
                    pen.fg = spec
                else:
                    pen.bg = spec
            index += used
        index += 1


def skip_escape(text, index, pen):
    """Applies an SGR sequence to the pen and returns the index just past any other escape."""
    end = len(text)
    after = index + 1
    if after >= end:
        return end
    kind = text[after]
    if kind == '[':
        scan = after + 1
        while scan < end and not ('\x40' <= text[scan] <= '\x7e'):
            scan += 1
        if scan >= end:
            return end
        if text[scan] == 'm':
            apply_sgr(text[after + 1:scan], pen)
        return scan + 1
    if kind == ']':
        scan = after + 1
        while scan < end:
            if text[scan] == BEL:
                return scan + 1
            if text[scan] == ESC and scan + 1 < end and text[scan + 1] == '\\':
                return scan + 2
            scan += 1
        return end
    if kind in '()#%':
        return min(after + 2, end)
    return after + 1


def last_drawn(row):
    """Finds the cell a combining mark belongs to, stepping over a wide glyph's spare column."""
    for cell in reversed(row):
        if cell is not None:
            return cell
    return None


def parse_ansi(text):
    """Turns captured pane output into rows of cells, one entry per drawn column."""
    rows = []
    row = []
    pen = Pen()
    index = 0
    end = len(text)
    while index < end:
        char = text[index]
        if char == ESC:
            index = skip_escape(text, index, pen)
            continue
        if char == '\n':
            rows.append(row)
            row = []
            index += 1
            continue
        if char == '\r':
            index += 1
            continue
        if char == '\t':
            for _ in range(TAB_STOP - (len(row) % TAB_STOP)):
                row.append(Cell(' ', pen, 1))
            index += 1
            continue
        if unicodedata.combining(char):
            base = last_drawn(row)
            if base is not None:
                base.text += char
                index += 1
                continue
        width = 2 if unicodedata.east_asian_width(char) in ('W', 'F') else 1
        row.append(Cell(char, pen, width))
        if width == 2:
            row.append(None)
        index += 1
    rows.append(row)
    if rows and not rows[-1]:
        rows.pop()
    return rows


def read_text(path):
    """Reads a captured pane as text, replacing any byte that is not valid UTF-8."""
    try:
        with open(path, 'r', encoding='utf-8', errors='replace') as handle:
            return handle.read()
    except OSError as error:
        raise RenderError('cannot read %s: %s' % (path, error))


def write_text(path, text):
    """Writes text as UTF-8, so the self-test sample round-trips through the same reader."""
    with open(path, 'w', encoding='utf-8') as handle:
        handle.write(text)


def read_caret(ans_path):
    """Reads the caret line the capture appends to the plain text beside the .ans file."""
    txt_path = os.path.splitext(ans_path)[0] + '.txt'
    if not os.path.exists(txt_path):
        sys.stderr.write('render: no plain text beside %s, so no caret is drawn\n' % ans_path)
        return None
    for line in reversed(read_text(txt_path).split('\n')):
        line = line.strip()
        if not line:
            continue
        parts = line.split()
        if len(parts) == 4 and parts[0] == 'cursor':
            try:
                return (int(parts[1]), int(parts[2]), int(parts[3]))
            except ValueError:
                return None
        return None
    return None


def palette(spec):
    """Resolves a colour spec to an RGB triple."""
    if spec[0] == 'rgb':
        return spec[1]
    return XTERM[spec[1]]


def resolve(cell, caret_reverse):
    """Turns a cell's pen into the two colours it is drawn with, after bold, dim and reverse."""
    fg = DEFAULT_FG if cell.fg is None else palette(cell.fg)
    bg = DEFAULT_BG if cell.bg is None else palette(cell.bg)
    if cell.bold and cell.fg is not None and cell.fg[0] == 'idx' and cell.fg[1] < 8:
        fg = XTERM[cell.fg[1] + 8]
    if cell.dim:
        fg = tuple((front + back) // 2 for front, back in zip(fg, bg))
    if cell.reverse != caret_reverse:
        fg, bg = bg, fg
    return fg, bg


def fallback_stamp(text, font, box_w, box_h, colour):
    """Draws a fallback glyph into a stamp the size of its cell box, scaled down when it overflows."""
    canvas = Image.new('L', (box_w + 2 * STAMP_PAD, box_h + 2 * STAMP_PAD), 0)
    ImageDraw.Draw(canvas).text((STAMP_PAD, STAMP_PAD + TOP_PAD), text, font=font, fill=255)
    box = canvas.getbbox()
    if box is None:
        return None
    ink = canvas.crop(box)
    left = box[0] - STAMP_PAD
    top = box[1] - STAMP_PAD - TOP_PAD
    width, height = ink.size
    fits = left >= 0 and top >= 0 and left + width <= box_w and top + height <= box_h
    if not fits:
        scale = min(box_w / float(width), box_h / float(height))
        if scale < 1.0:
            width = max(1, int(width * scale))
            height = max(1, int(height * scale))
            ink = ink.resize((width, height), Image.LANCZOS)
        left = (box_w - width) // 2
        top = (box_h - height) // 2
    stamp = Image.new('RGBA', (box_w, box_h), (0, 0, 0, 0))
    stamp.paste(Image.new('RGBA', ink.size, colour + (255,)), (left, top), ink)
    return stamp


def draw_box_lines(draw, left, top, cell_w, cell_h, halves, colour, bold):
    """Draws one box-drawing character as lines that reach the cell edges it joins."""
    horizontal, vertical = halves
    thick = 2 if bold else 1
    mid_x = left + cell_w // 2
    mid_y = top + cell_h // 2
    if horizontal is not None:
        start = left if horizontal in ('full', 'left') else mid_x
        end = left + cell_w - 1 if horizontal in ('full', 'right') else mid_x
        draw.rectangle([start, mid_y, end, mid_y + thick - 1], fill=colour)
    if vertical is not None:
        start = top if vertical in ('full', 'upper') else mid_y
        end = top + cell_h - 1 if vertical in ('full', 'lower') else mid_y
        draw.rectangle([mid_x, start, mid_x + thick - 1, end], fill=colour)


def draw_cell(image, draw, column, row, cell, caret_reverse, metrics):
    """Fills one cell and draws its glyph, kept inside the columns the cell spans."""
    box_w = metrics.cell_w * cell.width
    left = column * metrics.cell_w
    top = row * metrics.cell_h
    fg, bg = resolve(cell, caret_reverse)
    if bg != DEFAULT_BG:
        draw.rectangle([left, top, left + box_w - 1, top + metrics.cell_h - 1], fill=bg)
    if not cell.text.strip():
        return
    halves = BOX_LINES.get(cell.text)
    if halves is not None:
        draw_box_lines(draw, left, top, metrics.cell_w, metrics.cell_h, halves, fg, cell.bold)
        return
    font, is_fallback = metrics.font_for(cell.text, cell.bold)
    if is_fallback:
        stamp = fallback_stamp(cell.text, font, box_w, metrics.cell_h, fg)
        if stamp is not None:
            image.paste(stamp, (left, top), stamp)
            if cell.bold:
                image.paste(stamp, (left + BOLD_OFFSET, top), stamp)
        return
    # A bold cell is drawn in the bold face, so only a regular-face stand-in needs a second strike.
    draw.text((left, top + TOP_PAD), cell.text, font=font, fill=fg)
    if cell.bold and font is not metrics.bold:
        draw.text((left + BOLD_OFFSET, top + TOP_PAD), cell.text, font=font, fill=fg)


def draw_frame(rows, caret, metrics):
    """Draws every row into a new image and returns it."""
    columns = max((len(row) for row in rows), default=0)
    height = len(rows)
    caret_at = None
    if caret is not None and caret[2] == 1:
        caret_at = (caret[0], caret[1])
        columns = max(columns, caret[0] + 1)
        height = max(height, caret[1] + 1)
    image = Image.new(
        'RGB',
        (max(columns, 1) * metrics.cell_w, max(height, 1) * metrics.cell_h),
        DEFAULT_BG,
    )
    draw = ImageDraw.Draw(image)
    if caret_at is not None:
        column, row = caret_at
        if row < len(rows) and column < len(rows[row]):
            while column > 0 and rows[row][column] is None:
                column -= 1
            caret_at = (column, row)
    for row, cells in enumerate(rows):
        for column, cell in enumerate(cells):
            if cell is None:
                continue
            draw_cell(image, draw, column, row, cell, caret_at == (column, row), metrics)
    return image


def render_file(ans_path, png_path):
    """Renders one captured pane to a PNG and returns the image."""
    folder = os.path.dirname(os.path.abspath(png_path))
    if not os.path.isdir(folder):
        raise RenderError('the output folder does not exist: %s' % folder)
    metrics = load_metrics()
    image = draw_frame(parse_ansi(read_text(ans_path)), read_caret(ans_path), metrics)
    try:
        image.save(png_path)
    except OSError as error:
        raise RenderError('cannot write %s: %s' % (png_path, error))
    return image


# One probe per foreground colour kind, with the colour the probe cell must hold.
FG_PROBES = (
    ('default foreground', '', DEFAULT_FG),
    ('30 black', '\x1b[30m', (0, 0, 0)),
    ('31 red', '\x1b[31m', (205, 0, 0)),
    ('32 green', '\x1b[32m', (0, 205, 0)),
    ('33 yellow', '\x1b[33m', (205, 205, 0)),
    ('34 blue', '\x1b[34m', (59, 142, 234)),
    ('35 magenta', '\x1b[35m', (205, 0, 205)),
    ('36 cyan', '\x1b[36m', (0, 205, 205)),
    ('37 white', '\x1b[37m', (229, 229, 229)),
    ('90 bright black', '\x1b[90m', (127, 127, 127)),
    ('91 bright red', '\x1b[91m', (255, 0, 0)),
    ('92 bright green', '\x1b[92m', (0, 255, 0)),
    ('93 bright yellow', '\x1b[93m', (255, 255, 0)),
    ('94 bright blue', '\x1b[94m', (92, 92, 255)),
    ('95 bright magenta', '\x1b[95m', (255, 0, 255)),
    ('96 bright cyan', '\x1b[96m', (0, 255, 255)),
    ('97 bright white', '\x1b[97m', (255, 255, 255)),
    ('1 bold on 31', '\x1b[1;31m', (255, 0, 0)),
    ('2 dim', '\x1b[2m', (121, 121, 121)),
    ('38;5;196', '\x1b[38;5;196m', (255, 0, 0)),
    ('38;5;244', '\x1b[38;5;244m', (128, 128, 128)),
    ('38;2;1;2;3', '\x1b[38;2;1;2;3m', (1, 2, 3)),
)

# One probe per background colour kind, with the colour the cell corner must hold.
BG_PROBES = (
    ('default background', '', DEFAULT_BG),
    ('40 black', '\x1b[40m', (0, 0, 0)),
    ('41 red', '\x1b[41m', (205, 0, 0)),
    ('42 green', '\x1b[42m', (0, 205, 0)),
    ('43 yellow', '\x1b[43m', (205, 205, 0)),
    ('44 blue', '\x1b[44m', (59, 142, 234)),
    ('45 magenta', '\x1b[45m', (205, 0, 205)),
    ('46 cyan', '\x1b[46m', (0, 205, 205)),
    ('47 white', '\x1b[47m', (229, 229, 229)),
    ('100 bright black', '\x1b[100m', (127, 127, 127)),
    ('101 bright red', '\x1b[101m', (255, 0, 0)),
    ('102 bright green', '\x1b[102m', (0, 255, 0)),
    ('103 bright yellow', '\x1b[103m', (255, 255, 0)),
    ('104 bright blue', '\x1b[104m', (92, 92, 255)),
    ('105 bright magenta', '\x1b[105m', (255, 0, 255)),
    ('106 bright cyan', '\x1b[106m', (0, 255, 255)),
    ('107 bright white', '\x1b[107m', (255, 255, 255)),
    ('48;5;21', '\x1b[48;5;21m', (0, 0, 255)),
    ('48;2;4;5;6', '\x1b[48;2;4;5;6m', (4, 5, 6)),
    ('7 reverse', '\x1b[7m', DEFAULT_FG),
)

# One probe per code that cancels an attribute, so a reset that stops working is caught.
RESET_PROBES = (
    ('22 cancels bold', '\x1b[1;31m', '\x1b[22m', BLOCK, 'fg', (205, 0, 0)),
    ('27 cancels reverse', '\x1b[7m', '\x1b[27m', ' ', 'bg', DEFAULT_BG),
    ('39 resets the foreground', '\x1b[31m', '\x1b[39m', BLOCK, 'fg', DEFAULT_FG),
    ('49 resets the background', '\x1b[41m', '\x1b[49m', ' ', 'bg', DEFAULT_BG),
    ('0 resets the foreground', '\x1b[1;31;41m', '\x1b[0m', BLOCK, 'fg', DEFAULT_FG),
    ('0 resets the background', '\x1b[1;31;41m', '\x1b[0m', ' ', 'bg', DEFAULT_BG),
)


def build_synthetic():
    """Builds a synthetic capture holding every SGR kind, the glyph set, a braille frame, two rows
    of a vertical rule and a caret."""
    rows = []
    checks = []

    def add(segments):
        """Adds one row of segments and returns its index."""
        rows.append(segments)
        return len(rows) - 1

    for label, sgr, colour in FG_PROBES:
        checks.append((add([(sgr, BLOCK), (RESET, ' ' + label)]), 0, 'fg', colour))
    for label, sgr, colour in BG_PROBES:
        checks.append((add([(sgr, ' '), (RESET, ' ' + label)]), 0, 'bg', colour))
    for label, first, second, char, kind, colour in RESET_PROBES:
        row = add([(first, char), (second, char), (RESET, ' ' + label)])
        checks.append((row, 1, kind, colour))

    checks.append((add([('', GLYPHS)]), 0, 'ink', None))
    braille_row = add([('', BRAILLE + '  ' + 'braille frame')])
    checks.append((braille_row, 1, 'cell', DEFAULT_BG))
    # Two rows of the same vertical rule, so a gap between them shows as a missing pixel row.
    vline_row = add([('', '\u2502')])
    add([('', '\u2502')])
    checks.append((vline_row, 0, 'vline', DEFAULT_FG))
    caret_row = add([('', 'X')])
    checks.append((caret_row, 0, 'bg', DEFAULT_FG))
    checks.append((caret_row, 0, 'fg', DEFAULT_BG))

    ans_lines = [''.join(sgr + text for sgr, text in segments) for segments in rows]
    txt_lines = [''.join(text for _, text in segments) for segments in rows]
    txt_lines.append('cursor 0 %d 1' % caret_row)
    return '\n'.join(ans_lines) + '\n', '\n'.join(txt_lines) + '\n', checks


def verify_checks(image, checks, metrics):
    """Checks one pixel per colour kind, the caret cell, the cell after the braille frame and the
    unbroken vertical rule. A 'vline' check spans the cell at its row and the one below it."""
    pixels = image.load()
    for row, column, kind, colour in checks:
        left = column * metrics.cell_w
        top = row * metrics.cell_h
        right = left + metrics.cell_w
        bottom = top + metrics.cell_h
        if kind == 'ink':
            if not any(pixels[x, y] != DEFAULT_BG
                       for y in range(top, bottom)
                       for x in range(image.size[0])):
                raise RenderError('self-test: row %d drew no ink' % row)
        elif kind == 'bg':
            seen = pixels[left, top]
            if seen != colour:
                raise RenderError(
                    'self-test: row %d column %d: expected %s at the cell corner, saw %s'
                    % (row, column, colour, seen))
        elif kind == 'fg':
            if not any(pixels[x, y] == colour
                       for y in range(top, bottom)
                       for x in range(left, right)):
                raise RenderError(
                    'self-test: row %d column %d: no pixel of %s' % (row, column, colour))
        elif kind == 'vline':
            for y in range(top, bottom + metrics.cell_h):
                if not any(pixels[x, y] == colour for x in range(left, right)):
                    raise RenderError(
                        'self-test: row %d column %d: no pixel of %s at y %d'
                        % (row, column, colour, y))
        else:
            for y in range(top, bottom):
                for x in range(left, right):
                    if pixels[x, y] != colour:
                        raise RenderError(
                            'self-test: row %d column %d: expected %s at %d,%d, saw %s'
                            % (row, column, colour, x, y, pixels[x, y]))


def self_test():
    """Renders the synthetic and the real sample, checks both and prints the ok line."""
    here = os.path.dirname(os.path.abspath(__file__))
    sample_ans = os.path.join(here, 'selftest', 'sample.ans')
    sample_txt = os.path.join(here, 'selftest', 'sample.txt')
    for path in (sample_ans, sample_txt):
        if not os.path.exists(path):
            raise RenderError('self-test: the real sample is missing: %s' % path)
    metrics = load_metrics()
    ans_text, txt_text, checks = build_synthetic()
    with tempfile.TemporaryDirectory() as folder:
        synthetic_ans = os.path.join(folder, 'synthetic.ans')
        write_text(synthetic_ans, ans_text)
        write_text(os.path.join(folder, 'synthetic.txt'), txt_text)
        synthetic = draw_frame(parse_ansi(ans_text), read_caret(synthetic_ans), metrics)
        verify_checks(synthetic, checks, metrics)
        sample_png = os.path.join(folder, 'sample.png')
        sample = render_file(sample_ans, sample_png)
        if not os.path.exists(sample_png):
            raise RenderError('self-test: the real sample wrote no PNG')
        if len(sample.getcolors(1 << 20)) < 2:
            raise RenderError('self-test: the real sample drew a single colour')
    print('self-test ok')
    return 0


def main(argv):
    """Runs the self-test or renders one capture and returns the exit status."""
    try:
        if argv == ['--self-test']:
            return self_test()
        if len(argv) == 2:
            render_file(argv[0], argv[1])
            return 0
        sys.stderr.write('usage: render.py <in.ans> <out.png>\n       render.py --self-test\n')
        return 2
    except RenderError as error:
        sys.stderr.write('render: %s\n' % error)
        return 1


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
