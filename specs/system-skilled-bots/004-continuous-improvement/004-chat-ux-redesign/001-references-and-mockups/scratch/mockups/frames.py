#!/usr/bin/env python3
# ───────────────────────────────────────────────────────────────
# COMPONENT: CHAT MOCKUP FRAMES
# ───────────────────────────────────────────────────────────────

"""
Writes the chat redesign directions as ANSI cell frames for render.py to draw.

Each direction is drawn from the same conversation, so the pictures differ only in how the chat
looks. Every frame is a grid of cells written as 24-bit SGR (the .ans file) plus its plain text
with the caret line the renderer reads (the .txt file).

Directions:
    a  Open transcript: no boxes, gutter marks, a tinted band for your line, input between rules.
    b  Blocks and a raised field: each exchange on its own fill, the input a tinted field.
    c  Hybrid: the open transcript of a with a framed input and a status line under it.

States: main, empty, draft10, tall, failed, ascii. The main state is drawn at 132x30 and 80x24,
every other state at 132x30.

Usage: python3 frames.py <out-dir>
"""

import os
import sys
import textwrap

# ───────────────────────────────────────────────────────────────
# 1. CONFIGURATION
# ───────────────────────────────────────────────────────────────

PAGE = (30, 30, 30)
INK = (228, 228, 228)
SUB = (168, 168, 168)
MUTED = (128, 128, 128)
FAINT = (88, 88, 88)
ACCENT = (0, 135, 215)
ACCENT_SOFT = (110, 180, 235)
RULE = (62, 92, 118)
WORK = (214, 160, 40)
NEED = (234, 88, 12)
FAIL = (230, 80, 80)
CARD = (37, 37, 40)
BLOCK = (42, 42, 46)
BAND = (52, 52, 58)
FIELD = (28, 46, 62)
CHIP = (60, 60, 66)
TAB_ON = (0, 135, 215)
TAB_ON_INK = (255, 255, 255)
REPLY_MARK = (110, 180, 235)
SEL_LETTER = (179, 219, 244)

# Claude Code's own colour roles, read from the captured panes (xterm 256 indexes in brackets):
# secondary text grey (145), rules and the working verb pale blue (153), your line on a grey band
# (59), the reply mark in the terminal's own foreground, the selected row lavender (189) and the
# logo salmon (174) as the one warm colour. Direction C is drawn in these.
CLAUDE_CODE = {
    'SUB': (175, 175, 175), 'MUTED': (175, 175, 175), 'FAINT': (118, 118, 118),
    'ACCENT': (175, 215, 255), 'ACCENT_SOFT': (175, 215, 255), 'RULE': (175, 215, 255),
    'WORK': (175, 215, 255), 'NEED': (215, 135, 135), 'BAND': (95, 95, 95),
    'TAB_ON': (95, 95, 95), 'TAB_ON_INK': (255, 255, 255), 'REPLY_MARK': (212, 212, 212),
    'SEL_LETTER': (215, 215, 255), 'INK': (255, 255, 255),
}

# The Nerd Font marks and the mark each falls back to where no Nerd Font is drawn.
ICON_BOT = ('\U000f06a9', '@')
ICON_USER = ('', '>')
ICON_SEND = ('\U000f048a', '>')
ICON_BRANCH = ('', '#')
ICON_CLOCK = ('\U000f0954', '~')

# The plain stand-ins the ASCII frame uses, one cell for one cell.
ASCII = {
    '❯': '>', '●': '*', '✻': '*', '└': '`', '─': '-', '│': '|', '╭': '+', '╮': '+', '╰': '+',
    '╯': '+', '▎': '|', '▌': '|', '▄': ' ', '▀': ' ', '·': '-', '→': '>', '↑': '^', '↓': 'v',
    '✗': 'x', '◑': '~', '⠹': '/', '…': '.', '•': '*', '⏎': '<', '↵': '<', '›': '>', '⇧': '^',
}

CONVERSATION = [
    ('user', 'ada', 'what changed on main since yesterday?', 'ada → hello · 11d ago'),
    ('bot', 'hello', [
        'Three merges landed on main since yesterday:',
        '',
        '• the lint fix in ci/lint.yml',
        '• the changelog for v4.0.3',
        '• the CI cache bump, which cut the cold build from 9 to 6 minutes',
    ], 'hello · replied in 4s · 11d ago'),
    ('user', 'ada', '@digest summarize the open review threads', 'ada → digest · now'),
]
DRAFT = ['and which of those threads block the release?']
DRAFT10 = [
    'Before you answer, a few things I want covered:',
    '1. which threads touch the release branch',
    '2. who owns each one',
    '3. whether any of them change the changelog',
    '4. the oldest comment still without a reply',
    '5. anything marked as a blocker by a reviewer',
    '',
    'Keep it to one line per thread, newest first.',
    'Skip the threads that are already resolved.',
    'Thanks!',
]
TALL_REPLY = ['Here is every merge since the v4.0.2 tag, newest first:', ''] + [
    '%2d. %s' % (i, t) for i, t in enumerate([
        'ci: cache the cargo registry between jobs', 'docs: changelog for v4.0.3',
        'fix(lint): pin the markdown linter', 'feat(chat): keep the draft on a failed send',
        'fix(tui): redraw the footer after a resize', 'chore: bump ratatui to 0.30.2',
        'docs: the bots README names the ui verb', 'fix(cli): exit 2 on an unknown flag',
        'test: the chat transcript golden at 80 columns', 'feat(status): count working runs',
        'fix(inbox): keep the selection on refresh', 'ci: run the playbook on main only',
        'docs: the schedule mode quick start', 'fix(run): drain the queue in order',
        'feat(channels): a Slack channel route', 'test: the answer flow end to end',
        'fix(routines): a paused routine stays paused', 'docs: the doctor bots command',
        'chore: rebuild the trigger index', 'fix(tui): the bell under tmux',
        'feat(chat): the conversation picker', 'docs: the recipes index',
        'fix(cli): the activity read when the index is locked', 'ci: shellcheck the hooks',
        'feat(ui): the tab counts', 'fix(chat): wrap long words', 'docs: the bots changelog',
        'test: the pty smoke at 100 columns', 'fix(status): the stale marker after a failed read',
        'feat(chat): Ctrl+G opens the editor',
    ], 1)
] + ['', 'Thirty merges in all. The release branch takes the first twelve.']

SIDEBAR = [
    ('H', 'hello', '●', 'NEED', '11d ago', '● Ship the release?', 'NEED', True),
    ('D', 'digest', '●', 'NEED', '11d ago', '● Which channel?', 'NEED', False),
    ('N', 'nightly-report', '◑', 'WORK', 'now', '◑ Working', 'WORK', False),
    ('A', 'archive', '', None, '', 'Run ended 11d ago', 'MUTED', False),
]

# ───────────────────────────────────────────────────────────────
# 2. CANVAS
# ───────────────────────────────────────────────────────────────


class Canvas:
    """A grid of cells, each a character with its foreground, background and weights."""

    def __init__(self, cols, rows, ascii_only=False):
        self.cols, self.rows, self.ascii = cols, rows, ascii_only
        self.cells = [[[' ', None, None, False, False] for _ in range(cols)] for _ in range(rows)]
        self.caret = None

    def glyph(self, ch):
        return ASCII.get(ch, ch) if self.ascii else ch

    def put(self, x, y, text, fg=None, bg='keep', bold=False, dim=False):
        if not 0 <= y < self.rows:
            return x
        for ch in text:
            if 0 <= x < self.cols:
                cell = self.cells[y][x]
                cell[0] = self.glyph(ch)
                cell[1] = fg
                if bg != 'keep':
                    cell[2] = None if self.ascii else bg
                cell[3], cell[4] = bold, dim
            x += 1
        return x

    def right(self, x_end, y, text, **kw):
        return self.put(x_end - len(text), y, text, **kw)

    def fill(self, x, y, w, h, bg):
        if self.ascii:
            return
        for yy in range(y, y + h):
            for xx in range(x, x + w):
                if 0 <= yy < self.rows and 0 <= xx < self.cols:
                    self.cells[yy][xx][2] = bg

    def hline(self, x, y, w, fg, ch='─'):
        self.put(x, y, ch * w, fg=fg)

    def icon(self, pair):
        return pair[1] if self.ascii else pair[0]

    def ansi(self):
        out = []
        for row in self.cells:
            line, last = [], None
            for ch, fg, bg, bold, dim in row:
                key = (fg, bg, bold, dim)
                if key != last:
                    codes = ['0']
                    if bold:
                        codes.append('1')
                    if dim:
                        codes.append('2')
                    if fg:
                        codes.append('38;2;%d;%d;%d' % fg)
                    if bg:
                        codes.append('48;2;%d;%d;%d' % bg)
                    line.append('\x1b[%sm' % ';'.join(codes))
                    last = key
                line.append(ch)
            line.append('\x1b[0m')
            out.append(''.join(line))
        return '\n'.join(out) + '\n'

    def text(self):
        body = '\n'.join(''.join(c[0] for c in row).rstrip() for row in self.cells)
        if self.caret:
            body += '\ncursor %d %d 1\n' % self.caret
        return body + '\n'


def wrap(text, width):
    return textwrap.wrap(text, width) or ['']

# ───────────────────────────────────────────────────────────────
# 3. SHARED CHROME
# ───────────────────────────────────────────────────────────────


def header(c, pills=False):
    """The tab bar today's screen draws, with the active tab on an accent fill."""
    if pills:
        c.fill(0, 0, c.cols, 1, CARD)
    x = c.put(1, 0, 'bots', fg=INK, bold=True)
    tabs = [('1 Activity', None), ('2 Inbox', '(2)'), ('3 Routines', None), ('4 Chat', None)]
    x += 2
    for name, count in tabs:
        on = name.endswith('Chat')
        label = ' %s ' % name
        if on:
            x = c.put(x, 0, label, fg=TAB_ON_INK, bg=TAB_ON, bold=True)
        else:
            x = c.put(x, 0, label, fg=SUB)
        if count:
            x = c.put(x - 1, 0, ' ' + count + ' ', fg=NEED)
        x += 1
    c.right(c.cols - 1, 0, 'read 0s ago', fg=MUTED)


def footer(c, keys, chips=False):
    y = c.rows - 1
    x = 1
    for key, label in keys:
        if chips and not c.ascii:
            x = c.put(x, y, ' %s ' % key, fg=INK, bg=CHIP)
            x = c.put(x + 1, y, label, fg=MUTED)
        else:
            x = c.put(x, y, key, fg=ACCENT_SOFT)
            x = c.put(x + 1, y, label, fg=MUTED)
        x += 3


def sidebar(c, x0, y0, w, h, style):
    """The bot list beside the chat, drawn as a card, a plain column or today's box."""
    if style == 'card':
        c.fill(x0, y0, w, h, CARD)
        c.put(x0 + 2, y0 + 1, 'Bots', fg=SUB, bg=CARD, bold=True)
        c.put(x0 + 7, y0 + 1, '4', fg=MUTED, bg=CARD)
        top = y0 + 3
        bg = CARD
    else:
        c.put(x0 + 1, y0, 'Bots', fg=SUB, bold=True)
        c.put(x0 + 6, y0, '4', fg=MUTED)
        top = y0 + 2
        bg = 'keep'
    for i, (letter, name, mark, mark_fg, when, sub, sub_fg, sel) in enumerate(SIDEBAR):
        # The colours are named, not stored, so a direction's palette reaches the list too.
        mark_fg = globals()[mark_fg] if mark_fg else None
        sub_fg = globals()[sub_fg]
        y = top + i * 3
        if sel:
            c.fill(x0 + 1, y, w - 2, 2, BAND)
        rowbg = BAND if sel else bg
        c.put(x0 + 2, y, ' %s ' % letter, fg=(0, 0, 0) if sel and not c.ascii else (INK if sel else MUTED),
              bg=SEL_LETTER if sel else rowbg, bold=sel)
        x = c.put(x0 + 6, y, name, fg=INK, bg=rowbg, bold=sel)
        if mark:
            c.put(x + 1, y, mark, fg=mark_fg, bg=rowbg)
        c.right(x0 + w - 2, y, when, fg=MUTED, bg=rowbg)
        c.put(x0 + 6, y + 1, sub, fg=sub_fg if sub_fg != MUTED else MUTED, bg=rowbg)
        if sub_fg != MUTED:
            c.put(x0 + 8, y + 1, sub[2:], fg=SUB, bg=rowbg)

# ───────────────────────────────────────────────────────────────
# 4. TRANSCRIPT ROWS
# ───────────────────────────────────────────────────────────────


def conversation(state):
    """The messages a state shows and whether the last one is still being worked on."""
    if state == 'empty':
        return [], False
    if state == 'tall':
        return [CONVERSATION[0], ('bot', 'hello', TALL_REPLY, 'hello · replied in 9s · now')], False
    if state == 'failed':
        msgs = list(CONVERSATION[:2])
        msgs.append(('failed', 'ada', '@digest summarize the open review threads',
                     'Not sent: the bots listener is not running'))
        return msgs, False
    return list(CONVERSATION), True


def rows_open(c, w, state, bar):
    """Direction a and c: gutter marks, your line on a band (a) or behind an accent bar (c)."""
    msgs, working = conversation(state)
    out = []
    for role, who, body, meta in msgs:
        if out:
            out.append([])
        if role in ('user', 'failed'):
            lines = wrap(body, w - 4)
            for i, line in enumerate(lines):
                if bar:
                    row = [(0, '▎', ACCENT if role == 'user' else FAIL, None),
                           (2, line, INK, None)]
                    out.append(row)
                else:
                    row = [('band', BAND), (0, '❯' if i == 0 else ' ', MUTED, BAND),
                           (2, line, INK, BAND)]
                    if i == 0 and role == 'user':
                        row.append(('right', meta, MUTED, BAND))
                    out.append(row)
            if role == 'failed':
                out.append([(2, '✗ ' + meta, FAIL, None),
                            ('right', 'back in the input · Enter sends it again', MUTED, None)])
            elif bar:
                out.append([(2, meta, MUTED, None)])
        else:
            first = True
            for para in body:
                for line in wrap(para, w - 4) if para else ['']:
                    mark = '●' if first else ' '
                    out.append([(0, mark, REPLY_MARK, None), (2, line, INK, None)])
                    first = False
            out.append([(2, '✻ ' + meta, MUTED, None)])
    if working:
        out.append([])
        out.append([(0, '⠹', WORK, None), (2, 'digest is working…', WORK, None),
                    (21, '(12s · reading 2 review threads · Esc to stop)', MUTED, None)])
    return out


def rows_blocks(c, w, state):
    """Direction b: each exchange a block on its own fill, your line on an accent tint."""
    msgs, working = conversation(state)
    out = []
    pairs = []
    i = 0
    while i < len(msgs):
        ask = msgs[i]
        reply = msgs[i + 1] if i + 1 < len(msgs) and msgs[i + 1][0] == 'bot' else None
        pairs.append((ask, reply))
        i += 2 if reply else 1
    for n, (ask, reply) in enumerate(pairs):
        last = n == len(pairs) - 1
        if out:
            out.append([])
        out.append([('edge', '▄', BLOCK)])
        role, who, body, meta = ask
        tint = FIELD if role == 'user' else (60, 34, 36)
        icon = c.icon(ICON_USER)
        for j, line in enumerate(wrap(body, w - 8)):
            row = [('band', tint), (2, icon if j == 0 else ' ', ACCENT_SOFT, tint), (4, line, INK, tint)]
            if j == 0:
                row.append(('right', '11d ago' if role == 'user' and n == 0 else 'now', MUTED, tint))
            out.append(row)
        if role == 'failed':
            out.append([('band', BLOCK), (2, '✗', FAIL, BLOCK), (4, meta, FAIL, BLOCK),
                        ('right', 'back in the input · Enter sends it again', MUTED, BLOCK)])
        if reply:
            out.append([('band', BLOCK)])
            out.append([('band', BLOCK), (2, c.icon(ICON_BOT), ACCENT_SOFT, BLOCK),
                        (4, reply[1], ACCENT_SOFT, BLOCK), ('right', 'replied in 4s', MUTED, BLOCK)])
            for para in reply[2]:
                for line in wrap(para, w - 8) if para else ['']:
                    out.append([('band', BLOCK), (4, line, INK, BLOCK)])
        if last and working:
            out.append([('band', BLOCK)])
            out.append([('band', BLOCK), (2, '⠹', WORK, BLOCK), (4, 'digest is working', WORK, BLOCK),
                        (22, '12s · reading 2 review threads', MUTED, BLOCK),
                        ('right', 'Esc stop', MUTED, BLOCK)])
        out.append([('edge', '▀', BLOCK)])
    return out


def draw_rows(c, x0, y0, w, h, rows):
    """Draws the rows bottom up in the area, so the newest line sits just above the input."""
    hidden = max(0, len(rows) - h)
    shown = rows[hidden:]
    y = y0 + h - len(shown)
    for row in shown:
        for op in row:
            if op[0] == 'band':
                c.fill(x0, y, w, 1, op[1])
            elif op[0] == 'edge':
                c.put(x0, y, op[1] * w, fg=op[2], bg=PAGE if not c.ascii else 'keep')
            elif op[0] == 'right':
                c.right(x0 + w - 1, y, op[1], fg=op[2], bg=op[3] or 'keep')
            else:
                c.put(x0 + op[0], y, op[1], fg=op[2], bg=op[3] or 'keep')
        y += 1
    if hidden:
        label = ' ↑ %d %s above · PgUp ' % (hidden, 'line' if hidden == 1 else 'lines')
        c.put(x0 + w - len(label) - 1, y0, label, fg=INK, bg=CHIP)


def empty_state(c, x0, y0, w, h):
    y = y0 + h // 2 - 2
    title = c.icon(ICON_BOT) + '  hello'
    c.put(x0 + (w - len(title)) // 2, y, title, fg=INK, bold=True)
    line = 'No messages yet. Type below and press Enter to send.'
    c.put(x0 + (w - len(line)) // 2, y + 2, line, fg=MUTED)
    hint = 'Try  what changed on main since yesterday?'
    c.put(x0 + (w - len(hint)) // 2, y + 3, hint, fg=FAINT)

# ───────────────────────────────────────────────────────────────
# 5. INPUTS
# ───────────────────────────────────────────────────────────────


def draft_for(state):
    if state == 'empty':
        return []
    if state == 'draft10':
        return DRAFT10
    if state in ('tall', 'failed'):
        return [] if state == 'tall' else ['@digest summarize the open review threads']
    return DRAFT


MAX_LINES = 6


def visible_draft(draft):
    """The lines the input shows: the last six, with how many sit above them."""
    if len(draft) <= MAX_LINES:
        return draft, 0
    return draft[-MAX_LINES:], len(draft) - MAX_LINES


def input_rules(c, x0, y_bottom, w, state):
    """Direction a: the draft between two rules, a hint line under it. Returns the top row."""
    draft = draft_for(state)
    lines, above = visible_draft(draft or [''])
    h = len(lines) + 3
    top = y_bottom - h + 1
    c.hline(x0, top, w, RULE)
    if above:
        c.put(x0 + w - 18, top, ' ↑ %d more lines ' % above, fg=SUB)
    for i, line in enumerate(lines):
        y = top + 1 + i
        if i == 0:
            c.put(x0, y, '❯', fg=INK if draft else MUTED)
        if draft:
            c.put(x0 + 2, y, line, fg=INK)
        else:
            c.put(x0 + 2, y, 'Message hello', fg=FAINT)
    c.hline(x0, top + 1 + len(lines), w, RULE)
    hint_y = top + 2 + len(lines)
    x = c.put(x0 + 2, hint_y, 'to ', fg=MUTED)
    x = c.put(x, hint_y, 'hello', fg=ACCENT_SOFT)
    c.put(x, hint_y, '  ·  Enter send  ·  Ctrl+J new line  ·  / commands  ·  Esc leave', fg=MUTED)
    caret_line = lines[-1] if draft else ''
    c.caret = (x0 + 2 + len(caret_line), top + len(lines), ) + () if False else (
        x0 + 2 + len(caret_line), top + len(lines))
    return top


def input_field(c, x0, y_bottom, w, state):
    """Direction b: a raised tinted field with key chips under it. Returns the top row."""
    draft = draft_for(state)
    lines, above = visible_draft(draft or [''])
    h = len(lines) + 4
    top = y_bottom - h + 1
    c.put(x0, top, '▄' * w, fg=FIELD)
    for i, line in enumerate(lines):
        y = top + 1 + i
        c.fill(x0, y, w, 1, FIELD)
        if draft:
            c.put(x0 + 2, y, line, fg=INK, bg=FIELD)
        else:
            c.put(x0 + 2, y, 'Message hello', fg=MUTED, bg=FIELD)
    first = top + 1
    label = ' %s hello ' % c.icon(ICON_BOT)
    c.right(x0 + w - 1, first, label, fg=INK, bg=CHIP)
    if above:
        c.right(x0 + w - 1, first + 1, ' ↑ %d more ' % above, fg=SUB, bg=FIELD)
    c.put(x0, top + 1 + len(lines), '▀' * w, fg=FIELD)
    chips_y = top + 2 + len(lines)
    x = x0 + 1
    for key, label in (('Enter', 'send'), ('Ctrl+J', 'new line'), ('/', 'commands'), ('Esc', 'leave')):
        if c.ascii:
            x = c.put(x, chips_y, '[%s]' % key, fg=ACCENT_SOFT)
        else:
            x = c.put(x, chips_y, ' %s ' % key, fg=INK, bg=CHIP)
        x = c.put(x + 1, chips_y, label, fg=MUTED) + 2
    caret_line = lines[-1] if draft else ''
    c.caret = (x0 + 2 + len(caret_line), top + len(lines))
    return top


def input_box(c, x0, y_bottom, w, state):
    """Direction c: a rounded frame naming the bot, a status line under it. Returns the top row."""
    draft = draft_for(state)
    lines, above = visible_draft(draft or [''])
    h = len(lines) + 3
    top = y_bottom - h + 1
    edge = ACCENT if draft else RULE
    title = ' %s hello ' % c.icon(ICON_BOT)
    c.put(x0, top, '╭─', fg=edge)
    x = c.put(x0 + 2, top, title, fg=ACCENT_SOFT, bold=True)
    c.put(x, top, '─' * (w - (x - x0) - 1) + '╮', fg=edge)
    if above:
        c.put(x0 + w - 18, top, ' ↑ %d more lines ' % above, fg=SUB)
    for i, line in enumerate(lines):
        y = top + 1 + i
        c.put(x0, y, '│', fg=edge)
        c.put(x0 + w - 1, y, '│', fg=edge)
        if i == 0:
            c.put(x0 + 2, y, '❯', fg=INK if draft else MUTED)
        if draft:
            c.put(x0 + 4, y, line, fg=INK)
        else:
            c.put(x0 + 4, y, 'Message hello', fg=FAINT)
    c.put(x0, top + 1 + len(lines), '╰' + '─' * (w - 2) + '╯', fg=edge)
    sy = top + 2 + len(lines)
    x = c.put(x0 + 1, sy, c.icon(ICON_BRANCH) + ' main', fg=MUTED)
    x = c.put(x + 2, sy, '·', fg=FAINT)
    x = c.put(x + 2, sy, '3 messages', fg=MUTED)
    if w >= 90:
        x = c.put(x + 2, sy, '·', fg=FAINT)
        c.put(x + 2, sy, 'Enter send  Ctrl+J new line  / commands', fg=MUTED)
    c.right(x0 + w - 1, sy, '%s 2 waiting on you' % '●', fg=NEED)
    caret_line = lines[-1] if draft else ''
    c.caret = (x0 + 4 + len(caret_line), top + len(lines))
    return top

# ───────────────────────────────────────────────────────────────
# 6. DIRECTIONS
# ───────────────────────────────────────────────────────────────

KEYS = [('Alt+1..4', 'tabs'), ('↑↓', 'scroll'), ('b', 'bot'), ('t', 'title'), ('?', 'help'),
        ('Ctrl+D', 'exit')]


def frame(direction, cols, rows, state):
    """Draws one frame, in Claude Code's colours for direction c and the sheet's for a and b."""
    saved = {name: globals()[name] for name in CLAUDE_CODE}
    if direction == 'c':
        globals().update(CLAUDE_CODE)
    try:
        return draw_frame(direction, cols, rows, state)
    finally:
        globals().update(saved)


def draw_frame(direction, cols, rows, state):
    c = Canvas(cols, rows, ascii_only=(state == 'ascii'))
    st = 'main' if state == 'ascii' else state
    wide = cols >= 120
    header(c, pills=(direction == 'b'))
    footer(c, KEYS if wide else KEYS[:3] + KEYS[-1:], chips=(direction == 'b'))
    body_top, body_bottom = 2, rows - 3
    if wide:
        side_w = 30
        if direction == 'b':
            sidebar(c, 1, 1, side_w, rows - 3, 'card')
            x0 = side_w + 3
        else:
            sidebar(c, 0, 2, side_w, rows - 4, 'plain')
            for y in range(1, rows - 1):
                c.put(side_w + 1, y, '│', fg=FAINT)
            x0 = side_w + 3
    else:
        x0 = 2
    w = cols - x0 - 2
    # The conversation title, one quiet row above the transcript.
    tx = c.put(x0, 1 if direction == 'b' else 2, 'hello', fg=ACCENT_SOFT, bold=True)
    c.put(tx + 1, 1 if direction == 'b' else 2,
          '· what changed on main since yesterday?', fg=MUTED)
    if direction == 'b':
        body_top = 3
    else:
        body_top = 4
    if direction == 'a':
        top = input_rules(c, x0, body_bottom, w, st)
        rows_ = rows_open(c, w, st, bar=False)
    elif direction == 'b':
        top = input_field(c, x0, body_bottom, w, st)
        rows_ = rows_blocks(c, w, st)
    else:
        top = input_box(c, x0, body_bottom, w, st)
        rows_ = rows_open(c, w, st, bar=True)
    area_h = top - 1 - body_top
    if st == 'empty':
        empty_state(c, x0, body_top, w, area_h)
    else:
        draw_rows(c, x0, body_top, w, area_h, rows_)
    return c


FRAMES = [
    ('main', 132, 30), ('main', 80, 24), ('empty', 132, 30), ('draft10', 132, 30),
    ('tall', 132, 30), ('failed', 132, 30), ('ascii', 132, 30),
]


def main(argv):
    if len(argv) != 1:
        sys.stderr.write(__doc__)
        return 2
    out = argv[0]
    os.makedirs(out, exist_ok=True)
    for direction in 'abc':
        for state, cols, rows in FRAMES:
            c = frame(direction, cols, rows, state)
            name = '%s-%s-%dx%d' % (direction.upper(), state, cols, rows)
            with open(os.path.join(out, name + '.ans'), 'w', encoding='utf-8') as fh:
                fh.write(c.ansi())
            with open(os.path.join(out, name + '.txt'), 'w', encoding='utf-8') as fh:
                fh.write(c.text())
            print(name)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
