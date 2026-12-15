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
"""The tool and the named forms of MkProcSpawn, as a development kernel
answers them (src/syscall/microkernel/proc_spawn,
src/security/local_build): a rooted caller starts a child rooted strictly
below the child tree of its run, from the image bytes it sends (bit 9) or
from the image of a name in the pack of tools the kernel carries (bit 10).
Each form in its kernel order. The tool form: a malformed word EINVAL, a
caller with no root EPERM, a caller of a tree with a pack (a probe given
--pack) EPERM, then step 1. The named form: a caller with no root EPERM,
then a malformed word EINVAL, a root outside the child tree EINVAL, a name
outside the pack ENOENT, then step 1. Step 1: a fifth live child EAGAIN,
capabilities past the local ceiling or the caller EPERM, a root outside the
child tree EINVAL; then no arguments, or an image past its bound, EINVAL.
The probe stands a rooted caller for a tool its parent started."""

import os

from . import image, program
from .host_calls import value

TOOL_FORM, NAMED_FORM, STDIO = 1 << 9, 1 << 10, 0x3F
EPERM, ENOENT, ENOEXEC, EAGAIN, EINVAL = 1, 2, 8, 11, 22
ROOT_MAX, NAME_MAX, ELF_MAX, TOOL_CHILDREN = 4096, 32, 16 << 20, 4
LOCAL_CEILING = 0x1 | 0x8 | 0x10 | 0x40


def normal(path):
    """path with ".", ".." and empty parts gone, as rules_path.rs gives
    it, or None for a relative path or one that climbs above /."""
    if not path.startswith("/"):
        return None
    out = []
    for p in path.split("/"):
        if p == "..":
            if not out:
                return None
            out.pop()
        elif p not in ("", "."):
            out.append(p)
    return "/" + "/".join(out)


def child_root(run, asked):
    """The normal root asked, strictly below the child tree of the normal
    run, or None."""
    if run is None or any(b < 0x21 or b > 0x7E or b == 0x3D for b in asked):
        return None
    run, root = normal(run), normal(asked.decode())
    if run is None or root is None:
        return None
    return root if root.startswith(run.rstrip("/") + "/child/") else None


def well_formed(word, form, cert_len, manifest_len, trailer_len, elf_len, most):
    if word & ~(form | STDIO) or (word & STDIO) >> 4 > 1 or cert_len or trailer_len:
        return False
    return 0 < manifest_len <= ROOT_MAX and 0 < elf_len <= most


def step_one(m, proc, requested, root):
    """The errno of step 1 for a root asked, or None."""
    if sum(1 for p in m.procs.values() if p.parent is proc and p.code is None) >= TOOL_CHILDREN:
        return EAGAIN
    if requested & ~(LOCAL_CEILING & proc.caps):
        return EPERM
    return EINVAL if child_root(proc.root, root) is None else None


def spawn(m, t, f):
    """f: the fields of the request, as spawn.py reads them."""
    (elf, _, man, _, requested, args), (elf_len, cert_len, man_len, tr_len, args_len, word) = f
    proc, named = t.proc, bool(word & NAMED_FORM)
    form, most = (NAMED_FORM, NAME_MAX) if named else (TOOL_FORM, ELF_MAX)
    formed = well_formed(word, form, cert_len, man_len, tr_len, elf_len, most if named else 1 << 32)
    gate = [(proc.root is None, EPERM), (not formed, EINVAL)]
    for refused, errno in gate if named else gate[::-1] + [(bool(m.pack), EPERM)]:
        if refused:
            return m.note(f"spawn refused: errno {errno}") or value(-errno)
    asked = proc.mem.read(man, man_len)
    path = None
    if named:
        if child_root(proc.root, asked) is None:
            return value(-EINVAL)
        blob = proc.mem.read(elf, elf_len)
        path = m.pack.get(blob.decode(errors="replace"))
        if path is None:
            m.note(f"named start of {blob!r}: no image of that name in the pack")
            return value(-ENOENT)
    errno = step_one(m, proc, requested, asked)
    if errno:
        return value(-errno)
    if args_len == 0 or elf_len > most:
        return value(-EINVAL)
    root = child_root(proc.root, asked)
    if not named:
        blob = proc.mem.read(elf, elf_len)
        path = os.path.join(m.work, f"image-{len(m.procs)}.elf")
        with open(path, "wb") as out:
            out.write(blob)
    block = proc.mem.read(args, args_len)
    name = block.split(b"\x01\0")[-1].split(b"\0")[0].decode(errors="replace") or "child"
    try:
        child, thread = program.launch(path, name, block, requested, proc)
    except image.Refused as why:
        m.note(f"spawn of {name}: {why}")
        return value(-ENOEXEC)
    child.root = root
    what = f"image={blob.decode()} " if named else ""
    m.note(f"[TOOL-START] {what}root={root}")
    m.adopt(child, thread)
    return value(child.pid)
