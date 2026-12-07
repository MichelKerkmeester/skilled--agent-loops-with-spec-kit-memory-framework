#!/usr/bin/env python3
"""Render a captured terminal pane to a PNG in JetBrainsMono Nerd Font at a pixel ratio of two.

A capture is saved twice: once with the escape sequences the terminal wrote, and once as plain
text with the caret position appended as its last line. This renderer turns the first file into
a picture and takes the caret from the second, so the picture shows the cursor where the screen
really left it.

The cell is 18 by 40 pixels, which is JetBrainsMono Nerd Font at 15 points on a screen of two
pixels to the point. A glyph advances 18 pixels there and the line is the face's own height.
Every glyph is drawn inside the box of the cells it spans, which keeps a wide glyph from spilling
into its neighbour. A glyph the primary face lacks is looked for in Menlo and then in Apple
Symbols, and is scaled down when it is bigger than its cell. A glyph no font holds stops the run
with its code point named, because a silent blank cell would hide a real drawing fault.

The line and block characters are drawn as geometry rather than as font glyphs, so a rule reaches
the cell edge and joins its neighbour with no gap. Bold text uses the bold face instead of a
second strike, so a stem is as thick as the type designer drew it.
"""

import math
import os
import sys
import tempfile
import unicodedata

try:
    from PIL import Image, ImageDraw, ImageFont
except ImportError as error:
    sys.stderr.write('render_sfmono: PIL is not importable by %s: %s\n' % (sys.executable, error))
    sys.exit(1)


# The faces a glyph is looked for, in order: the four SF Mono faces, then Menlo, then Apple Symbols.
# The primary faces are JetBrainsMono Nerd Font, which holds the icons the screen draws under
# --nerd-font. The Nerd Font ships no italic, so italic text uses JetBrains Mono's own italics and
# a glyph those lack is looked for in the Nerd Font next.
SF_MONO_PATH = os.path.expanduser('~/Library/Fonts/JetBrainsMonoNerdFont-Regular.ttf')
SF_MONO_BOLD_PATH = os.path.expanduser('~/Library/Fonts/JetBrainsMonoNerdFont-Bold.ttf')
SF_MONO_ITALIC_PATH = os.path.expanduser('~/Library/Fonts/JetBrainsMono-Italic.ttf')
SF_MONO_BOLD_ITALIC_PATH = os.path.expanduser('~/Library/Fonts/JetBrainsMono-BoldItalic.ttf')
MENLO_PATH = '/System/Library/Fonts/Menlo.ttc'
FALLBACK_PATH = '/System/Library/Fonts/Apple Symbols.ttf'
# The fixture conversations carry CJK, Hangul and Arabic text that no face above holds, so this
# copy of the renderer looks in Arial Unicode last and draws a glyph no face holds as a notdef box.
WIDE_PATH = '/System/Library/Fonts/Supplemental/Arial Unicode.ttf'
FONT_SIZE = 30

# The whole pixels of one advance at this size. The drawing library reports the rounded up advance.
CELL_WIDTH = 18

# The weights the two SF Mono faces are asked for. The italic face names its weights with the
# style appended, so a load tries the bare name and then the suffixed one.
REGULAR_WEIGHT = 'Medium'
BOLD_WEIGHT = 'Bold'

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

# The Light theme paints no page of its own: it leaves the default colours to a light terminal.
# A picture whose name ends in -light is drawn on that page, the pair the mockups use, so Light's
# darkened inks read the way they do on a light terminal rather than on the dark default.
LIGHT_PAGE_SUFFIX = '-light'
LIGHT_FG = (40, 40, 40)
LIGHT_BG = (250, 250, 250)

# The cell is one font line with no spare pixels, so a glyph sits on the cell top.
TOP_PAD = 0

# A tab advances to the next stop. No capture is expected to hold one, but it must not draw.
TAB_STOP = 8

# The escape byte and the two codes the probe rows use to return to a known pen.
ESC = '\x1b'
BEL = '\x07'
RESET = '\x1b[0m'

# A full block, so a colour probe fills its cell and an exact pixel is always there to check.
BLOCK = '\u2588'

# The underline is a two pixel line this far below the cell top.
UNDERLINE_TOP = 31

# The stroke of a drawn line, and of the heavy one.
LINE_THICK = 2
HEAVY_THICK = 4

# The radius of a rounded corner, which is half the cell width rounded down.
CORNER_RADIUS = 9

# The glyphs the screen draws on the captured screens. They are kept here so a font change shows
# up as a self-test failure rather than as a blank cell in a screenshot.
GLYPHS = (
    '\u2500 \u2502 \u250c \u2510 \u2514 \u00b7 \u2026 \u2191 \u2193 \u2192 \u2190 '
    '\u203a \u276f \u2713 \u2717 \u25cb \u21bb \u2013'
)

# The characters drawn as geometry rather than as a font glyph, so a line reaches the cell edge and
# joins its neighbour with no gap. Bold never changes their thickness.
GEOMETRY = (
    '\u2500\u2502\u250c\u2510\u2514\u2518\u252c\u2534\u251c\u2524'
    '\u2501\u252f'
    '\u256d\u256e\u2570\u256f'
    '\u258c\u2594\u2588'
)

# The straight geometry characters, as the span each band covers. A span names the two ends it runs
# between, and None means the character draws no line on that axis.
STRAIGHT = {
    '\u2500': (('start', 'end'), None),
    '\u2502': (None, ('start', 'end')),
    '\u250c': (('middle', 'end'), ('middle', 'end')),
    '\u2510': (('start', 'middle'), ('middle', 'end')),
    '\u2514': (('middle', 'end'), ('start', 'middle')),
    '\u2518': (('start', 'middle'), ('start', 'middle')),
    '\u252c': (('start', 'end'), ('middle', 'end')),
    '\u2534': (('start', 'end'), ('start', 'middle')),
    '\u251c': (('middle', 'end'), ('start', 'end')),
    '\u2524': (('start', 'middle'), ('start', 'end')),
    '\u2501': (('start', 'end'), None),
}

# One braille frame, which the primary font lacks and the fallback font holds.
BRAILLE = '\u280b'


class RenderError(Exception):
    """A frame that cannot be drawn, with the reason already written for the operator."""


class Pen:
    """The SGR state the next run of text is drawn with."""

    __slots__ = ('fg', 'bg', 'bold', 'dim', 'italic', 'underline', 'reverse')

    def __init__(self):
        """Starts at the default foreground and background with no attribute set."""
        self.fg = None
        self.bg = None
        self.bold = False
        self.dim = False
        self.italic = False
        self.underline = False
        self.reverse = False


class Cell:
    """One drawn column: the text it holds, the pen it was written with and how wide it is."""

    __slots__ = ('text', 'fg', 'bg', 'bold', 'dim', 'italic', 'underline', 'reverse', 'width')

    def __init__(self, text, pen, width):
        """Copies the pen, so a later escape never reaches a cell that is already placed."""
        self.text = text
        self.fg = pen.fg
        self.bg = pen.bg
        self.bold = pen.bold
        self.dim = pen.dim
        self.italic = pen.italic
        self.underline = pen.underline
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


def load_face(path, size, weight):
    """Loads one face of a variable font at a named weight, trying the style suffixed name too."""
    font = ImageFont.truetype(path, size)
    for name in (weight, weight + ' Italic'):
        try:
            font.set_variation_by_name(name)
            return font
        except (OSError, ValueError):
            continue
    return font


class Metrics:
    """The six faces and the cell size every frame is drawn with."""

    def __init__(self):
        """Loads every face and measures one cell from the regular one."""
        self.regular = ImageFont.truetype(SF_MONO_PATH, FONT_SIZE)
        self.bold = ImageFont.truetype(SF_MONO_BOLD_PATH, FONT_SIZE)
        self.italic = ImageFont.truetype(SF_MONO_ITALIC_PATH, FONT_SIZE)
        self.italic_bold = ImageFont.truetype(SF_MONO_BOLD_ITALIC_PATH, FONT_SIZE)
        self.menlo = ImageFont.truetype(MENLO_PATH, FONT_SIZE)
        self.apple = ImageFont.truetype(FALLBACK_PATH, FONT_SIZE)
        self.wide = ImageFont.truetype(WIDE_PATH, FONT_SIZE)
        self.cell_w = CELL_WIDTH
        self.cell_h = sum(self.regular.getmetrics())
        self.notdef = {
            'sf-mono': self.stamp(self.regular, chr(NOTDEF_CODEPOINT)),
            'sf-mono-bold': self.stamp(self.bold, chr(NOTDEF_CODEPOINT)),
            'sf-mono-italic': self.stamp(self.italic, chr(NOTDEF_CODEPOINT)),
            'sf-mono-italic-bold': self.stamp(self.italic_bold, chr(NOTDEF_CODEPOINT)),
            'menlo': self.stamp(self.menlo, chr(NOTDEF_CODEPOINT)),
            'apple-symbols': self.stamp(self.apple, chr(NOTDEF_CODEPOINT)),
            'wide': self.stamp(self.wide, chr(NOTDEF_CODEPOINT)),
        }
        self.missing = {}

    def stamp(self, font, text):
        """Draws one glyph into a fixed canvas, so two renderings compare byte for byte."""
        canvas = Image.new('L', (STAMP_WIDTH, STAMP_HEIGHT), 0)
        ImageDraw.Draw(canvas).text((STAMP_PAD, STAMP_PAD), text, font=font, fill=255)
        return canvas.tobytes()

    def lacks(self, name, font, char):
        """Says whether a face draws a glyph as its notdef box, by comparing the renderings."""
        key = (name, char)
        if key not in self.missing:
            self.missing[key] = self.stamp(font, char) == self.notdef[name]
        return self.missing[key]

    def face(self, bold, italic):
        """Returns the SF Mono face a cell is drawn with and the name it is cached under."""
        if italic:
            if bold:
                return self.italic_bold, 'sf-mono-italic-bold'
            return self.italic, 'sf-mono-italic'
        if bold:
            return self.bold, 'sf-mono-bold'
        return self.regular, 'sf-mono'

    def font_for(self, cell):
        """Picks the font for a cell and says whether it is a fallback one."""
        base = cell.text[0]
        font, name = self.face(cell.bold, cell.italic)
        # A Nerd Font icon is drawn wider than one cell, so it goes through the stamp path that
        # scales it into the cells it spans, the way a terminal fits an icon to its cell.
        icon = 0xE000 <= ord(base) <= 0xF8FF or ord(base) >= 0xF0000
        if not self.lacks(name, font, base):
            return font, icon
        if not self.lacks('sf-mono', self.regular, base):
            return self.regular, True
        if not self.lacks('menlo', self.menlo, base):
            return self.menlo, True
        if not self.lacks('apple-symbols', self.apple, base):
            return self.apple, True
        if not self.lacks('wide', self.wide, base):
            return self.wide, True
        return font, False

    def holder(self, char):
        """Names the font or the geometry set that draws a character."""
        if char in GEOMETRY:
            return 'geometry'
        if not self.lacks('sf-mono', self.regular, char):
            return 'sf-mono'
        if not self.lacks('menlo', self.menlo, char):
            return 'menlo'
        if not self.lacks('apple-symbols', self.apple, char):
            return 'apple-symbols'
        return 'MISSING'


METRICS = None


def load_metrics():
    """Loads the fonts once, so a run that renders many frames measures them once."""
    global METRICS
    if METRICS is None:
        METRICS = Metrics()
    return METRICS


def extended_colour(parts, index):
    """Reads the tail of a 38 or 48 code, either an index or three channels, and says how many
    parts it used."""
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
            pen.italic = False
            pen.underline = False
            pen.reverse = False
        elif code == 1:
            pen.bold = True
        elif code == 2:
            pen.dim = True
        elif code == 3:
            pen.italic = True
        elif code == 4:
            pen.underline = True
        elif code == 7:
            pen.reverse = True
        elif code == 22:
            pen.bold = False
            pen.dim = False
        elif code == 23:
            pen.italic = False
        elif code == 24:
            pen.underline = False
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
    """Writes text as UTF-8, so the synthetic capture round-trips through the same reader."""
    with open(path, 'w', encoding='utf-8') as handle:
        handle.write(text)


def capture_lines(text):
    """Splits a plain text capture into its lines, dropping the caret line the capture appends."""
    lines = text.split('\n')
    while lines and not lines[-1].strip():
        lines.pop()
    if lines and lines[-1].startswith('cursor'):
        lines.pop()
    return lines


def read_caret(ans_path):
    """Reads the caret line the capture appends to the plain text beside the .ans file."""
    txt_path = os.path.splitext(ans_path)[0] + '.txt'
    if not os.path.exists(txt_path):
        sys.stderr.write('render_sfmono: no plain text beside %s, so no caret is drawn\n' % ans_path)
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
    """Turns a cell's pen into the two colours it is drawn with, after dim and reverse."""
    fg = DEFAULT_FG if cell.fg is None else palette(cell.fg)
    bg = DEFAULT_BG if cell.bg is None else palette(cell.bg)
    # A modern terminal draws bold text in its own colour, so bold never brightens a base colour.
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


def band_start(size, thick):
    """Returns the first pixel of a band of the given thickness, centred on the cell axis."""
    return size // 2 - thick // 2


def band_centre(size, thick):
    """Returns the pixel index at the centre of a band of the given thickness."""
    return band_start(size, thick) + thick // 2


def span(edges, first, middle, last):
    """Turns a pair of edge names into the first and last pixel of a band."""
    ends = {'start': first, 'middle': middle, 'end': last}
    return ends[edges[0]], ends[edges[1]]


def draw_arc(draw, centre_x, centre_y, radius, thick, first, last, cell_w, cell_h):
    """Inks the band of an arc one pixel at a time, so its ends meet the half lines exactly."""
    inner = radius - thick / 2.0
    outer = radius + thick / 2.0
    for y in range(cell_h):
        for x in range(cell_w):
            across = x + 0.5 - centre_x
            down = y + 0.5 - centre_y
            distance = math.hypot(across, down)
            if not inner <= distance <= outer:
                continue
            angle = math.degrees(math.atan2(down, across)) % 360.0
            if first <= angle <= last:
                draw.point((x, y), fill=255)


def build_geometry_mask(char, cell_w, cell_h):
    """Draws one geometry character into a mask the size of its cell."""
    mask = Image.new('L', (cell_w, cell_h), 0)
    draw = ImageDraw.Draw(mask)
    thick = HEAVY_THICK if char in '\u2501\u252f' else LINE_THICK
    left = band_start(cell_w, thick)
    top = band_start(cell_h, thick)
    across = left + thick - 1
    down = top + thick - 1
    right = cell_w - 1
    bottom = cell_h - 1
    vertical_centre = left + thick / 2.0
    horizontal_centre = top + thick / 2.0

    straight = STRAIGHT.get(char)
    if straight is not None:
        horizontal, vertical = straight
        if horizontal is not None:
            first, last = span(horizontal, 0, left, right)
            draw.rectangle([first, top, last, down], fill=255)
        if vertical is not None:
            first, last = span(vertical, 0, top, bottom)
            draw.rectangle([left, first, across, last], fill=255)
        return mask

    if char == '\u252f':
        light = band_start(cell_w, LINE_THICK)
        draw.rectangle([0, top, right, down], fill=255)
        draw.rectangle([light, top, light + LINE_THICK - 1, bottom], fill=255)
    elif char == '\u256d':
        draw_arc(draw, vertical_centre + CORNER_RADIUS, horizontal_centre + CORNER_RADIUS,
                 CORNER_RADIUS, thick, 180.0, 270.0, cell_w, cell_h)
        draw.rectangle([right, top, right, down], fill=255)
        draw.rectangle([left, int(horizontal_centre + CORNER_RADIUS), across, bottom], fill=255)
    elif char == '\u256e':
        draw_arc(draw, vertical_centre - CORNER_RADIUS, horizontal_centre + CORNER_RADIUS,
                 CORNER_RADIUS, thick, 270.0, 360.0, cell_w, cell_h)
        draw.rectangle([0, top, 0, down], fill=255)
        draw.rectangle([left, int(horizontal_centre + CORNER_RADIUS), across, bottom], fill=255)
    elif char == '\u2570':
        draw_arc(draw, vertical_centre + CORNER_RADIUS, horizontal_centre - CORNER_RADIUS,
                 CORNER_RADIUS, thick, 90.0, 180.0, cell_w, cell_h)
        draw.rectangle([right, top, right, down], fill=255)
        draw.rectangle([left, 0, across, int(horizontal_centre - CORNER_RADIUS)], fill=255)
    elif char == '\u256f':
        draw_arc(draw, vertical_centre - CORNER_RADIUS, horizontal_centre - CORNER_RADIUS,
                 CORNER_RADIUS, thick, 0.0, 90.0, cell_w, cell_h)
        draw.rectangle([0, top, 0, down], fill=255)
        draw.rectangle([left, 0, across, int(horizontal_centre - CORNER_RADIUS)], fill=255)
    elif char == '\u258c':
        draw.rectangle([0, 0, cell_w // 2 - 1, bottom], fill=255)
    elif char == '\u2594':
        draw.rectangle([0, 0, right, 3], fill=255)
    elif char == '\u2588':
        draw.rectangle([0, 0, right, bottom], fill=255)
    return mask


GEOMETRY_MASKS = {}


def geometry_mask(char, cell_w, cell_h):
    """Returns the mask for one geometry character, built once per cell size."""
    key = (char, cell_w, cell_h)
    if key not in GEOMETRY_MASKS:
        GEOMETRY_MASKS[key] = build_geometry_mask(char, cell_w, cell_h)
    return GEOMETRY_MASKS[key]


def draw_underline(draw, left, top, box_w, colour):
    """Draws the two pixel underline a cell carries."""
    draw.rectangle([left, top + UNDERLINE_TOP, left + box_w - 1, top + UNDERLINE_TOP + 1],
                   fill=colour)


def draw_cell(image, draw, column, row, cell, caret_reverse, metrics):
    """Fills one cell and draws its glyph, kept inside the columns the cell spans."""
    box_w = metrics.cell_w * cell.width
    left = column * metrics.cell_w
    top = row * metrics.cell_h
    fg, bg = resolve(cell, caret_reverse)
    if bg != DEFAULT_BG:
        draw.rectangle([left, top, left + box_w - 1, top + metrics.cell_h - 1], fill=bg)
    if not cell.text.strip():
        if cell.underline:
            draw_underline(draw, left, top, box_w, fg)
        return
    if cell.text in GEOMETRY:
        mask = geometry_mask(cell.text, metrics.cell_w, metrics.cell_h)
        image.paste(Image.new('RGB', mask.size, fg), (left, top), mask)
        return
    font, is_fallback = metrics.font_for(cell)
    if is_fallback:
        stamp = fallback_stamp(cell.text, font, box_w, metrics.cell_h, fg)
        if stamp is not None:
            image.paste(stamp, (left, top), stamp)
    else:
        draw.text((left, top + TOP_PAD), cell.text, font=font, fill=fg)
    if cell.underline:
        draw_underline(draw, left, top, box_w, fg)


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


def use_page(fg, bg):
    """Sets the default colours every later cell resolves to, for one run of the renderer."""
    global DEFAULT_FG, DEFAULT_BG
    DEFAULT_FG = fg
    DEFAULT_BG = bg


def render_file(ans_path, png_path):
    """Renders one captured pane to a PNG and returns the image."""
    folder = os.path.dirname(os.path.abspath(png_path))
    if not os.path.isdir(folder):
        raise RenderError('the output folder does not exist: %s' % folder)
    metrics = load_metrics()
    stem = os.path.splitext(os.path.basename(png_path))[0]
    if stem.endswith(LIGHT_PAGE_SUFFIX):
        use_page(LIGHT_FG, LIGHT_BG)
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
    ('1 bold on 31 stays 31', '\x1b[1;31m', (205, 0, 0)),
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


def build_synthetic(metrics):
    """Builds a synthetic capture holding every SGR kind, the glyph set, a braille frame, two rows
    of a vertical rule, the italic and underline attributes, a rounded corner pair, a half block
    and a caret."""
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

    # Italic must change the face, so the same letter is drawn upright beside it and the two cells
    # are compared.
    italic_row = add([('\x1b[3m', 'a'), ('\x1b[23m', 'a'), (RESET, ' italic then upright')])
    checks.append((italic_row, 0, 'differs', None, italic_row, 1))

    # The underline is a two pixel line at a fixed depth, and 24 must take it away again.
    underline_row = add([('\x1b[4m', ' '), ('\x1b[24m', ' '), (RESET, ' underline then off')])
    checks.append((underline_row, 0, 'underline', DEFAULT_FG))
    checks.append((underline_row, 1, 'at', DEFAULT_BG, 0, UNDERLINE_TOP))

    # A rounded corner pair, each checked at the cell edge its arc joins.
    corner_row = add([('', '\u256d\u256e' + ' rounded corners')])
    checks.append((corner_row, 0, 'at', DEFAULT_FG,
                   metrics.cell_w - 1, band_centre(metrics.cell_h, LINE_THICK)))
    checks.append((corner_row, 1, 'at', DEFAULT_FG,
                   0, band_centre(metrics.cell_h, LINE_THICK)))

    # The left half block fills its left half and leaves the right half at the background.
    block_row = add([('', '\u258c' + ' left half block')])
    checks.append((block_row, 0, 'at', DEFAULT_FG,
                   0, band_centre(metrics.cell_h, LINE_THICK)))
    checks.append((block_row, 0, 'at', DEFAULT_BG,
                   metrics.cell_w - 1, band_centre(metrics.cell_h, LINE_THICK)))

    caret_row = add([('', 'X')])
    checks.append((caret_row, 0, 'bg', DEFAULT_FG))
    checks.append((caret_row, 0, 'fg', DEFAULT_BG))

    ans_lines = [''.join(sgr + text for sgr, text in segments) for segments in rows]
    txt_lines = [''.join(text for _, text in segments) for segments in rows]
    txt_lines.append('cursor 0 %d 1' % caret_row)
    return '\n'.join(ans_lines) + '\n', '\n'.join(txt_lines) + '\n', checks


def verify_checks(image, checks, metrics):
    """Checks one pixel per colour kind, the caret cell, the cell after the braille frame, the
    unbroken vertical rule, an exact pixel, an underline and a change of face. A 'vline' check
    spans the cell at its row and the one below it."""
    pixels = image.load()
    for check in checks:
        row, column, kind, colour = check[0], check[1], check[2], check[3]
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
        elif kind == 'at':
            seen = pixels[left + check[4], top + check[5]]
            if seen != colour:
                raise RenderError(
                    'self-test: row %d column %d: expected %s at %d,%d, saw %s'
                    % (row, column, colour, check[4], check[5], seen))
        elif kind == 'underline':
            for y in (top + UNDERLINE_TOP, top + UNDERLINE_TOP + 1):
                for x in range(left, right):
                    if pixels[x, y] != colour:
                        raise RenderError(
                            'self-test: row %d column %d: expected %s at %d,%d, saw %s'
                            % (row, column, colour, x, y, pixels[x, y]))
        elif kind == 'differs':
            other_left = check[5] * metrics.cell_w
            other_top = check[4] * metrics.cell_h
            same = all(pixels[left + x, top + y] == pixels[other_left + x, other_top + y]
                       for y in range(metrics.cell_h)
                       for x in range(metrics.cell_w))
            if same:
                raise RenderError(
                    'self-test: row %d column %d drew the same pixels as row %d column %d'
                    % (row, column, check[4], check[5]))
        elif kind == 'cell':
            for y in range(top, bottom):
                for x in range(left, right):
                    if pixels[x, y] != colour:
                        raise RenderError(
                            'self-test: row %d column %d: expected %s at %d,%d, saw %s'
                            % (row, column, colour, x, y, pixels[x, y]))
        else:
            raise RenderError('self-test: unknown check kind %r' % kind)


def self_test():
    """Renders the synthetic capture, checks every row and prints the ok line."""
    metrics = load_metrics()
    ans_text, txt_text, checks = build_synthetic(metrics)
    with tempfile.TemporaryDirectory() as folder:
        synthetic_ans = os.path.join(folder, 'synthetic.ans')
        write_text(synthetic_ans, ans_text)
        write_text(os.path.join(folder, 'synthetic.txt'), txt_text)
        synthetic = draw_frame(parse_ansi(ans_text), read_caret(synthetic_ans), metrics)
        verify_checks(synthetic, checks, metrics)
    print('self-test ok')
    return 0


def coverage(folder):
    """Prints the font that holds each non-ASCII character the plain text captures use."""
    if not os.path.isdir(folder):
        raise RenderError('the coverage folder does not exist: %s' % folder)
    metrics = load_metrics()
    seen = {}
    for name in sorted(os.listdir(folder)):
        if not name.endswith('.txt'):
            continue
        for char in ''.join(capture_lines(read_text(os.path.join(folder, name)))):
            if ord(char) > 127 and char not in seen:
                seen[char] = name
    missing = 0
    for char in sorted(seen):
        where = metrics.holder(char)
        if where == 'MISSING':
            missing += 1
        print('U+%04X %s %s' % (ord(char), char, where))
    return 1 if missing else 0


def main(argv):
    """Runs the self-test, the coverage report or one capture and returns the exit status."""
    try:
        if argv == ['--self-test']:
            return self_test()
        if len(argv) == 2 and argv[0] == '--coverage':
            return coverage(argv[1])
        if len(argv) == 2:
            render_file(argv[0], argv[1])
            return 0
        sys.stderr.write('usage: render_sfmono.py <in.ans> <out.png>\n'
                         '       render_sfmono.py --self-test\n'
                         '       render_sfmono.py --coverage <folder>\n')
        return 2
    except RenderError as error:
        sys.stderr.write('render_sfmono: %s\n' % error)
        return 1


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
