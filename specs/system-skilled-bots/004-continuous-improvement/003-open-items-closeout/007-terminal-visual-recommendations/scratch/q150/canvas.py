"""A grid of terminal cells and the look that writes it as SGR at one colour tier.

A cell holds one character, a foreground token, a background token and five weights. A token names
a value of `tokens.py`, so a frame is drawn once and written at truecolor, at 256 colours, at 16
colours, in Mono or in ASCII by the same code, the way the crate's `Look` resolves a role.
"""
import tokens as T

KEEP = object()

# The ASCII stand-ins of `src/style/sheet.rs` glyphs, plus the fold mark of the Q144 3.5 mockup and
# the rounded corners, which take `+` as `--ascii` does today.
ASCII = {
    '●': '!', '◑': '*', '◌': 'o', '✓': '+', '⊘': '-', '✗': 'x', '↻': 'r', '?': '?',
    '❯': '>', '•': '+', '─': '-', '│': '|', '·': '-', '⎿': '\\', '→': '>', '↑': '^', '↓': 'v',
    '━': '=', '▌': '|', '┬': '+', '┯': '+', '◦': '-', '▸': '>', '╭': '+', '╮': '+', '╰': '+',
    '╯': '+', '┴': '+', '├': '+', '┤': '+', '…': '.',
}
FILL_ONLY = set('▀▄▐▗▖▝▘▕▏▁▎')

# The 16-colour word and the weight an ink falls back to, as the sheet's `tiers(...)` and its
# `dim16` and `bold16` weights do. None is the terminal's own foreground.
SIXTEEN = {
    'q': ('33', 'bold'), 'sel_q': ('33', 'bold'), 'pill_q_ink': ('33', 'bold'),
    'work': ('33', ''), 'sel_work': ('33', ''), 'pill_work_ink': ('33', ''),
    'fail': ('31', ''), 'sel_fail': ('31', ''), 'pill_fail_ink': ('31', ''),
    'muted': (None, 'dim'), 'quiet': (None, 'dim'), 'sel_quiet': (None, 'dim'),
    'edge': (None, 'dim'), 'rule': (None, 'dim'), 'scrim': (None, 'dim'),
}


class Cell:
    __slots__ = ('ch', 'fg', 'bg', 'bold', 'dim', 'italic', 'under', 'rev')

    def __init__(self):
        self.ch = ' '
        self.fg = None
        self.bg = None
        self.bold = self.dim = self.italic = self.under = self.rev = False


class Look:
    """One direction on one page at one tier: what a token is and what the frame may draw."""

    def __init__(self, direction, page='dark', tier='rgb', ascii=False, icons=False):
        self.direction = direction
        self.page = page
        self.tier = tier
        self.ascii = ascii
        self.icons = icons and not ascii
        self.values = dict(T.inks(page))
        self.values.update(T.direction_a(page) if direction == 'A' else T.direction_b(page))
        self.values['page'] = T.DARK_PAGE if page == 'dark' else T.LIGHT_PAGE

    @property
    def fills(self):
        """Fills draw at truecolor and at 256 colours, never at 16, in Mono or in ASCII."""
        return self.tier in ('rgb', '256') and not self.ascii

    def sgr(self, cell):
        parts = ['0']
        bold, dim = cell.bold, cell.dim
        fg, bg = cell.fg, cell.bg
        if self.tier in ('16', 'mono'):
            if fg in SIXTEEN:
                word, weight = SIXTEEN[fg]
                if weight == 'bold':
                    bold = True
                elif weight == 'dim' and not bold:
                    dim = True
                fg = word if self.tier == '16' else None
            else:
                fg = None
            bg = None
        for flag, code in ((bold, '1'), (dim, '2'), (cell.italic, '3'), (cell.under, '4'),
                           (cell.rev, '7')):
            if flag:
                parts.append(code)
        if self.tier == '16':
            if fg is not None:
                parts.append(fg)
        elif self.tier in ('rgb', '256'):
            for token, base in ((fg, '38'), (bg if self.fills else None, '48')):
                if token is None:
                    continue
                value = token if isinstance(token, tuple) else self.values[token]
                if self.tier == 'rgb':
                    parts.append('%s;2;%d;%d;%d' % ((base,) + value))
                else:
                    parts.append('%s;5;%d' % (base, T.nearest256(value)))
        return '\x1b[' + ';'.join(parts) + 'm'


class Canvas:
    def __init__(self, look, cols, rows):
        self.look = look
        self.cols = cols
        self.rows = rows
        self.cells = [[Cell() for _ in range(cols)] for _ in range(rows)]
        self.caret = None

    def at(self, x, y):
        if 0 <= x < self.cols and 0 <= y < self.rows:
            return self.cells[y][x]
        return None

    def glyph(self, ch):
        if self.look.ascii:
            if ch in FILL_ONLY:
                return ' '
            return ASCII.get(ch, ch)
        return ch

    def put(self, x, y, text, fg=None, bg=KEEP, bold=False, dim=False, italic=False,
            under=False, rev=False):
        """Writes text from x, one cell per character, and returns the column after it."""
        if self.look.ascii:
            text = text.replace('…', '...')
        for ch in text:
            cell = self.at(x, y)
            if cell is not None:
                cell.ch = self.glyph(ch)
                cell.fg = fg
                if bg is not KEEP:
                    cell.bg = bg
                cell.bold, cell.dim, cell.italic, cell.under, cell.rev = bold, dim, italic, under, rev
            x += 1
        return x

    def right(self, x_end, y, text, **kw):
        """Writes text so its last character sits at x_end, and returns its first column."""
        n = len(text.replace('…', '...')) if self.look.ascii else len(text)
        self.put(x_end - n + 1, y, text, **kw)
        return x_end - n + 1

    def fill(self, x, y, w, h, bg):
        for yy in range(y, y + h):
            for xx in range(x, x + w):
                cell = self.at(xx, yy)
                if cell is not None:
                    cell.ch = ' '
                    cell.fg = None
                    cell.bg = bg
                    cell.bold = cell.dim = cell.italic = cell.under = cell.rev = False

    def band(self, x, y, w, bg):
        """Paints a background across cells without touching their text."""
        for xx in range(x, x + w):
            cell = self.at(xx, y)
            if cell is not None:
                cell.bg = bg

    def recolour(self, x, y, w, h, fg):
        """Turns every glyph of a rectangle to one quiet ink, as a scrim behind a raised card."""
        for yy in range(y, y + h):
            for xx in range(x, x + w):
                cell = self.at(xx, yy)
                if cell is not None and cell.ch != ' ':
                    cell.fg = fg
                    cell.bold = False

    def rule_box(self, x, y, w, h, fg, bg=KEEP, title=None, title_fg=None, title_bold=False,
                 extra=None, right=None, right_fg=None):
        """A thin rounded rule round a rectangle, with an optional title run on its top edge.

        `extra` is a list of (text, fg, bold) runs after the title. `right` is a label on the
        bottom edge, ending two cells from the corner.
        """
        top, bottom = y, y + h - 1
        for xx in range(x + 1, x + w - 1):
            self.put(xx, top, '─', fg=fg, bg=bg)
            self.put(xx, bottom, '─', fg=fg, bg=bg)
        for yy in range(y + 1, y + h - 1):
            self.put(x, yy, '│', fg=fg, bg=bg)
            self.put(x + w - 1, yy, '│', fg=fg, bg=bg)
        self.put(x, top, '╭', fg=fg, bg=bg)
        self.put(x + w - 1, top, '╮', fg=fg, bg=bg)
        self.put(x, bottom, '╰', fg=fg, bg=bg)
        self.put(x + w - 1, bottom, '╯', fg=fg, bg=bg)
        if title:
            cx = self.put(x + 2, top, ' ' + title, fg=title_fg, bg=bg, bold=title_bold)
            for text, tfg, tbold in (extra or []):
                cx = self.put(cx, top, text, fg=tfg, bg=bg, bold=tbold)
            self.put(cx, top, ' ', fg=fg, bg=bg)
        if right:
            self.right(x + w - 3, bottom, ' ' + right + ' ', fg=right_fg, bg=bg)

    def ansi(self):
        out = []
        for row in self.cells:
            line = ''
            last = None
            for cell in row:
                code = self.look.sgr(cell)
                if code != last:
                    line += code
                    last = code
                line += cell.ch
            out.append(line + '\x1b[0m')
        return '\n'.join(out) + '\n'

    def text(self):
        lines = [''.join(c.ch for c in row).rstrip() for row in self.cells]
        caret = self.caret or (0, 0, 0)
        lines.append('cursor %d %d %d' % caret)
        return '\n'.join(lines) + '\n'
