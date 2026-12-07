#!/usr/bin/env python3
"""The two Q150 directions as tokens, and the contrast check every token must pass.

A token is a truecolor value, the 256-colour index nearest to it and the 16-colour word it falls
back to, or None where the 16-colour tier draws no fill. Every fill is a mix of the page toward the
terminal's own foreground or toward the accent, the way Warp pre-blends its overlays because a
terminal cell holds no alpha, so a fill moves with the page it is measured on.

The check uses the WCAG formula of `src/style/look.rs` (`linear`, `luminance`, `contrast`) and the
floors of its guard `pair_passes`: a fill stands at least 1.05 off the page, a word at least 4.5 on
its fill, a muted word, a state glyph or an accent rule at least 3.

Usage: python3 tokens.py            prints the token and contrast tables as markdown
       python3 tokens.py --check    prints one line per failure and exits 1 when any check fails
"""
import sys

DARK_PAGE = (30, 30, 30)
DARK_FG = (212, 212, 212)
LIGHT_PAGE = (250, 250, 250)
LIGHT_FG = (40, 40, 40)
BLACK = (0, 0, 0)
WHITE = (255, 255, 255)

CUBE = (0, 95, 135, 175, 215, 255)


def mix(a, b, t):
    """The colour a fraction t of the way from a to b, rounded per channel."""
    return tuple(int(round(x + (y - x) * t)) for x, y in zip(a, b))


def hexof(c):
    return '#%02x%02x%02x' % c


def linear(v):
    v = v / 255.0
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def luminance(c):
    return 0.2126 * linear(c[0]) + 0.7152 * linear(c[1]) + 0.0722 * linear(c[2])


def contrast(a, b):
    la, lb = luminance(a), luminance(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)


def xterm(n):
    """The colour of one index of the 256 table above the sixteen named ones."""
    if n >= 232:
        level = 8 + 10 * (n - 232)
        return (level, level, level)
    n -= 16
    return (CUBE[n // 36], CUBE[(n // 6) % 6], CUBE[n % 6])


def nearest256(c):
    """The index of the 256 table nearest to a colour, by distance in RGB."""
    best = None
    for n in range(16, 256):
        x = xterm(n)
        d = sum((p - q) ** 2 for p, q in zip(c, x))
        if best is None or d < best[0]:
            best = (d, n)
    return best[1]


# The accent: the sky family of the tile band (#b3dbf4, Orca, MIT) taken one step deeper so a rule
# in it clears 3 on the page and on a card. The light page takes a deep blue, as LIGHT's accent does.
ACCENT_DARK = (132, 191, 235)
ACCENT_LIGHT = (29, 111, 184)

# The state hues of the sheet. On the page they are the sheet's own; the light inks on a fill are
# the light pairs of 011 (chrome, raised), because #ea580c falls under 3 on a light fill.
HUES_DARK = {'q': (234, 88, 12), 'work': (190, 129, 4), 'fail': (255, 95, 95)}
HUES_LIGHT = {'q': (175, 95, 0), 'work': (135, 95, 0), 'fail': (175, 0, 0)}


def inks(page):
    """The inks both directions share on one page: words, quiet words, hues, accent and tile."""
    if page == 'dark':
        d = {'text': (220, 220, 220), 'bright': (238, 238, 238), 'muted': (168, 168, 168),
             'quiet': (138, 138, 138), 'accent': ACCENT_DARK}
        d.update(HUES_DARK)
    else:
        d = {'text': (28, 28, 28), 'bright': (0, 0, 0), 'muted': (88, 88, 88),
             'quiet': (100, 100, 100), 'accent': ACCENT_LIGHT}
        d.update(HUES_LIGHT)
    # On the selection band the hues take the selection pair of 011 (`src/style/sheet.rs`
    # surfaces.*.selection), which lifts them clear of the band, and a quiet word takes muted.
    if page == 'dark':
        d['sel_q'], d['sel_work'], d['sel_fail'] = (255, 135, 0), (215, 175, 0), (255, 95, 95)
        d['sel_quiet'] = d['muted']
    else:
        d['sel_q'], d['sel_work'], d['sel_fail'] = (135, 95, 0), (95, 95, 0), (135, 0, 0)
        d['sel_quiet'] = (68, 68, 68)
    d['tile_band'] = (179, 219, 244)
    d['tile_ink'] = (0, 0, 0)
    return d


def direction_a(page):
    """Calm cards: every region a card one step off the page, a rule on its edge, padding inside."""
    P, F = (DARK_PAGE, DARK_FG) if page == 'dark' else (LIGHT_PAGE, LIGHT_FG)
    i = inks(page)
    acc = i['accent']
    t = {}
    if page == 'dark':
        t['chrome'] = mix(P, F, 0.05)
        t['card'] = mix(P, F, 0.08)
        t['edge'] = mix(P, F, 0.20)
        t['nested'] = mix(P, F, 0.14)
        t['keycap'] = mix(P, F, 0.17)
        t['sel'] = mix(t['card'], acc, 0.15)
        t['input'] = mix(P, acc, 0.19)
        t['shadow'] = mix(P, BLACK, 0.40)
        t['scrim'] = mix(P, F, 0.36)
        light_end = WHITE
        pill_t = 0.24
        ink_t = 0.45
    else:
        t['chrome'] = mix(P, F, 0.07)
        t['card'] = mix(P, F, 0.04)
        t['edge'] = mix(P, F, 0.22)
        t['nested'] = mix(P, F, 0.10)
        t['keycap'] = mix(P, F, 0.13)
        t['sel'] = mix(t['card'], acc, 0.14)
        t['input'] = mix(P, acc, 0.12)
        t['shadow'] = mix(P, BLACK, 0.12)
        t['scrim'] = mix(P, F, 0.40)
        light_end = BLACK
        pill_t = 0.16
        ink_t = 0.50
    # A pill is a state word on a chip of its own hue. The chip is the chrome mixed toward the hue,
    # the word the hue moved toward the far end until it reads as a word on that chip.
    for key in ('q', 'work', 'fail'):
        t['pill_' + key] = mix(t['chrome'], i[key], pill_t)
        t['pill_%s_ink' % key] = mix(i[key], light_end, ink_t)
    t['pill_a'] = mix(t['chrome'], acc, pill_t + 0.06)
    t['pill_a_ink'] = mix(acc, light_end, 0.55 if page == 'dark' else 0.35)
    return t


def direction_b(page):
    """Crisp panes: the page inside every pane, thin rules, a filled accent tab and chrome strips."""
    P, F = (DARK_PAGE, DARK_FG) if page == 'dark' else (LIGHT_PAGE, LIGHT_FG)
    i = inks(page)
    t = {}
    if page == 'dark':
        t['chrome'] = (48, 48, 48)
        t['chip'] = mix(P, F, 0.16)
        t['rule'] = (88, 88, 88)
        t['sel'] = (58, 58, 58)
        t['tab_ink'] = P
    else:
        t['chrome'] = (218, 218, 218)
        t['chip'] = mix(P, F, 0.14)
        t['rule'] = (180, 180, 180)
        t['sel'] = (208, 208, 208)
        t['tab_ink'] = WHITE
    t['tab'] = i['accent']
    return t


# What is drawn on what: (fill, ink, floor, what it is). A floor of 4.5 is a word, 3 is a muted
# word, a glyph or a rule, 1.05 is a fill against the page.
def checks_a(page):
    i = inks(page)
    t = direction_a(page)
    P = DARK_PAGE if page == 'dark' else LIGHT_PAGE
    rows = []
    for f in ('chrome', 'card', 'nested', 'keycap', 'sel', 'input'):
        rows.append((f, 'page', t[f], P, 1.05, 'fill off the page'))
    for f in ('chrome', 'card', 'sel', 'nested', 'input'):
        rows.append((f, 'text', t[f], i['text'], 4.5, 'word'))
        rows.append((f, 'muted', t[f], i['muted'], 3.0, 'muted word'))
    rows.append(('card', 'quiet', t['card'], i['quiet'], 3.0, 'age, caption'))
    rows.append(('sel', 'sel_quiet', t['sel'], i['sel_quiet'], 3.0, 'age on the band'))
    for h in ('q', 'work', 'fail'):
        rows.append(('card', h, t['card'], i[h], 3.0, 'state glyph'))
        rows.append(('sel', 'sel_' + h, t['sel'], i['sel_' + h], 3.0, 'state glyph on the band'))
    rows.append(('card', 'accent', t['card'], i['accent'], 3.0, 'focused rule, focus mark'))
    rows.append(('card', 'edge', t['card'], t['edge'], 1.2, 'quiet card rule (decorative)'))
    rows.append(('keycap', 'text', t['keycap'], i['text'], 4.5, 'key name'))
    rows.append(('chrome', 'accent', t['chrome'], i['accent'], 3.0, 'accent on the bar'))
    for h in ('q', 'work', 'fail', 'a'):
        rows.append(('pill_' + h, 'pill_%s_ink' % h, t['pill_' + h], t['pill_%s_ink' % h], 4.5,
                     'pill word'))
    rows.append(('tile_band', 'tile_ink', i['tile_band'], i['tile_ink'], 4.5, 'selected tile'))
    rows.append(('page', 'scrim', P, t['scrim'], 1.5, 'text under the answer card (decorative)'))
    return rows


def checks_b(page):
    i = inks(page)
    t = direction_b(page)
    P = DARK_PAGE if page == 'dark' else LIGHT_PAGE
    rows = []
    for f in ('chrome', 'chip', 'sel'):
        rows.append((f, 'page', t[f], P, 1.05, 'fill off the page'))
    for f in ('chrome', 'sel'):
        rows.append((f, 'text', t[f], i['text'], 4.5, 'word'))
        rows.append((f, 'muted', t[f], i['muted'], 3.0, 'muted word'))
        for h in ('q', 'work', 'fail'):
            ink = 'sel_' + h if f == 'sel' else h
            rows.append((f, ink, t[f], i[ink], 3.0, 'state glyph or word'))
    rows.append(('chip', 'muted', t['chip'], i['muted'], 3.0, 'inactive tab'))
    rows.append(('chrome', 'accent', t['chrome'], i['accent'], 3.0, 'key in the status bar'))
    rows.append(('tab', 'tab_ink', t['tab'], t['tab_ink'], 4.5, 'active tab word'))
    rows.append(('page', 'accent', P, i['accent'], 3.0, 'focused rule and title'))
    rows.append(('page', 'rule', P, t['rule'], 1.2, 'quiet rule (decorative)'))
    for h in ('q', 'work', 'fail'):
        rows.append(('page', h, P, i[h], 3.0, 'state word in a title'))
    rows.append(('tile_band', 'tile_ink', i['tile_band'], i['tile_ink'], 4.5, 'selected tile'))
    return rows


def evaluate(rows, tier):
    out = []
    for fill_name, ink_name, fill, ink, floor, what in rows:
        if tier == '256':
            fill_c = xterm(nearest256(fill))
            ink_c = xterm(nearest256(ink))
        else:
            fill_c, ink_c = fill, ink
        ratio = contrast(fill_c, ink_c)
        out.append((fill_name, ink_name, fill_c, ink_c, ratio, floor, what, ratio >= floor))
    return out


def token_table(name, page, toks):
    lines = ['| Token | Truecolor | 256 | 16 colours |', '|---|---|---|---|']
    for k, v in toks.items():
        n = nearest256(v)
        sixteen = 'no fill' if k not in ('tab_ink', 'tab', 'pill_q_ink', 'pill_work_ink',
                                         'pill_fail_ink', 'pill_a_ink', 'rule', 'edge', 'scrim') else '-'
        lines.append('| `%s` | `%s` | %d `%s` | %s |' % (k, hexof(v), n, hexof(xterm(n)), sixteen))
    return '\n'.join(lines)


def main(argv):
    failures = 0
    report = []
    for name, build, checks in (('A, calm cards', direction_a, checks_a),
                                ('B, crisp panes', direction_b, checks_b)):
        for page in ('dark', 'light'):
            report.append('\n#### %s on the %s page (`%s`)\n' %
                          (name, page, hexof(DARK_PAGE if page == 'dark' else LIGHT_PAGE)))
            report.append(token_table(name, page, build(page)))
            report.append('')
            report.append('| Fill | Ink | Truecolor | At 256 | Floor | What |')
            report.append('|---|---|---|---|---|---|')
            rgb = evaluate(checks(page), 'rgb')
            c256 = evaluate(checks(page), '256')
            for a, b in zip(rgb, c256):
                mark_a = '%.2f' % a[4] + ('' if a[7] else ' FAIL')
                mark_b = '%.2f' % b[4] + ('' if b[7] else ' FAIL')
                report.append('| `%s` `%s` | `%s` `%s` | %s | %s | %.2f | %s |' %
                              (a[0], hexof(a[2]), a[1], hexof(a[3]), mark_a, mark_b, a[5], a[6]))
                for row, tier in ((a, 'rgb'), (b, '256')):
                    if not row[7]:
                        failures += 1
                        if argv == ['--check']:
                            print('FAIL %s %s %s on %s: %.2f < %.2f' %
                                  (name, page, row[1], row[0], row[4], row[5]))
    if argv == ['--check']:
        print('checked=%d failures=%d' % (sum(len(c(p)) for c in (checks_a, checks_b)
                                              for p in ('dark', 'light')) * 2, failures))
        return 1 if failures else 0
    print('\n'.join(report))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
