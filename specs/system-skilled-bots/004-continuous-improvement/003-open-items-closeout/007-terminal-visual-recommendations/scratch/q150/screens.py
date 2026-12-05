"""The Q150 screens in both directions.

Direction A, calm cards: every region is a card one step off the page with its thin rounded rule
on the edge, one cell of padding inside, a header bar with the active tab and the run counts as
pills, key caps in the footer and Chat exchanges as blocks with half-row edges.

Direction B, crisp panes: every pane keeps the page inside its thin rounded rule, panes stand one
cell apart, the tab strip and the status bar are chrome strips, the active tab is a filled accent
chip, state words carry their hue and the bots column marks each bot's state after its name.

Both keep the approved Q148 changes (muted tiles, titled rules with the focused one in the accent,
bold spaced headings, the one-line footer, glyph-only marks, no repeated fact) and the approved
Q144 changes (the compact column from 100 to 131 columns, the fold of the quiet groups).
"""
import fleet as F
from canvas import Canvas

TABS = [('1', 'Activity'), ('2', 'Inbox'), ('3', 'Routines'), ('4', 'Chat')]
TAB_ICON = {'Activity': '', 'Inbox': '', 'Routines': '', 'Chat': ''}
APP_ICON = '\U000f06a9'
CAP_L, CAP_R = '', ''

MAIN_KEYS = [('Enter', 'answer'), ('↑↓', 'select'), ('Alt+1..4', 'tabs'), ('/', 'commands'),
             ('?', 'help'), ('Ctrl+D', 'exit')]
ANSWER_KEYS = [('Enter', 'pick'), ('y', 'approve once'), ('n', 'deny'), ('t', 'type'),
               ('Esc', 'close')]
CHAT_KEYS = [('Enter', 'send'), ('Ctrl+J', 'new line'), ('Esc', 'leave'), ('?', 'every key'),
             ('Ctrl+D', 'exit')]
FRESH = 'read 0s ago'

# The avatar colours of the optional Kitty frame: the tile's sky and five more of its lightness.
AVATAR = [(179, 219, 244), (196, 228, 190), (245, 206, 160), (222, 200, 245), (246, 186, 196),
          (240, 226, 150)]


# ── The Activity list as lines, folded when it outgrows its rows ────────────────────────────


def activity_lines(height, selected='hello'):
    """The list's lines: headings, rows, asks and blanks, folded as Q144 3.5 folds them."""
    def build(fold):
        out = []
        prev_folded = False
        for index, (name, state, rows) in enumerate(F.GROUPS):
            folded = fold and name in F.QUIET_GROUPS
            if index > 0 and not (folded and prev_folded):
                out.append(('blank',))
            out.append(('head', name, len(rows), state, folded))
            if not folded:
                first = True
                for bot, right, ask in rows:
                    sel = first and bot == selected and index == 0
                    out.append(('row', state, bot, right, sel))
                    if ask:
                        out.append(('ask', ask, sel))
                    first = False
            prev_folded = folded
        return out

    lines = build(False)
    if len(lines) > height:
        lines = build(True)
    while len(lines) > height and ('blank',) in lines:
        last = max(i for i, line in enumerate(lines) if line == ('blank',))
        del lines[last]
    return lines[:height]


# ── Shared pieces ──────────────────────────────────────────────────────────────────────────


def fills(cv):
    return cv.look.fills


def keycap(cv, x, y, key, label, pad=True):
    """A key on a cap and its label after it. Without fills the key is bold and the label quiet."""
    if fills(cv):
        text = ' %s ' % key if pad else key
        x = cv.put(x, y, text, fg='text', bg='keycap', bold=True)
        return cv.put(x, y, ' ' + label, fg='muted')
    x = cv.put(x, y, key, fg='text', bold=True)
    return cv.put(x, y, ' ' + label, fg='muted')


def pill(cv, x, y, glyph, word, hue, bg=None):
    """A state word on a chip of its hue, with round caps when Nerd Font icons are on."""
    if not fills(cv):
        x = cv.put(x, y, glyph, fg=hue)
        return cv.put(x, y, ' ' + word, fg=hue)
    fill, ink = 'pill_' + hue, 'pill_%s_ink' % hue
    if cv.look.icons:
        x = cv.put(x, y, CAP_L, fg=fill, bg=bg)
        x = cv.put(x, y, glyph + ' ' + word, fg=ink, bg=fill, bold=True)
        return cv.put(x, y, CAP_R, fg=fill, bg=bg)
    return cv.put(x, y, ' %s %s ' % (glyph, word), fg=ink, bg=fill, bold=True)


def pill_width(cv, glyph, word):
    return len(glyph) + 1 + len(word) + 2


# ── Direction A: calm cards ────────────────────────────────────────────────────────────────


def a_header(cv, active, compact=False):
    """The header bar: the app's name, the tabs with the active one on an accent pill, then the
    run counts as pills at the right end."""
    look = cv.look
    cv.fill(0, 0, cv.cols, 1, 'chrome')
    x = 1
    if look.icons:
        x = cv.put(x, 0, APP_ICON + ' ', fg='accent', bold=True)
    x = cv.put(x, 0, 'bots', fg='bright', bold=True) + 2
    for number, name in TABS:
        label = name if not look.icons else '%s %s' % (TAB_ICON[name], name)
        text = ' %s %s ' % (number, label)
        if name == active:
            if fills(cv):
                if look.icons:
                    x = cv.put(x, 0, CAP_L, fg='pill_a')
                    x = cv.put(x, 0, text.strip(), fg='pill_a_ink', bg='pill_a', bold=True)
                    x = cv.put(x, 0, CAP_R, fg='pill_a')
                else:
                    x = cv.put(x, 0, text, fg='pill_a_ink', bg='pill_a', bold=True)
            else:
                x = cv.put(x, 0, text, bold=True, rev=True)
        else:
            x = cv.put(x, 0, text, fg='muted')
        if name == 'Inbox':
            x = cv.put(x - 1, 0, ' ', fg='muted')
            if fills(cv):
                x = cv.put(x, 0, ' 2 ', fg='pill_q_ink', bg='pill_q', bold=True)
            else:
                x = cv.put(x, 0, '(2)', fg='q', bold=True)
            x += 1
        else:
            x += 1
    # The run counts, moved here from the Activity title so they show on every tab.
    counts = [('●', '3 need you', 'q'), ('◑', '2 working', 'work'), ('✗', '2 failed', 'fail')]
    if compact:
        counts = [(g, w.split(' ')[0], h) for g, w, h in counts]
    width = sum(pill_width(cv, g, w) for g, w, h in counts) + len(counts) - 1
    px = cv.cols - 1 - width
    for glyph, word, hue in counts:
        px = pill(cv, px, 0, glyph, word, hue, bg='chrome') + 1


def a_card(cv, x, y, w, h, title, focused=False, count=None, right=None):
    """A card: its fill, its thin rounded rule and the title on the rule."""
    if fills(cv):
        cv.fill(x, y, w, h, 'card')
    edge = 'accent' if focused else 'edge'
    extra = []
    if count is not None:
        extra = [(' ' + count, 'muted' if not focused else 'accent', False)]
    cv.rule_box(x, y, w, h, edge, title=title, title_fg='accent' if focused else 'bright',
                title_bold=True, extra=extra, right=right, right_fg='quiet')


def a_footer(cv, keys, y, right=None, tight=False):
    x = 1
    for key, label in keys:
        x = keycap(cv, x, y, key, label, pad=not tight) + 2
    if right:
        cv.right(cv.cols - 2, y, right, fg='quiet')


def a_bots(cv, x, y, w, h, selected, kitty=None):
    """The bots column inside its card: tile, name and age, the shown bot on the band."""
    cx = x + 2
    last = x + w - 3
    for i, (tile, name, age) in enumerate(F.BOTS):
        row = y + i
        if row >= y + h:
            break
        sel = name == selected
        if sel and fills(cv):
            cv.band(x + 1, row, w - 2, 'sel')
        if kitty is not None:
            kitty.append({'col': cx, 'row': row, 'letter': tile,
                          'colour': AVATAR[i % len(AVATAR)]})
            cv.put(cx, row, '  ')
        elif sel:
            if fills(cv):
                cv.put(cx - 1, row, ' %s ' % tile, fg='tile_ink', bg='tile_band', bold=True)
            else:
                cv.put(cx, row, tile, bold=True, rev=True)
        else:
            cv.put(cx, row, tile, fg='accent' if cv.look.page == 'light' else 'tile_band')
        cv.put(cx + 3, row, name, fg='bright' if sel else 'text', bold=sel)
        if age:
            cv.right(last, row, age, fg='sel_quiet' if sel else 'quiet')


def a_compact(cv, x, y, w, h, selected):
    """The compact column of Q144 3.4: tile and state glyph, needs you first."""
    for i, (tile, state) in enumerate(F.COMPACT):
        row = y + i
        if row >= y + h:
            break
        sel = i == 0
        if sel and fills(cv):
            cv.band(x + 1, row, w - 2, 'sel')
            cv.put(x + 1, row, ' %s ' % tile, fg='tile_ink', bg='tile_band', bold=True)
        elif sel:
            cv.put(x + 2, row, tile, bold=True, rev=True)
        else:
            cv.put(x + 2, row, tile, fg='accent' if cv.look.page == 'light' else 'tile_band')
        ink = F.INK[state]
        if sel and ink in ('q', 'work', 'fail'):
            ink = 'sel_' + ink
        cv.put(x + 4, row, F.GLYPH[state], fg=ink)


def a_activity(cv, x, y, w, h):
    """The Activity list inside its card. Each row is a mark, a glyph, a name and a value."""
    lines = activity_lines(h)
    right = x + w - 1
    for i, line in enumerate(lines):
        row = y + i
        kind = line[0]
        if kind == 'head':
            _, name, count, state, folded = line
            if folded:
                cx = cv.put(x, row, '▸ ', fg='quiet')
                cx = cv.put(cx, row, name, fg='muted', bold=True)
            else:
                cx = cv.put(x, row, name, fg='bright', bold=True)
            if fills(cv):
                cv.put(cx + 1, row, ' %d ' % count, fg='muted', bg='nested')
            else:
                cv.put(cx + 1, row, str(count), fg='muted')
        elif kind == 'row':
            _, state, bot, value, sel = line
            if sel and fills(cv):
                cv.band(x - 1, row, w + 2, 'sel')
                cv.band(x - 1, row + 1, w + 2, 'sel')
            if sel:
                cv.put(x, row, '❯', fg='accent', bold=True)
            ink = F.INK[state]
            if sel and ink in ('q', 'work', 'fail'):
                ink = 'sel_' + ink
            cv.put(x + 2, row, F.GLYPH[state], fg=ink, bold=state == 'q')
            cv.put(x + 4, row, bot, fg='bright' if sel else 'text', bold=sel)
            cv.right(right, row, value, fg='sel_quiet' if sel else 'quiet')
        elif kind == 'ask':
            cv.put(x + 4, row, line[1], fg='muted')


def a_detail(cv, x, y, w, h):
    """The detail of the selected row: the ask as a nested block with its two keys, then facts."""
    d = F.DETAIL
    if fills(cv):
        cv.fill(x - 1, y, w + 2, 6, 'nested')
    cv.put(x + 1, y + 1, d['ask'], fg='bright', bold=True)
    cv.put(x + 1, y + 2, d['kind'], fg='muted')
    kx = keycap(cv, x + 1, y + 4, 'Enter', 'answer') + 2
    keycap(cv, kx, y + 4, 'Alt+2', 'inbox')
    cv.put(x, y + 7, d['asked'], fg='muted')
    cv.put(x, y + 8, d['by'], fg='muted')
    cx = cv.put(x, y + 10, 'Activity', fg='bright', bold=True)
    if fills(cv):
        cv.put(cx + 1, y + 10, ' 1 ', fg='muted', bg='nested')
    else:
        cv.put(cx + 1, y + 10, '1', fg='muted')
    cv.put(x + 1, y + 11, '✓', fg='quiet')
    cv.put(x + 3, y + 11, d['activity'][0][1], fg='text')


def a_main(look, cols, rows, kitty=None):
    cv = Canvas(look, cols, rows)
    compact = cols < 132
    a_header(cv, 'Activity', compact=cols < 100)
    gap = 1 if rows >= 30 else 0
    pad = 1 if rows >= 30 else 0
    top = 1 + gap
    bottom = rows - 2
    h = bottom - top + 1
    body_y = top + 1 + pad
    body_h = bottom - body_y
    x = 1
    if cols >= 132:
        a_card(cv, x, top, 30, h, 'Bots', count='12')
        a_bots(cv, x, body_y, 30, body_h, 'hello', kitty=kitty)
        x += 31
        list_w = 52
    elif cols >= 100:
        a_card(cv, x, top, 7, h, '12')
        a_compact(cv, x, body_y, 7, body_h, 'hello')
        x += 8
        list_w = (cols - x - 2) // 2
    else:
        list_w = cols - 2
    a_card(cv, x, top, list_w, h, 'Activity', focused=True,
           right=FRESH if cols < 100 else None)
    a_activity(cv, x + 2, body_y, list_w - 4, body_h)
    x += list_w + 1
    if cols >= 100:
        dw = cols - 1 - x
        a_card(cv, x, top, dw, h, F.DETAIL['title'])
        a_detail(cv, x + 2, body_y, dw - 4, body_h)
    a_footer(cv, MAIN_KEYS, rows - 1, right=FRESH if cols >= 100 else None, tight=cols < 100)
    return cv


def a_activity_only(look, cols, rows):
    return a_main(look, cols, rows)


def a_inbox_answer(look, cols, rows):
    """The Inbox tab with the answer card docked over the lower main area, the rest under a scrim."""
    cv = Canvas(look, cols, rows)
    a_header(cv, 'Inbox')
    top, bottom = 2, rows - 2
    h = bottom - top + 1
    body_y = top + 2
    a_card(cv, 1, top, 30, h, 'Bots', count='12')
    a_bots(cv, 1, body_y, 30, bottom - body_y, 'hello')
    lx, lw = 32, 52
    a_card(cv, lx, top, lw, h, 'Inbox')
    y = body_y
    for gi, (name, items) in enumerate(F.INBOX):
        if gi:
            y += 1
        cx = cv.put(lx + 2, y, name, fg='bright', bold=True)
        if fills(cv):
            cv.put(cx + 1, y, ' %d ' % len(items), fg='muted', bg='nested')
        y += 1
        for state, ask, age, bot in items:
            sel = False
            if state:
                cv.put(lx + 4, y, '●', fg='sel_q' if sel else 'q', bold=True)
            cv.put(lx + 6, y, ask, fg='bright' if sel else 'text', bold=sel)
            cv.right(lx + lw - 3, y, age, fg='sel_quiet' if sel else 'quiet')
            cv.put(lx + 6, y + 1, bot, fg='muted')
            y += 2
    for i, line in enumerate(F.wrap(F.INBOX_NOTE, lw - 10)):
        cv.put(lx + 6, y + 1 + i, line, fg='quiet')
    dx = lx + lw + 1
    dw = cols - 1 - dx
    a_card(cv, dx, top, dw, h, 'hello')
    cv.put(dx + 2, body_y, 'Ship the release?', fg='bright', bold=True)
    cv.put(dx + 2, body_y + 1, 'Wants your approval', fg='muted')
    cv.put(dx + 2, body_y + 3, 'asked 9d ago · 25 Nov 22:12', fg='muted')
    cv.put(dx + 2, body_y + 4, 'by ada', fg='muted')
    # The scrim: the cards behind the answer keep their fills and lose their ink.
    cv.recolour(1, top, cols - 2, h, 'scrim')
    # The answer card, docked to the foot of the main area, with a half-row shadow above it.
    ax, aw = lx, cols - 1 - lx
    ay, ah = rows - 14, 13
    if fills(cv):
        cv.put(ax, ay - 1, '▄' * aw, fg='shadow')
        cv.fill(ax, ay, aw, ah, 'card')
    cv.rule_box(ax, ay, aw, ah, 'accent', title='Answer', title_fg='accent', title_bold=True,
                extra=[(' · hello', 'muted', False)])
    a = F.ANSWER
    iy = ay + 2
    px = pill(cv, ax + 3, iy, '●', a['kind'].lower(), 'q', bg='card')
    cv.put(px + 2, iy, 'asked 9d ago', fg='muted')
    cv.put(ax + 3, iy + 2, a['ask'], fg='bright', bold=True)
    for i, option in enumerate(a['options']):
        oy = iy + 4 + i
        sel = i == 0
        if sel and fills(cv):
            cv.band(ax + 1, oy, aw - 2, 'sel')
        if sel:
            cv.put(ax + 3, oy, '❯', fg='accent', bold=True)
        if fills(cv):
            cv.put(ax + 5, oy, ' %d ' % (i + 1), fg='text', bg='keycap', bold=True)
        else:
            cv.put(ax + 5, oy, '%d.' % (i + 1), fg='text', bold=True)
        cv.put(ax + 9, oy, option, fg='bright' if sel else 'text', bold=sel)
    cv.right(ax + aw - 3, iy + 8, 'status ready', fg='quiet')
    a_footer(cv, ANSWER_KEYS, rows - 1, right=FRESH)
    return cv


def a_chat(look, cols, rows):
    """Chat with a conversation: each exchange a block with half-row edges, the operator's line on
    the accent-tinted input fill, and the composer as a raised field at the foot."""
    cv = Canvas(look, cols, rows)
    a_header(cv, 'Chat')
    top, bottom = 2, rows - 2
    h = bottom - top + 1
    a_card(cv, 1, top, 30, h, 'Bots', count='12')
    a_bots(cv, 1, top + 2, 30, bottom - top - 2, 'archive')
    cx, cw = 32, cols - 33
    a_card(cv, cx, top, cw, h, F.CHAT_TITLE, focused=True, count=F.CHAT_COUNT)
    ix, iw = cx + 2, cw - 4
    # The composer: one input row between two half rows, on the input fill.
    fy = bottom - 2
    if fills(cv):
        cv.put(cx + 1, fy - 1, '▄' * (cw - 2), fg='input', bg='card')
        cv.fill(cx + 1, fy, cw - 2, 1, 'input')
        cv.put(cx + 1, fy + 1, '▀' * (cw - 2), fg='input', bg='card')
    cv.put(ix, fy, '❯', fg='accent', bold=True)
    cv.put(ix + 2, fy, 'Message archive', fg='muted')
    keycap(cv, ix + iw - 11, fy, 'Enter', 'send')
    if not fills(cv):
        cv.put(cx + 1, fy - 1, '─' * (cw - 2), fg='edge')
    cv.caret = (ix + 2, fy, 1)
    # The blocks, laid from the composer upward.
    blocks = []
    for ex in F.CHAT:
        lines = [('you', ex['you'], ex['you_meta'])]
        kind, word, text = ex['reply']
        if kind == 'text':
            body = F.wrap(text, iw - 4 - 20)
            for j, part in enumerate(body):
                lines.append(('reply', part, ex['meta'] if j == 0 else None, j == 0))
        else:
            lines.append(('state', kind, word, text, ex['meta']))
        blocks.append(lines)
    y = fy - 3
    for lines in reversed(blocks):
        height = len(lines) + 2
        by = y - height + 1
        if by < top + 1:
            break
        if fills(cv):
            cv.put(cx + 1, by, '▄' * (cw - 2), fg='nested', bg='card')
            cv.fill(cx + 1, by + 1, cw - 2, len(lines), 'nested')
            cv.put(cx + 1, by + len(lines) + 1, '▀' * (cw - 2), fg='nested', bg='card')
        for k, line in enumerate(lines):
            ly = by + 1 + k
            if line[0] == 'you':
                if fills(cv):
                    cv.band(cx + 1, ly, cw - 2, 'input')
                cv.put(ix, ly, '❯', fg='accent', bold=True)
                cv.put(ix + 2, ly, line[1], fg='bright', bold=True)
                cv.right(ix + iw - 1, ly, line[2].replace('ada → archive', 'ada'), fg='muted')
            elif line[0] == 'reply':
                if line[3]:
                    cv.put(ix, ly, '•', fg='muted')
                cv.put(ix + 2, ly, line[1], fg='text')
                if line[2]:
                    cv.right(ix + iw - 1, ly, line[2], fg='quiet')
            else:
                _, kind, word, text, meta = line
                glyph = '✗' if kind == 'fail' else '●'
                px = pill(cv, ix, ly, glyph, word, kind, bg='nested')
                cv.put(px + 1, ly, text, fg='text')
                cv.right(ix + iw - 1, ly, meta, fg='quiet')
        y = by - 1
    if y >= top + 1:
        cv.put(ix, top + 1, F.CHAT_EARLIER, fg='quiet')
    a_footer(cv, CHAT_KEYS, rows - 1, right=FRESH)
    return cv


# ── Direction B: crisp panes ───────────────────────────────────────────────────────────────


def b_strip(cv, active, right=FRESH):
    """The tab strip: the app's name, each tab a chip and the active one filled in the accent."""
    look = cv.look
    if fills(cv):
        cv.fill(0, 0, cv.cols, 1, 'chrome')
    x = 1
    if look.icons:
        x = cv.put(x, 0, APP_ICON + ' ', fg='accent', bold=True)
    x = cv.put(x, 0, 'bots', fg='bright', bold=True) + 2
    for number, name in TABS:
        label = name if not look.icons else '%s %s' % (TAB_ICON[name], name)
        text = ' %s %s ' % (number, label)
        if name == active:
            if fills(cv):
                x = cv.put(x, 0, text, fg='tab_ink', bg='tab', bold=True)
            else:
                x = cv.put(x, 0, text, bold=True, rev=True)
        else:
            x = cv.put(x, 0, text, fg='muted', bg='chip' if fills(cv) else None)
        if name == 'Inbox':
            on_tab = name == active
            x = cv.put(x, 0, '(2) ', fg='tab_ink' if (on_tab and fills(cv)) else 'q',
                       bg=('tab' if on_tab else 'chip') if fills(cv) else None, bold=True)
        x += 1
    if right:
        cv.right(cv.cols - 2, 0, right, fg='muted')


def b_bar(cv, keys, y):
    """The status bar: each key in the accent, bold, its label quiet, on a chrome strip."""
    if fills(cv):
        cv.fill(0, y, cv.cols, 1, 'chrome')
    x = 1
    for key, label in keys:
        x = cv.put(x, y, key, fg='accent', bold=True)
        x = cv.put(x, y, ' ' + label, fg='muted') + 3


def b_pane(cv, x, y, w, h, title, focused=False, extra=None):
    edge = 'accent' if focused else 'rule'
    cv.rule_box(x, y, w, h, edge, title=title, title_fg='accent' if focused else 'muted',
                title_bold=focused, extra=extra)


def b_bots(cv, x, y, w, h, selected):
    cx = x + 2
    last = x + w - 3
    for i, (tile, name, age) in enumerate(F.BOTS):
        row = y + i
        if row >= y + h:
            break
        sel = name == selected
        if sel and fills(cv):
            cv.band(x + 1, row, w - 2, 'sel')
        if sel:
            if fills(cv):
                cv.put(cx - 1, row, ' %s ' % tile, fg='tile_ink', bg='tile_band', bold=True)
            else:
                cv.put(cx, row, tile, bold=True, rev=True)
        else:
            cv.put(cx, row, tile, fg='quiet')
        nx = cv.put(cx + 3, row, name, fg='bright' if sel else 'muted', bold=sel)
        state = F.LEAD[name]
        if state in ('q', 'work', 'fail'):
            cv.put(nx + 1, row, F.GLYPH[state], fg=('sel_' + state) if sel else state)
        if age:
            cv.right(last, row, age, fg='sel_quiet' if sel else 'quiet')


def b_compact(cv, x, y, w, h):
    for i, (tile, state) in enumerate(F.COMPACT):
        row = y + i
        if row >= y + h:
            break
        sel = i == 0
        if sel and fills(cv):
            cv.band(x + 1, row, w - 2, 'sel')
            cv.put(x + 1, row, ' %s ' % tile, fg='tile_ink', bg='tile_band', bold=True)
        elif sel:
            cv.put(x + 2, row, tile, bold=True, rev=True)
        else:
            cv.put(x + 2, row, tile, fg='quiet')
        ink = F.INK[state]
        if sel and ink in ('q', 'work', 'fail'):
            ink = 'sel_' + ink
        cv.put(x + 4, row, F.GLYPH[state], fg=ink)


def b_activity(cv, x, y, w, h):
    lines = activity_lines(h)
    right = x + w - 1
    for i, line in enumerate(lines):
        row = y + i
        kind = line[0]
        if kind == 'head':
            _, name, count, state, folded = line
            if folded:
                cx = cv.put(x, row, '▸ ', fg='quiet')
                cx = cv.put(cx, row, name, fg='muted', bold=True)
            else:
                cx = cv.put(x, row, name, fg='bright', bold=True)
            cv.put(cx + 1, row, str(count), fg='quiet')
        elif kind == 'row':
            _, state, bot, value, sel = line
            if sel and fills(cv):
                cv.band(x - 1, row, w + 2, 'sel')
                cv.band(x - 1, row + 1, w + 2, 'sel')
            if sel:
                cv.put(x, row, '❯', fg='accent', bold=True)
            ink = F.INK[state]
            if sel and ink in ('q', 'work', 'fail'):
                ink = 'sel_' + ink
            cv.put(x + 2, row, F.GLYPH[state], fg=ink, bold=state == 'q')
            cv.put(x + 4, row, bot, fg='bright' if sel else 'text', bold=sel)
            cv.right(right, row, value, fg='sel_quiet' if sel else 'quiet')
        elif kind == 'ask':
            cv.put(x + 4, row, line[1], fg='muted')


SUMMARY = [(' · ', 'rule', False), ('3 need you', 'q', True), (' · ', 'rule', False),
           ('2 working', 'work', False), (' · ', 'rule', False), ('2 failed', 'fail', False)]


def b_main(look, cols, rows):
    cv = Canvas(look, cols, rows)
    b_strip(cv, 'Activity')
    top, bottom = 1, rows - 2
    h = bottom - top + 1
    body_y, body_h = top + 1, h - 2
    x = 1
    if cols >= 132:
        b_pane(cv, x, top, 30, h, 'Bots 12')
        b_bots(cv, x, body_y, 30, body_h, 'hello')
        x += 31
        list_w = 52
    elif cols >= 100:
        b_pane(cv, x, top, 7, h, '12')
        b_compact(cv, x, body_y, 7, body_h)
        x += 8
        list_w = (cols - x - 2) // 2
    else:
        list_w = cols - 2
    extra = SUMMARY if cols >= 80 else None
    b_pane(cv, x, top, list_w, h, 'Activity', focused=True, extra=extra)
    b_activity(cv, x + 2, body_y, list_w - 4, body_h)
    x += list_w + 1
    if cols >= 100:
        dw = cols - 1 - x
        b_pane(cv, x, top, dw, h, 'hello')
        d = F.DETAIL
        dx = x + 2
        if fills(cv):
            cv.fill(x + 1, body_y, dw - 2, 4, 'chrome')
        cv.put(dx, body_y + 1, d['ask'], fg='bright', bold=True)
        cv.put(dx, body_y + 2, d['kind'] + ' · Alt+2 → inbox', fg='muted')
        cv.put(dx, body_y + 5, d['asked'], fg='muted')
        cv.put(dx, body_y + 6, d['by'], fg='muted')
        cx = cv.put(dx, body_y + 8, 'Activity', fg='bright', bold=True)
        cv.put(cx + 1, body_y + 8, '1', fg='quiet')
        cv.put(dx + 1, body_y + 9, '✓', fg='quiet')
        cv.put(dx + 3, body_y + 9, d['activity'][0][1], fg='text')
    b_bar(cv, MAIN_KEYS, rows - 1)
    return cv


def b_inbox_answer(look, cols, rows):
    cv = Canvas(look, cols, rows)
    b_strip(cv, 'Inbox')
    top, bottom = 1, rows - 2
    h = bottom - top + 1
    body_y = top + 1
    b_pane(cv, 1, top, 30, h, 'Bots 12')
    b_bots(cv, 1, body_y, 30, h - 2, 'hello')
    lx, lw = 32, 52
    b_pane(cv, lx, top, lw, h, 'Inbox', extra=[(' · ', 'rule', False), ('2 need you', 'q', False),
                                                (' · ', 'rule', False), ('1 expired', 'muted', False)])
    y = body_y
    for gi, (name, items) in enumerate(F.INBOX):
        if gi:
            y += 1
        cx = cv.put(lx + 2, y, name, fg='bright', bold=True)
        cv.put(cx + 1, y, str(len(items)), fg='quiet')
        y += 1
        for state, ask, age, bot in items:
            sel = False
            if state:
                cv.put(lx + 4, y, '●', fg='sel_q' if sel else 'q', bold=True)
            cv.put(lx + 6, y, ask, fg='bright' if sel else 'text', bold=sel)
            cv.right(lx + lw - 3, y, age, fg='sel_quiet' if sel else 'quiet')
            cv.put(lx + 6, y + 1, bot, fg='muted')
            y += 2
    for i, line in enumerate(F.wrap(F.INBOX_NOTE, lw - 10)):
        cv.put(lx + 6, y + 1 + i, line, fg='quiet')
    dx = lx + lw + 1
    dw = cols - 1 - dx
    b_pane(cv, dx, top, dw, h, 'hello')
    cv.put(dx + 2, body_y, 'Ship the release?', fg='bright', bold=True)
    cv.put(dx + 2, body_y + 1, 'Wants your approval', fg='muted')
    cv.put(dx + 2, body_y + 3, 'asked 9d ago · 25 Nov 22:12', fg='muted')
    cv.put(dx + 2, body_y + 4, 'by ada', fg='muted')
    # The answer panel docks over the foot of the main area on the chrome fill, as Herdr's
    # floating panels stand on its panel background.
    ax, aw = lx, cols - 1 - lx
    ay, ah = rows - 13, 12
    if fills(cv):
        cv.fill(ax, ay, aw, ah, 'chrome')
    else:
        cv.fill(ax, ay, aw, ah, None)
    a = F.ANSWER
    cv.rule_box(ax, ay, aw, ah, 'accent', title=a['kind'], title_fg='accent', title_bold=True,
                extra=[(' · ' + a['who'], 'muted', False)])
    cv.put(ax + 3, ay + 2, a['ask'], fg='bright', bold=True)
    for i, option in enumerate(a['options']):
        oy = ay + 4 + i
        sel = i == 0
        if sel and fills(cv):
            cv.band(ax + 1, oy, aw - 2, 'sel')
        if sel:
            cv.put(ax + 3, oy, '❯', fg='accent', bold=True)
        cv.put(ax + 5, oy, '%d.' % (i + 1), fg='muted')
        cv.put(ax + 8, oy, option, fg='bright' if sel else 'text', bold=sel)
    cv.right(ax + aw - 3, ay + ah - 2, 'status ready', fg='quiet')
    b_bar(cv, ANSWER_KEYS, rows - 1)
    return cv


def b_chat(look, cols, rows):
    cv = Canvas(look, cols, rows)
    b_strip(cv, 'Chat')
    top, bottom = 1, rows - 2
    h = bottom - top + 1
    b_pane(cv, 1, top, 30, h, 'Bots 12')
    b_bots(cv, 1, top + 1, 30, h - 2, 'archive')
    cx, cw = 32, cols - 33
    b_pane(cv, cx, top, cw, h, F.CHAT_TITLE, focused=True,
           extra=[(' · ' + F.CHAT_COUNT, 'muted', False)])
    ix, iw = cx + 2, cw - 4
    # The composer between two quiet rules, the lower one carrying the bot's name.
    fy = bottom - 2
    cv.put(cx + 1, fy - 1, '─' * (cw - 2), fg='rule')
    cv.put(cx + 1, fy + 1, '─' * (cw - 2), fg='rule')
    cv.put(ix, fy, '❯', fg='accent', bold=True)
    cv.put(ix + 2, fy, 'Message archive', fg='muted')
    cv.caret = (ix + 2, fy, 1)
    lines = [('earlier', F.CHAT_EARLIER)]
    for ex in F.CHAT:
        lines.append(('blank',))
        lines.append(('you', ex['you']))
        lines.append(('meta', ex['you_meta']))
        lines.append(('blank',))
        kind, word, text = ex['reply']
        if kind == 'text':
            for j, part in enumerate(F.wrap(text, iw - 2)):
                lines.append(('reply', part, j == 0))
        else:
            lines.append(('state', kind, word, text))
        lines.append(('meta', ex['meta']))
    avail = fy - 1 - (top + 1)
    lines = lines[-avail:]
    y = fy - 1 - len(lines)
    for line in lines:
        kind = line[0]
        if kind == 'earlier':
            cv.put(ix, y, line[1], fg='quiet')
        elif kind == 'you':
            cv.put(ix, y, '❯', fg='accent', bold=True)
            cv.put(ix + 2, y, line[1], fg='bright', bold=True)
        elif kind == 'meta':
            cv.put(ix + 2, y, line[1], fg='quiet')
        elif kind == 'reply':
            if line[2]:
                cv.put(ix, y, '•', fg='muted')
            cv.put(ix + 2, y, line[1], fg='text')
        elif kind == 'state':
            _, hue, word, text = line
            glyph = '✗' if hue == 'fail' else '●'
            cv.put(ix, y, glyph, fg=hue, bold=True)
            wx = cv.put(ix + 2, y, word + ':', fg=hue, bold=True)
            cv.put(wx + 1, y, text, fg='text')
        y += 1
    b_bar(cv, CHAT_KEYS, rows - 1)
    return cv


BUILDERS = {
    'A': {'main': a_main, 'answer': a_inbox_answer, 'chat': a_chat},
    'B': {'main': b_main, 'answer': b_inbox_answer, 'chat': b_chat},
}
