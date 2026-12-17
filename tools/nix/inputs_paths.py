# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.

"""Where a #[path] inside inline modules is read from. rustc takes it from
the directory of the file, then the file stem when the file is not a mod.rs,
lib.rs or main.rs, then each enclosing inline module in turn."""

import os
import re

PATH_ATTR = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
INLINE = re.compile(r"^\s*(?:pub(?:\([\w:]+\))?\s+)?mod\s+(\w+)\s*\{")
ROOTS = ("mod.rs", "lib.rs", "main.rs")


def path_bases(f, body):
    """(file, path) for each #[path] of f inside an inline module, the file a
    name in the directory that path is relative to."""
    home = os.path.dirname(f) if os.path.basename(f) in ROOTS else f[:-3]
    stack, depth = [], 0
    for line in body.splitlines():
        inline = INLINE.match(line)
        if inline:
            stack.append((inline.group(1), depth))
        for p in PATH_ATTR.findall(line):
            if stack:
                yield os.path.join(home, *(name for name, _ in stack), "_"), p
        depth += line.count("{") - line.count("}")
        while stack and depth <= stack[-1][1]:
            stack.pop()
