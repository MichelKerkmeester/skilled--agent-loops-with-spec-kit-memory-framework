#!/usr/bin/env python3
"""Draws the Q150 frames with the 020.009 SF Mono renderer, plus three things a modern terminal does.

The renderer is loaded from its own file and used unchanged, with three additions:

1. The half and quarter blocks (U+2580 to U+259F) are drawn as geometry, as Kitty, WezTerm, Ghostty,
   iTerm2 and Alacritty draw them, so a card's half-row edge meets its fill with no gap. The
   renderer already draws U+258C, U+2594 and U+2588 this way.
2. A code point in the private use area (a Nerd Font icon) falls back to JetBrainsMono Nerd Font,
   scaled into its one cell, the way a terminal's symbol map or built-in Nerd Font draws it. Only
   the `-icons` frames hold one. The two rounded pill caps U+E0B6 and U+E0B4 are drawn as geometry.
3. A frame with a `.kitty.json` beside it gets the avatars that file names pasted over their cells
   after the cells are drawn, standing in for Kitty graphics placements. Only `-kitty` frames have one.

Usage: python3 render.py <render_sfmono.py> <frame.ans>...   writes each frame's .png beside it
"""
import importlib.util
import json
import os
import sys

from PIL import Image, ImageDraw, ImageFont

NERD_FONT = os.path.expanduser('~/Library/Fonts/JetBrainsMonoNerdFont-Regular.ttf')
NERD_FONT_BOLD = os.path.expanduser('~/Library/Fonts/JetBrainsMonoNerdFont-Bold.ttf')

# Each block as the box it fills, in halves of the cell: (left, top, right, bottom) of a 2x2 grid,
# or eighths where the name says so.
BLOCKS = {
    '▀': (0, 0, 2, 1),   # upper half
    '▄': (0, 1, 2, 2),   # lower half
    '▐': (1, 0, 2, 2),   # right half
    '▗': (1, 1, 2, 2),   # lower right quadrant
    '▖': (0, 1, 1, 2),   # lower left quadrant
    '▝': (1, 0, 2, 1),   # upper right quadrant
    '▘': (0, 0, 1, 1),   # upper left quadrant
}
EIGHTHS = {
    '▕': ('right', 1),   # right one eighth
    '▏': ('left', 1),    # left one eighth
    '▁': ('bottom', 1),  # lower one eighth
    '▎': ('left', 2),    # left one quarter
}
CAPS = {'': 'left', '': 'right'}


def load(path):
    spec = importlib.util.spec_from_file_location('render_sfmono', path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def extend(r):
    """Adds the blocks and caps to the renderer's geometry and the Nerd Font to its fallbacks."""
    r.GEOMETRY = r.GEOMETRY + ''.join(BLOCKS) + ''.join(EIGHTHS) + ''.join(CAPS)
    original_mask = r.build_geometry_mask

    def build(char, cell_w, cell_h):
        if char in BLOCKS:
            mask = Image.new('L', (cell_w, cell_h), 0)
            l, t, rr, b = BLOCKS[char]
            hw, hh = cell_w / 2.0, cell_h / 2.0
            ImageDraw.Draw(mask).rectangle(
                [int(l * hw), int(t * hh), int(rr * hw) - 1, int(b * hh) - 1], fill=255)
            return mask
        if char in EIGHTHS:
            mask = Image.new('L', (cell_w, cell_h), 0)
            side, n = EIGHTHS[char]
            d = ImageDraw.Draw(mask)
            if side == 'right':
                w = max(1, int(round(cell_w * n / 8.0)))
                d.rectangle([cell_w - w, 0, cell_w - 1, cell_h - 1], fill=255)
            elif side == 'left':
                w = max(1, int(round(cell_w * n / 8.0)))
                d.rectangle([0, 0, w - 1, cell_h - 1], fill=255)
            else:
                h = max(1, int(round(cell_h * n / 8.0)))
                d.rectangle([0, cell_h - h, cell_w - 1, cell_h - 1], fill=255)
            return mask
        if char in CAPS:
            # A half disc the height of the cell, so a pill's end is round.
            scale = 4
            big = Image.new('L', (cell_w * scale, cell_h * scale), 0)
            d = ImageDraw.Draw(big)
            if CAPS[char] == 'left':
                d.ellipse([0, 0, cell_w * 2 * scale - 1, cell_h * scale - 1], fill=255)
            else:
                d.ellipse([-cell_w * scale, 0, cell_w * scale - 1, cell_h * scale - 1], fill=255)
            return big.resize((cell_w, cell_h), Image.LANCZOS)
        return original_mask(char, cell_w, cell_h)

    r.build_geometry_mask = build

    nerd = ImageFont.truetype(NERD_FONT, r.FONT_SIZE - 4)
    nerd_bold = ImageFont.truetype(NERD_FONT_BOLD, r.FONT_SIZE - 4)
    original_font_for = r.Metrics.font_for

    def font_for(self, cell):
        cp = ord(cell.text[0])
        if 0xE000 <= cp <= 0xF8FF or 0xF0000 <= cp <= 0xFFFFD:
            return (nerd_bold if cell.bold else nerd), True
        return original_font_for(self, cell)

    r.Metrics.font_for = font_for


AVATAR_SIZE = 2  # cells across; one row high


def paste_avatars(r, png_path, spec_path):
    """Pastes one round avatar per entry over the cells it names, as a Kitty placement would."""
    spec = json.load(open(spec_path))
    image = Image.open(png_path).convert('RGB')
    cw, ch = r.CELL_WIDTH, 36
    font = ImageFont.truetype('/System/Library/Fonts/SFNSMono.ttf', 22)
    font.set_variation_by_name('Bold')
    for entry in spec['avatars']:
        col, row, letter, colour = entry['col'], entry['row'], entry['letter'], tuple(entry['colour'])
        w, h = cw * AVATAR_SIZE, ch
        scale = 4
        big = Image.new('RGBA', (w * scale, h * scale), (0, 0, 0, 0))
        d = ImageDraw.Draw(big)
        size = h * scale - 6 * scale
        left = (w * scale - size) // 2
        top = 3 * scale
        d.ellipse([left, top, left + size, top + size], fill=colour + (255,))
        big = big.resize((w, h), Image.LANCZOS)
        dd = ImageDraw.Draw(big)
        box = dd.textbbox((0, 0), letter, font=font)
        tw, th = box[2] - box[0], box[3] - box[1]
        dd.text(((w - tw) // 2 - box[0], (h - th) // 2 - box[1]), letter, font=font,
                fill=tuple(entry.get('ink', (20, 20, 20))) + (255,))
        image.paste(big, (col * cw, row * ch), big)
    image.save(png_path)


def main(argv):
    if len(argv) < 2:
        sys.stderr.write(__doc__)
        return 2
    r = load(argv[0])
    extend(r)
    for ans in argv[1:]:
        png = os.path.splitext(ans)[0] + '.png'
        r.use_page((212, 212, 212), (30, 30, 30))
        try:
            r.render_file(ans, png)
        except r.RenderError as error:
            sys.stderr.write('render: %s: %s\n' % (ans, error))
            return 1
        kitty = os.path.splitext(ans)[0] + '.kitty.json'
        if os.path.exists(kitty):
            paste_avatars(r, png, kitty)
        print(png)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
