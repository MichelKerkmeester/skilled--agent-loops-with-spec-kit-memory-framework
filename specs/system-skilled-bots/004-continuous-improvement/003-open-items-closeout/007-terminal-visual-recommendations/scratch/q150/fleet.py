"""The twelve-bot fleet every Q150 frame shows, as the real screen drew it.

Every word below is read from a frame `bots-ui` drew: the bots column and the Activity groups from
`../q148/source/emulated/01-main-132x40.txt` and `../q148/today/04-main-132x30.txt`, the compact
column order from `../q144/mockups/M2-compact-column-120x30.txt`, the Inbox and the answer panel
from 011's `captures/after/emulated/02-inbox-rows.txt` and `design/mockups/D05-approval-140x40.txt`,
and the conversation from `002-coverage-gaps/scratch/conversation-shots/emulated/
109-chat-fixture-failed-turn.txt`. Ages are the 9d of the Q144 fleet read on 5 December.
"""

BOTS = [
    ('A', 'archive', ''), ('D', 'digest', '9d ago'), ('H', 'hello', '9d ago'),
    ('N', 'nightly-report', 'now'), ('B', 'backup', 'now'), ('C', 'changelog', ''),
    ('D', 'deps-audit', ''), ('I', 'inbox-triage', ''), ('R', 'release-notes', ''),
    ('S', 'standup', ''), ('U', 'uptime', ''), ('W', 'weekly-digest', ''),
]

# The lead state of each bot, in the order the compact column of Q144 3.4 draws them.
COMPACT = [('H', 'q'), ('D', 'q'), ('I', 'q'), ('D', 'fail'), ('N', 'work'), ('B', 'work'),
           ('A', 'stop'), ('C', 'done'), ('R', 'done'), ('W', 'done'), ('S', 'sched'),
           ('U', 'sched')]

# The lead state of each bot by name, for the state mark a row may carry.
LEAD = {'hello': 'q', 'digest': 'q', 'inbox-triage': 'q', 'deps-audit': 'fail',
        'nightly-report': 'work', 'backup': 'work', 'archive': 'stop', 'changelog': 'done',
        'release-notes': 'done', 'weekly-digest': 'done', 'standup': 'sched', 'uptime': 'sched'}

GLYPH = {'q': '●', 'work': '◑', 'sched': '◌', 'done': '✓', 'stop': '⊘', 'fail': '✗', 'rec': '↻'}
INK = {'q': 'q', 'work': 'work', 'sched': 'quiet', 'done': 'quiet', 'stop': 'muted',
       'fail': 'fail', 'rec': 'quiet'}

# The seven Activity groups. A row is (bot, right-hand value, the ask under it or None).
GROUPS = [
    ('Needs you', 'q', [('hello', '9d ago', 'Ship the release?'),
                        ('digest', '9d ago', 'Which channel?'),
                        ('inbox-triage', '9d ago', None)]),
    ('Working', 'work', [('nightly-report', 'now', None), ('backup', 'now', None)]),
    ('Scheduled', 'sched', [('digest', '9d ago', None), ('nightly-report', '9d ago', None),
                            ('standup', '9d ago', None), ('uptime', '9d ago', None)]),
    ('Done', 'done', [('hello', '9d ago', None), ('changelog', '9d ago', None),
                      ('release-notes', '9d ago', None), ('weekly-digest', '11d ago', None)]),
    ('Stopped', 'stop', [('archive', '9d ago', None)]),
    ('Failed', 'fail', [('nightly-report', '9d ago', None), ('deps-audit', '9d ago', None)]),
    ('Recurring', 'rec', [('digest', 'every 6h', None), ('nightly-report', 'daily 02:00', None),
                          ('standup', 'weekdays 08:30', None), ('uptime', 'every 15m', None),
                          ('weekly-digest', 'mondays 09:00', None)]),
]
QUIET_GROUPS = ('Scheduled', 'Done', 'Stopped', 'Recurring')

DETAIL = {
    'title': 'hello',
    'ask': 'Ship the release?',
    'kind': 'Wants your approval',
    'asked': 'asked 9d ago · 25 Nov 22:12',
    'by': 'by ada',
    'activity': [('done', 'Done · 9d ago')],
}

INBOX = [
    ('Permission needed', [('q', 'Ship the release?', '9d ago', 'hello')]),
    ('Waiting for you', [('q', 'Which channel?', '9d ago', 'digest')]),
    ('Expired', [(None, 'Delete the old runs?', '10d ago', 'archive')]),
]
INBOX_NOTE = 'Expired items stay listed and cannot be answered.'

ANSWER = {
    'kind': 'Permission needed',
    'who': 'hello · 9d ago',
    'ask': 'Ship the release?',
    'options': ['Approve once', 'Deny', 'Type an answer…'],
}

# The conversation: the last four exchanges of the failed-turn fixture, with 4 earlier messages.
CHAT_TITLE = 'archive'
CHAT_COUNT = '12 messages'
CHAT_EARLIER = '↑ 4 earlier messages · PgUp'
CHAT = [
    {'you': 'good. now deploy the payments service to staging so I can demo the refund flow',
     'you_meta': 'ada → archive · 5d ago',
     'reply': ('fail', 'failed', 'executor exited 1'), 'meta': 'archive · 5d ago'},
    {'you': 'good. now deploy the payments service to staging so I can demo the refund flow',
     'you_meta': 'ada → archive · 5d ago',
     'reply': ('text', None, 'Retry succeeded. The payments service is deployed to staging, three '
               'replicas are healthy, and the refund flow smoke test passed, so you are clear to '
               'demo.'), 'meta': 'archive · 5d ago'},
    {'you': 'ship the refund flow to staging for the demo too',
     'you_meta': 'ada → archive · 5d ago',
     'reply': ('q', 'needs you', 'Deploy to staging now?'), 'meta': 'archive · 5d ago'},
    {'you': 'why did the first deploy stall?',
     'you_meta': 'ada → archive · 5d ago',
     'reply': ('text', None, 'Looked into why the first deploy stalled: the executor pulled '
               'credentials as [redacted: deploy-token], hit the health-check gate and backed '
               'off. The retry cleared it, so no action is needed.'), 'meta': 'archive · 5d ago'},
]


def wrap(text, width):
    """Breaks text at spaces into lines no wider than width."""
    lines, line = [], ''
    for word in text.split(' '):
        if not line:
            line = word
        elif len(line) + 1 + len(word) <= width:
            line += ' ' + word
        else:
            lines.append(line)
            line = word
    if line:
        lines.append(line)
    return lines
