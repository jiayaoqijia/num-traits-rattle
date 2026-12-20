# Copyright 2026 The num-traits-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

"""Breaks the lines of a source file that are longer than 120 columns.

A line is broken at the space that is least deep in parentheses, and the rest goes on four columns further in. The
scripts beside this one use `wrapped` for what they write. For a file written by hand: python3 tools/wrap.py FILE...
"""

import sys

LIMIT = 120
STAY = ("=", ":", "in", ")", "};", "}", "→", ",")


def broken(line):
    indent = len(line) - len(line.lstrip(" "))
    for mark in ("/// ", "// ", "-- "):
        if line.lstrip(" ").startswith(mark):
            cut = line.rfind(" ", 0, LIMIT + 1)
            return [line[:cut], " " * indent + mark + line[cut + 1:]]
    depth, best, best_depth = 0, None, None
    for at, c in enumerate(line[:LIMIT - 1]):
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == " " and at > indent + 24:
            after = line[at + 1:].split(" ", 1)[0]
            if after in STAY or line[at - 1] == " ":
                continue
            if best is None or depth <= best_depth:
                best, best_depth = at, depth
    if best is None:
        return [line]
    return [line[:best], " " * (indent + 4) + line[best + 1:]]


def wrapped(text):
    lines = text.split("\n")
    out = []
    while lines:
        line = lines.pop(0)
        if len(line) <= LIMIT:
            out.append(line)
            continue
        parts = broken(line)
        if len(parts) == 1:
            out.append(line)
        else:
            out.append(parts[0])
            lines.insert(0, parts[1])
    return "\n".join(out)


if __name__ == "__main__":
    for path in sys.argv[1:]:
        with open(path) as file:
            text = file.read()
        with open(path, "w") as file:
            file.write(wrapped(text))
