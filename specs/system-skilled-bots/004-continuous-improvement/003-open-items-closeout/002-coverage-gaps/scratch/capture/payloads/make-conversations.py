#!/usr/bin/env python3
"""Copies the crate's six fixture conversations into this folder under the bot the screen opens on.

The screen opens the Chat tab on its first bot, archive, and refuses a transcript that names
another conversation, so each copy renames the conversation and the bot from pb-chat to archive
and changes nothing else.

Usage: python3 make-conversations.py <crate fixtures/conversations dir> <out dir>
"""
import json
import os
import sys

src, out = sys.argv[1], sys.argv[2]
for name in sorted(os.listdir(src)):
    if not name.endswith('.json'):
        continue
    doc = json.load(open(os.path.join(src, name), encoding='utf-8'))
    doc['conversationId'] = 'archive'
    for m in doc['messages']:
        m['conversationId'] = 'archive'
        if m.get('botId') == 'pb-chat':
            m['botId'] = 'archive'
    with open(os.path.join(out, 'conv-' + name), 'w', encoding='utf-8') as f:
        json.dump(doc, f, ensure_ascii=False, indent=2)
        f.write('\n')
    print('conv-' + name, len(doc['messages']))
