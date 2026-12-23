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
    stack, depth, pending = [], 0, None
    for line in body.splitlines():
        inline = INLINE.match(line)
        if inline:
            # A #[path] on the inline module itself names its directory, as
            # rustc reads it: from the directory of f, or of the module it is in.
            stack.append((inline.group(1), depth, pending))
        attrs = PATH_ATTR.findall(line)
        for p in attrs:
            if stack and not inline:
                yield os.path.join(directory(f, home, stack), "_"), p
        if attrs and not inline:
            pending = attrs[-1]
        elif not line.strip().startswith("#["):
            pending = None
        depth += line.count("{") - line.count("}")
        while stack and depth <= stack[-1][1]:
            stack.pop()


def directory(f, home, stack):
    """The directory the inline modules of stack put their files in."""
    d = home
    for i, (name, _, own) in enumerate(stack):
        d = os.path.normpath(os.path.join(os.path.dirname(f) if i == 0 else d, own)) if own else os.path.join(d, name)
    return d
