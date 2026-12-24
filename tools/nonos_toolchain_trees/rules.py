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
"""What every tree must be before tools/nonos_toolchain packs it, held on the
build host so a fault is named by its path and not found at boot:
directories and regular files alone, each name printable ASCII, the files
its toolchain needs, and each path short enough for vfs to open where it is
served, /toolchains/<name>/<path>. A vfs path request gives the length of
its path in one byte (userland/capsule_vfs/src/server/handlers/open.rs:38),
so a served path is at most 255 bytes, which the bundle format, at 256
bytes a path inside the bundle, does not hold by itself."""

import os
import shutil
import stat

TOOLCHAINS = "/toolchains"
SERVED_MAX = 255


class Refused(Exception):
    """A tree no bundle of its toolchain should be packed from, and why."""


def served(name, rel):
    """Where vfs serves `rel` of the bundle `name`."""
    return f"{TOOLCHAINS}/{name}/{rel}"


def printable(rel):
    return all(0x20 < ord(c) < 0x7f for c in rel)


def walk(tree):
    """(path, is_dir, size) of every entry under `tree`, by sorted path. A
    link is refused, never followed: a bundle holds no link, and a second
    name would ship its bytes twice."""
    out, pending = [], [""]
    while pending:
        rel_dir = pending.pop()
        with os.scandir(os.path.join(tree, rel_dir)) as it:
            for e in it:
                rel = f"{rel_dir}/{e.name}" if rel_dir else e.name
                if not printable(e.name):
                    raise Refused(f"{rel!r}: a name that is not printable ASCII")
                mode = os.lstat(e.path).st_mode
                if stat.S_ISDIR(mode):
                    out.append((rel, True, 0))
                    pending.append(rel)
                elif stat.S_ISREG(mode):
                    out.append((rel, False, os.lstat(e.path).st_size))
                else:
                    raise Refused(f"{rel}: {'a link' if stat.S_ISLNK(mode) else 'not a file'}")
    return sorted(out)


def check(name, tree, needs):
    """(files, bytes, longest served path) of `tree` as the bundle `name`,
    or Refused naming the first path vfs could not open or the first
    file of `needs` the tree lacks."""
    if not os.path.isdir(tree):
        raise Refused(f"{tree}: no tree")
    entries = walk(tree)
    files = {rel for rel, is_dir, _ in entries if not is_dir}
    for rel, _, _ in entries:
        if len(served(name, rel)) > SERVED_MAX:
            raise Refused(f"{served(name, rel)}: past the {SERVED_MAX} bytes of a vfs path")
    for rel in needs:
        if rel not in files:
            raise Refused(f"{tree}: no {rel}, which the {name} toolchain needs")
    longest = max((len(served(name, rel)) for rel, _, _ in entries), default=0)
    return len(files), sum(size for _, _, size in entries), longest


def fresh(out):
    """`out` made empty and new: a tree already there is never merged into
    or removed, since a file a former lay left would ship unasked."""
    if os.path.lexists(out):
        raise Refused(f"{out}: already there; give a new directory")
    os.makedirs(out)


def put(src, out, rel, dest=None):
    """The file `rel` of `src` copied to `dest` (else `rel`) of `out`, a
    program when any execute bit is set, as the packer reads it."""
    to = os.path.join(out, dest or rel)
    os.makedirs(os.path.dirname(to), exist_ok=True)
    shutil.copyfile(os.path.join(src, rel), to)
    run = os.stat(os.path.join(src, rel)).st_mode & 0o111
    os.chmod(to, 0o755 if run else 0o644)


def copy(src, out):
    """Every directory and file of `src` laid under a fresh `out`."""
    entries = walk(src)
    fresh(out)
    for rel, is_dir, _ in entries:
        if is_dir:
            os.makedirs(os.path.join(out, rel), exist_ok=True)
        else:
            put(src, out, rel)
