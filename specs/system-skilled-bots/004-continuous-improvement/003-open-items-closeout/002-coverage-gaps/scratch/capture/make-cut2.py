#!/usr/bin/env python3
"""Writes the cut 2 shot list: the rows of the before list with the wait steps and the expected
text the after list gives the same state, so each shot waits on text the redesigned screen draws.

The after list was written against the redesigned screen and holds every before state with the same
size, scenario, env and args, so only the steps and the expected text change. A state the after list
does not hold is one the redesigned screen cannot reach, so its row is dropped and named on stdout
rather than kept as a shot that could only ever be taken at the timeout.

Usage: python3 make-cut2.py <shots-before.tsv> <shots-after.tsv> <out.tsv>
"""
import sys

before, after, out = sys.argv[1:4]
rows = {}
for line in open(after, encoding='utf-8').read().splitlines():
    if line:
        f = line.split('\t')
        rows[f[1]] = f
dropped = []
with open(out, 'w', encoding='utf-8') as w:
    for line in open(before, encoding='utf-8').read().splitlines():
        f = line.split('\t')
        g = rows.get(f[1])
        if g is None:
            dropped.append(f[0] + ' ' + f[1])
            continue
        f[8], f[9] = g[8], g[9]
        w.write('\t'.join(f) + '\n')
print('dropped, no after row:', ', '.join(dropped) or 'none')
