#!/usr/bin/env python3
# ───────────────────────────────────────────────────────────────
# COMPONENT: CHAT MOCKUP RENDERER
# ───────────────────────────────────────────────────────────────

"""
Draws captured or hand-made ANSI cell frames to PNG in JetBrainsMono Nerd Font.

The cell renderer beside this file (render_cells.py, a copy of the SF Mono capture renderer) is
loaded and used unchanged apart from three things:

1. Every face it asks for is JetBrainsMono Nerd Font, Regular or Bold, because the terminal app is
   to open in that font. The installed Nerd Font has no italic, so italic cells use the upright
   face. Menlo and Apple Symbols stay as the fallbacks for a glyph the Nerd Font lacks.
2. The half, quarter and eighth blocks are drawn as geometry, as Kitty, WezTerm, Ghostty, iTerm2
   and Alacritty draw them, so a block edge meets its fill with no gap.
3. The two rounded pill caps U+E0B6 and U+E0B4 are drawn as half discs.

JetBrains Mono advances 0.6 em, so at the renderer's 30 pixel size the cell stays 18 pixels wide
and a frame keeps the same width as the earlier SF Mono pictures.

Usage: python3 render.py <frame.ans>...   writes each frame's .png beside it
"""

import importlib.util
import os
import sys

from PIL import Image, ImageDraw

# ───────────────────────────────────────────────────────────────
# 1. CONFIGURATION
# ───────────────────────────────────────────────────────────────

HERE = os.path.dirname(os.path.abspath(__file__))
CELLS = os.path.join(HERE, 'render_cells.py')
NERD_FONT = os.path.expanduser('~/Library/Fonts/JetBrainsMonoNerdFont-Regular.ttf')
NERD_FONT_BOLD = os.path.expanduser('~/Library/Fonts/JetBrainsMonoNerdFont-Bold.ttf')

# The page every frame is drawn on: the dark terminal the earlier pictures used.
PAGE_FG = (212, 212, 212)
PAGE_BG = (30, 30, 30)

# Each block as the box it fills in halves of the cell: (left, top, right, bottom) of a 2x2 grid.
BLOCKS = {
    '▀': (0, 0, 2, 1),
    '▄': (0, 1, 2, 2),
    '▐': (1, 0, 2, 2),
    '▗': (1, 1, 2, 2),
    '▖': (0, 1, 1, 2),
    '▝': (1, 0, 2, 1),
    '▘': (0, 0, 1, 1),
}
# The thin blocks as the side they hug and how many eighths of the cell they cover.
EIGHTHS = {
    '▕': ('right', 1),
    '▏': ('left', 1),
    '▁': ('bottom', 1),
    '▔': ('top', 1),
    '▎': ('left', 2),
}
CAPS = {'': 'left', '': 'right'}

# ───────────────────────────────────────────────────────────────
# 2. RENDERER SETUP
# ───────────────────────────────────────────────────────────────


def load_cells():
    """Loads the cell renderer from its own file so it stays an unchanged copy."""
    spec = importlib.util.spec_from_file_location('render_cells', CELLS)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def use_nerd_font(r):
    """Points every face the renderer loads at JetBrainsMono Nerd Font."""
    from PIL import ImageFont

    def load_face(_path, size, weight):
        path = NERD_FONT_BOLD if weight.startswith('Bold') else NERD_FONT
        return ImageFont.truetype(path, size)

    r.load_face = load_face


def block_mask(char, cell_w, cell_h):
    """Draws one block or cap as a mask, or returns None for any other character."""
    if char in BLOCKS:
        mask = Image.new('L', (cell_w, cell_h), 0)
        left, top, right, bottom = BLOCKS[char]
        hw, hh = cell_w / 2.0, cell_h / 2.0
        ImageDraw.Draw(mask).rectangle(
            [int(left * hw), int(top * hh), int(right * hw) - 1, int(bottom * hh) - 1], fill=255)
        return mask
    if char in EIGHTHS:
        mask = Image.new('L', (cell_w, cell_h), 0)
        side, n = EIGHTHS[char]
        draw = ImageDraw.Draw(mask)
        w = max(1, int(round(cell_w * n / 8.0)))
        h = max(1, int(round(cell_h * n / 8.0)))
        if side == 'right':
            draw.rectangle([cell_w - w, 0, cell_w - 1, cell_h - 1], fill=255)
        elif side == 'left':
            draw.rectangle([0, 0, w - 1, cell_h - 1], fill=255)
        elif side == 'top':
            draw.rectangle([0, 0, cell_w - 1, h - 1], fill=255)
        else:
            draw.rectangle([0, cell_h - h, cell_w - 1, cell_h - 1], fill=255)
        return mask
    if char in CAPS:
        # Drawn four times larger and scaled down, so the half disc has a smooth edge.
        scale = 4
        big = Image.new('L', (cell_w * scale, cell_h * scale), 0)
        draw = ImageDraw.Draw(big)
        if CAPS[char] == 'left':
            draw.ellipse([0, 0, cell_w * 2 * scale - 1, cell_h * scale - 1], fill=255)
        else:
            draw.ellipse([-cell_w * scale, 0, cell_w * scale - 1, cell_h * scale - 1], fill=255)
        return big.resize((cell_w, cell_h), Image.LANCZOS)
    return None


def add_blocks(r):
    """Adds the blocks and caps to the characters the renderer draws as geometry."""
    r.GEOMETRY = r.GEOMETRY + ''.join(BLOCKS) + ''.join(EIGHTHS) + ''.join(CAPS)
    original = r.build_geometry_mask

    def build(char, cell_w, cell_h):
        mask = block_mask(char, cell_w, cell_h)
        return mask if mask is not None else original(char, cell_w, cell_h)

    r.build_geometry_mask = build

# ───────────────────────────────────────────────────────────────
# 3. ENTRY POINT
# ───────────────────────────────────────────────────────────────


def main(argv):
    if not argv:
        sys.stderr.write(__doc__)
        return 2
    r = load_cells()
    use_nerd_font(r)
    add_blocks(r)
    for ans in argv:
        png = os.path.splitext(ans)[0] + '.png'
        r.use_page(PAGE_FG, PAGE_BG)
        try:
            r.render_file(ans, png)
        except r.RenderError as error:
            sys.stderr.write('render: %s: %s\n' % (ans, error))
            return 1
        print(png)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
