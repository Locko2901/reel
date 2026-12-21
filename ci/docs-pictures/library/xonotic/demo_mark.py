#!/usr/bin/env python3
"""Copies the first map of a DarkPlaces demo and inserts console commands at given server times, as
svc_stufftext messages of their own: the demo then fast forwards, starts and stops the video
capture by itself.
  demo_mark.py <in.dem> <out.dem> <server time>=<commands> ...
  demo_mark.py <in.dem> --times      prints each map's first and last server time"""
import struct
import sys

SVC_TIME = 7
SVC_STUFFTEXT = 9


def blocks(data):
    head = data.index(b'\n') + 1
    i = head
    while i + 16 <= len(data):
        ln, = struct.unpack('<i', data[i:i + 4])
        yield i, data[i:i + 16 + ln]
        i += 16 + ln


def block_time(block):
    msg = block[16:]
    if msg[:1] == bytes([SVC_TIME]):
        return struct.unpack('<f', msg[1:5])[0]
    return None


def main():
    data = open(sys.argv[1], 'rb').read()
    head = data[:data.index(b'\n') + 1]
    if sys.argv[2] == '--times':
        times = [t for _, b in blocks(data) if (t := block_time(b)) is not None]
        first, top = times[0], times[0]
        for t in times[1:]:
            if t < top - 1:
                print(f'map {first:.2f} to {top:.2f}')
                first = top = t
            top = max(top, t)
        print(f'map {first:.2f} to {top:.2f}')
        return
    marks = []
    for arg in sys.argv[3:]:
        t, cmd = arg.split('=', 1)
        marks.append((float(t), cmd.replace(';', '\n') + '\n'))
    marks.sort()
    out = [head]
    angles = b'\0' * 12
    top = 0.0
    for _, block in blocks(data):
        t = block_time(block)
        if t is not None and t < top - 1:
            break
        if t is not None:
            top = max(top, t)
        while marks and t is not None and t >= marks[0][0]:
            msg = bytes([SVC_STUFFTEXT]) + marks.pop(0)[1].encode() + b'\0'
            out.append(struct.pack('<i', len(msg)) + angles + msg)
        angles = block[4:16]
        out.append(block)
    if marks:
        sys.exit(f'times past the end of the demo: {marks}')
    open(sys.argv[2], 'wb').write(b''.join(out))


if __name__ == '__main__':
    main()
