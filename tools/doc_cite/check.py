# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What is wrong with a citation, if anything."""
import os

_lines = {}


def file_lines(root, path):
    if path not in _lines:
        full = os.path.join(root, path)
        if os.path.isfile(full):
            with open(full, errors="replace") as f:
                _lines[path] = f.read().split("\n")
        elif os.path.isdir(full):
            _lines[path] = []
        else:
            _lines[path] = None
    return _lines[path]


def problem(root, cite):
    """None for a citation that holds, else a short reason."""
    lines = file_lines(root, cite.path)
    if lines is None:
        return "no such file"
    if cite.first is None:
        return None
    count = len(lines) - (1 if lines and lines[-1] == "" else 0)
    if cite.first < 1 or cite.last < cite.first:
        return "bad line range"
    if cite.last > count:
        return f"line {cite.last} past the end ({count} lines)"
    if cite.symbol and not any(cite.symbol in lines[i - 1] for i in range(cite.first, cite.last + 1)):
        return f"`{cite.symbol}` is not on line {cite.first}" + (f"-{cite.last}" if cite.last != cite.first else "")
    return None
