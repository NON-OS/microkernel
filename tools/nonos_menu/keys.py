# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The bytes a terminal sends as names of keys: "up", "enter", "esc", "ctrl-c",
or the character itself."""

SEQUENCES = {
    b"\x1b[A": "up", b"\x1b[B": "down", b"\x1b[C": "right", b"\x1b[D": "left",
    b"\x1bOA": "up", b"\x1bOB": "down", b"\x1bOC": "right", b"\x1bOD": "left",
    b"\x1b[H": "home", b"\x1b[F": "end", b"\x1bOH": "home", b"\x1bOF": "end",
    b"\x1b[1~": "home", b"\x1b[4~": "end", b"\x1b[7~": "home", b"\x1b[8~": "end",
    b"\x1b[5~": "pgup", b"\x1b[6~": "pgdn", b"\x1b[3~": "delete", b"\x1b[Z": "backtab",
}
CONTROL = {b"\r": "enter", b"\n": "enter", b"\t": "tab", b"\x7f": "backspace", b"\x08": "backspace",
           b"\x03": "ctrl-c", b"\x1a": "ctrl-z", b"\x0c": "ctrl-l", b"\x15": "ctrl-u", b"\x04": "ctrl-d"}


def decode(data, final=False):
    """([key], the bytes left over). An escape sequence or a character that
    may still be arriving is left over, unless `final`: then a lone Escape is
    the key and a broken sequence is dropped."""
    out = []
    while data:
        if data[:1] == b"\x1b":
            n, name = _sequence(data)
            if n == 0 and not final:
                break
            if n == 0:
                n, name = (1, "esc") if len(data) == 1 else (len(data), None)
        elif data[:1] in CONTROL:
            n, name = 1, CONTROL[data[:1]]
        elif data[0] < 0x20:
            n, name = 1, None
        else:
            n = 1 if data[0] < 0x80 else 2 if data[0] < 0xE0 else 3 if data[0] < 0xF0 else 4
            if len(data) < n and not final:
                break
            name = data[:n].decode("utf-8", "ignore") or None
        data = data[n:]
        if name:
            out.append(name)
    return out, data


def _sequence(data):
    """(length, key) of the escape sequence `data` starts with; length 0 while
    it is not whole. One no key of ours sends has no name."""
    if len(data) < 2:
        return 0, None
    if data[1:2] not in b"[O":
        return 1, "esc"
    if data[1:2] == b"O":
        return (3, SEQUENCES.get(data[:3])) if len(data) >= 3 else (0, None)
    for i in range(2, len(data)):
        if 0x40 <= data[i] <= 0x7E:
            return i + 1, SEQUENCES.get(data[:i + 1])
    return 0, None
