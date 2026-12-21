#!/usr/bin/env python3
"""Lists what happened to sam in a recorded match, from the recording client's console log, with
each line's offset in seconds from the client's connection (about the demo's start), and marks
runs of sam's frags within a few seconds of each other.
  events.py <rec-NAME.out>"""
import re
import sys
from datetime import datetime

ANSI = re.compile(r'\x1b\[[0-9;]*m|\^[0-9]|\^x[0-9a-fA-F]{3}')
LINE = re.compile(r'^\[(\d{4}-\d\d-\d\d \d\d:\d\d:\d\d)\] (.*)$')

start = None
rows = []
for raw in open(sys.argv[1], errors='replace'):
    m = LINE.match(ANSI.sub('', raw.rstrip('\n')))
    if not m:
        continue
    t = datetime.strptime(m.group(1), '%Y-%m-%d %H:%M:%S')
    text = m.group(2)
    if start is None and text.startswith('spec') and 'connected' in text:
        start = t
    if start is None or 'sam' not in text:
        continue
    off = (t - start).total_seconds()
    by_sam = bool(re.search(r"\bsam's\b", text)) or (text.startswith('sam ') and not re.match(
        r'sam (was|got|died|became|fell|drowned|exploded|couldn|tried|is |has |connected|lost|changed)', text))
    rows.append((off, by_sam, text))

run = []
for off, by_sam, text in rows:
    mark = '*' if by_sam else ' '
    if by_sam:
        if run and off - run[-1] > 4:
            if len(run) >= 2:
                print(f'      ^ {len(run)} frags in {run[-1] - run[0]:.0f} s')
            run = []
        run.append(off)
    print(f'{off:6.0f} {mark} {text}')
if len(run) >= 2:
    print(f'      ^ {len(run)} frags in {run[-1] - run[0]:.0f} s')
