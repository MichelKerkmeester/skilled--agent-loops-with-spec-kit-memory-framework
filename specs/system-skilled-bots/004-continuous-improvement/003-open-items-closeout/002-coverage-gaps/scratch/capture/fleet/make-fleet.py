#!/usr/bin/env python3
"""Writes a twelve-bot fleet beside the copied fake CLI, so the Activity list outgrows an 80x24
body and the bots column has more rows than the four-bot fixture draws.

Usage: python3 make-fleet.py <crate payload dir> <out payload dir>
The crate payloads are read, never written. Only status.json and activity.json are replaced.
"""
import copy
import json
import os
import sys

src, out = sys.argv[1], sys.argv[2]
status = json.load(open(os.path.join(src, 'status.json')))
activity = json.load(open(os.path.join(src, 'activity.json')))

# The added bots and the state each one shows in the status read.
EXTRA = [
    ('backup', 'ok'), ('changelog', 'ok'), ('deps-audit', 'ok'), ('inbox-triage', 'ok'),
    ('release-notes', 'ok'), ('standup', 'ok'), ('uptime', 'ok'), ('weekly-digest', 'ok'),
]
base = status['rows'][0]
for bot, state in EXTRA:
    row = copy.deepcopy(base)
    row['botId'] = bot
    row['state'] = state
    label = 'com.skilled.bots.skilled-scratch_2fhello.%s.0' % bot
    row['labels'] = [label]
    for l in row['launchd']:
        l['label'] = label
    row['lastRun']['runId'] = '20261125T2000%02dZ-0000aa%02d' % (len(bot), len(bot))
    row['lastRun']['exitReason'] = 'done'
    status['rows'].append(row)


def add(group_id, bot, state, at, schedule=None, run=True):
    for g in activity['groups']:
        if g['id'] == group_id:
            g['rows'].append({
                'botId': bot, 'identity': 'skilled-scratch/hello', 'state': state, 'at': at,
                'actor': 'ada', 'runId': ('20261125T2000Z-%s' % bot) if run else None,
                'schedule': schedule,
            })


add('needs_you', 'inbox-triage', 'needs_you', '2026-11-25T20:58:04.000Z')
add('working', 'backup', 'working', '2026-11-25T21:13:10.000Z')
add('scheduled', 'standup', 'scheduled', '2026-11-26T08:30:00.000Z', 'weekdays 08:30', False)
add('scheduled', 'uptime', 'scheduled', '2026-11-25T21:30:00.000Z', 'every 15m', False)
add('done', 'changelog', 'done', '2026-11-25T20:40:04.000Z')
add('done', 'release-notes', 'done', '2026-11-25T19:02:04.000Z')
add('done', 'weekly-digest', 'done', '2026-11-24T09:00:04.000Z')
add('failed', 'deps-audit', 'failed', '2026-11-25T18:10:04.000Z')
add('recurring', 'standup', 'recurring', '2026-11-26T08:30:00.000Z', 'weekdays 08:30', False)
add('recurring', 'uptime', 'recurring', '2026-11-25T21:30:00.000Z', 'every 15m', False)
add('recurring', 'weekly-digest', 'recurring', '2026-11-30T09:00:00.000Z', 'mondays 09:00', False)

json.dump(status, open(os.path.join(out, 'status.json'), 'w'), indent=2)
json.dump(activity, open(os.path.join(out, 'activity.json'), 'w'), indent=2)
print('bots', len({r['botId'] for r in status['rows']}),
      'activity rows', sum(len(g['rows']) for g in activity['groups']))
