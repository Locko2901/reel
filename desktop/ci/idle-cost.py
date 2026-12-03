"""What a process and its children cost while they sit: their number and names, their memory
(the sum of each one's resident set), and their CPU over a while, in percent of one core.
Usage: idle-cost.py <pid> <seconds>; prints one line of words, then the numbers as key=value."""
import os
import sys
import time

root, seconds = int(sys.argv[1]), float(sys.argv[2])
tick = os.sysconf("SC_CLK_TCK")


def children(pid):
    out = []
    for task in os.listdir(f"/proc/{pid}/task"):
        try:
            with open(f"/proc/{pid}/task/{task}/children") as f:
                out += [int(c) for c in f.read().split()]
        except OSError:
            pass
    return out


def tree(pid):
    seen, todo = [], [pid]
    while todo:
        p = todo.pop()
        if p in seen or not os.path.exists(f"/proc/{p}"):
            continue
        seen.append(p)
        todo += children(p)
    return seen


def name(pid):
    try:
        with open(f"/proc/{pid}/comm") as f:
            return f.read().strip()
    except OSError:
        return "?"


def rss_kb(pid):
    try:
        with open(f"/proc/{pid}/status") as f:
            for line in f:
                if line.startswith("VmRSS:"):
                    return int(line.split()[1])
    except OSError:
        pass
    return 0


def cpu_ticks(pid):
    try:
        with open(f"/proc/{pid}/stat") as f:
            rest = f.read().rsplit(")", 1)[1].split()
        return int(rest[11]) + int(rest[12])
    except (OSError, IndexError):
        return 0


before = {p: cpu_ticks(p) for p in tree(root)}
time.sleep(seconds)
after = tree(root)
used = sum(cpu_ticks(p) - before.get(p, 0) for p in after)
cpu = 100.0 * used / tick / seconds
mb = sum(rss_kb(p) for p in after) / 1024
names = sorted(name(p) for p in after)
print(f"{len(after)} processes ({', '.join(names)}), {mb:.0f} MB resident, {cpu:.1f}% of one core over {seconds:.0f} s")
print(f"processes={len(after)} rss_mb={mb:.0f} cpu_pct={cpu:.1f}")
