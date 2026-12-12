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
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The batches of go-std: each a list of packages built into one program
that the kernel loads, at most 16 MiB with its pack. batches.txt holds one
batch a paragraph, a package a line, in run order. plan() makes them in
import path order: a batch takes packages while the program still builds
and fits, tried a chunk at a time and halved on a refusal; a package that
does not build into a program alone is left out with the reason given."""

CHUNK = 8


def read(text):
    """The batches of a batches.txt, # comments and blank lines aside."""
    out, cur = [], []
    for line in text.splitlines() + [""]:
        line = line.split("#", 1)[0].strip()
        if line:
            cur.append(line)
        elif cur:
            out.append(cur)
            cur = []
    return out


def write(batches):
    return "\n".join("\n".join(b) + "\n" for b in batches)


def plan(paths, fits, chunk=CHUNK):
    """(batches, [(path, why)]). fits(list) answers None when the list
    builds into one program that fits, else the reason it does not."""
    batches, left, cur, i = [], [], [], 0
    while i < len(paths):
        n = min(chunk, len(paths) - i)
        while n and fits(cur + paths[i:i + n]) is not None:
            n //= 2
        if n:
            cur += paths[i:i + n]
            i += n
            continue
        if cur:
            batches.append(cur)
            cur = []
            continue
        left.append((paths[i], fits([paths[i]])))
        i += 1
    if cur:
        batches.append(cur)
    return batches, left
