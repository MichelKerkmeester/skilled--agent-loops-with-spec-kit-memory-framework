#!/usr/bin/env python3
"""Puts the Q150 frames beside Herdr's shipped screenshot and the approved Q148 frames.

Herdr's screenshot is `../q144/reference/R1-herdr-main-screenshot.png`, copied from
`herdr-main/assets/screenshot.png` under Apache-2.0. No Warp image is copied into this pack: the
Warp images are AGPL-3.0 outside `warpui_core` and `warpui`, so they are named in `index.md` for
the operator to open from the clone instead.

Usage: python3 compare.py
"""
import os

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
FRAMES = os.path.join(HERE, 'frames')
OUT = os.path.join(HERE, 'compare')
Q148 = os.path.join(HERE, '..', 'q148', 'mockups')
HERDR = os.path.join(HERE, '..', 'q144', 'reference', 'R1-herdr-main-screenshot.png')

BAR = 64
PAGE = (14, 14, 14)
INK = (230, 230, 230)
QUIET = (150, 150, 150)


def font(size, weight='Bold'):
    f = ImageFont.truetype('/System/Library/Fonts/SFNSMono.ttf', size)
    try:
        f.set_variation_by_name(weight)
    except (OSError, ValueError):
        pass
    return f


def labelled(image, title, note):
    out = Image.new('RGB', (image.width, image.height + BAR), PAGE)
    d = ImageDraw.Draw(out)
    d.text((20, 12), title, font=font(30), fill=INK)
    width = d.textlength(title, font=font(30))
    d.text((40 + width, 16), note, font=font(24, 'Medium'), fill=QUIET)
    out.paste(image, (0, BAR))
    return out


def fit(image, width):
    if image.width == width:
        return image
    height = int(round(image.height * width / float(image.width)))
    return image.resize((width, height), Image.LANCZOS)


def stack(parts, gap=24):
    width = max(p.width for p in parts)
    height = sum(p.height for p in parts) + gap * (len(parts) - 1)
    out = Image.new('RGB', (width, height), PAGE)
    y = 0
    for p in parts:
        out.paste(p, (0, y))
        y += p.height + gap
    return out


def row(parts, gap=24):
    height = max(p.height for p in parts)
    width = sum(p.width for p in parts) + gap * (len(parts) - 1)
    out = Image.new('RGB', (width, height), PAGE)
    x = 0
    for p in parts:
        out.paste(p, (x, 0))
        x += p.width + gap
    return out


def load(path):
    return Image.open(path).convert('RGB')


def main():
    os.makedirs(OUT, exist_ok=True)
    w = 2376
    herdr = labelled(fit(load(HERDR), w), 'Herdr, shipped screenshot',
                     'herdr-main/assets/screenshot.png, Apache-2.0')
    p7 = labelled(load(os.path.join(Q148, 'P7-all-main-132x30.png')), 'Approved today (Q148 P7)',
                  'the baseline both directions build on')
    a1 = labelled(load(os.path.join(FRAMES, 'A1-main-132x30.png')), 'A, calm cards',
                  'cards one step off the page, header pills, key caps')
    b1 = labelled(load(os.path.join(FRAMES, 'B1-main-132x30.png')), 'B, crisp panes',
                  'page panes, accent tab, chrome strips, state words')
    stack([herdr, p7, a1, b1]).save(os.path.join(OUT, 'C1-herdr-baseline-A-B-main-132x30.png'))

    p8 = labelled(load(os.path.join(Q148, 'P8-all-activity-80x24.png')), 'Approved (P8)', '')
    a3 = labelled(load(os.path.join(FRAMES, 'A3-activity-80x24.png')), 'A', 'calm cards')
    b3 = labelled(load(os.path.join(FRAMES, 'B3-activity-80x24.png')), 'B', 'crisp panes')
    row([p8, a3, b3]).save(os.path.join(OUT, 'C2-baseline-A-B-activity-80x24.png'))

    a5 = labelled(load(os.path.join(FRAMES, 'A5-chat-132x30.png')), 'A, Chat', 'exchanges as blocks')
    b5 = labelled(load(os.path.join(FRAMES, 'B5-chat-132x30.png')), 'B, Chat', 'transcript on the page')
    row([a5, b5]).save(os.path.join(OUT, 'C3-A-B-chat-132x30.png'))

    tiers = []
    for d in ('A', 'B'):
        parts = []
        for suffix, title in (('F1-activity-80x24-256', '256 colours'),
                              ('F2-activity-80x24-16', '16 colours'),
                              ('F3-activity-80x24-mono', 'Mono'),
                              ('F4-activity-80x24-ascii', 'ASCII')):
            parts.append(labelled(load(os.path.join(FRAMES, d + suffix + '.png')),
                                  '%s, %s' % (d, title), ''))
        tiers.append(row(parts))
    stack(tiers).save(os.path.join(OUT, 'C4-A-B-fallbacks-80x24.png'))
    for name in sorted(os.listdir(OUT)):
        print(os.path.join(OUT, name))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
