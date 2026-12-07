#!/usr/bin/env python3
# ───────────────────────────────────────────────────────────────
# COMPONENT: CHAT MOCKUP SHEETS
# ───────────────────────────────────────────────────────────────

"""
Lays the rendered frames out as the pictures the operator compares.

Writes today-132x30.png and today-80x24.png, one compare sheet per size (today beside the three
directions) and one edge sheet per direction, all beside this script.

Usage: python3 sheets.py   (run after frames.py and render.py)
"""

import os

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FRAMES = os.path.join(HERE, 'frames')
LABEL_FONT = os.path.expanduser('~/Library/Fonts/JetBrainsMonoNerdFont-Bold.ttf')
TITLES = {
    'A': 'Open transcript (Claude Code)',
    'B': 'Blocks and a raised field (Warp)',
    'C': 'Hybrid: open transcript, framed input, status line',
}
EDGES = [
    ('empty', 'empty chat'), ('draft10', 'ten-line draft'), ('tall', 'reply taller than the window'),
    ('failed', 'failed send'), ('ascii', 'ASCII fallback'),
]


def sheet(items, out, cols=2, scale=2):
    """Places each labelled frame on a dark sheet, cols across, and halves it for viewing."""
    font = ImageFont.truetype(LABEL_FONT, 40)
    images = [(label, Image.open(os.path.join(FRAMES, name + '.png'))) for label, name in items]
    w = max(im.width for _, im in images)
    h = max(im.height for _, im in images)
    label_h, gap = 70, 30
    rows = (len(images) + cols - 1) // cols
    canvas = Image.new('RGB', (cols * w + (cols + 1) * gap, rows * (h + label_h) + (rows + 1) * gap),
                       (14, 14, 14))
    draw = ImageDraw.Draw(canvas)
    for k, (label, im) in enumerate(images):
        x = gap + (k % cols) * (w + gap)
        y = gap + (k // cols) * (h + label_h + gap)
        draw.text((x, y), label, font=font, fill=(230, 230, 230))
        canvas.paste(im, (x, y + label_h))
    canvas = canvas.resize((canvas.width // scale, canvas.height // scale), Image.LANCZOS)
    canvas.save(os.path.join(HERE, out))
    print(out)


def main():
    for size in ('132x30', '80x24'):
        Image.open(os.path.join(FRAMES, 'TODAY-main-%s.png' % size)).save(
            os.path.join(HERE, 'today-%s.png' % size))
        items = [('Today', 'TODAY-main-%s' % size)]
        items += [('%s  %s' % (d, t), '%s-main-%s' % (d, size)) for d, t in TITLES.items()]
        sheet(items, 'compare-main-%s.png' % size)
    for d, t in TITLES.items():
        items = [('%s: %s' % (d, label), '%s-%s-132x30' % (d, state)) for state, label in EDGES]
        items.append(('%s: main at 80x24' % d, '%s-main-80x24' % d))
        sheet(items, '%s-edges.png' % d)


if __name__ == '__main__':
    main()
