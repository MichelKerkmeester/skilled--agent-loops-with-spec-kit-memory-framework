#!/usr/bin/env python3
"""Writes the cut 2 shot list: the 87 rows of the before list with the wait steps and the expected
text the after list gives the same state, so each shot waits on text the redesigned screen draws.

The after list was written against the redesigned screen and holds every before state with the same
size, scenario, env and args, so only the steps and the expected text change. A state the after list
does not hold keeps its before row, so it shows in the run as a shot that never settles.

Usage: python3 make-cut2.py <shots-before.tsv> <shots-after.tsv> <out.tsv>
"""
import sys

before, after, out = sys.argv[1:4]
rows = {}
for line in open(after, encoding='utf-8').read().splitlines():
    if line:
        f = line.split('\t')
        rows[f[1]] = f
kept = []
with open(out, 'w', encoding='utf-8') as w:
    for line in open(before, encoding='utf-8').read().splitlines():
        f = line.split('\t')
        g = rows.get(f[1])
        if g is None:
            kept.append(f[0] + ' ' + f[1])
        else:
            f[8], f[9] = g[8], g[9]
        w.write('\t'.join(f) + '\n')
print('kept from the before list:', ', '.join(kept) or 'none')
