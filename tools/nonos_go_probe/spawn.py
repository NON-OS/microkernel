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
"""MkProcSpawn as the probe answers it: a signed program started as the
child of the caller from the bytes the caller hands over. The bounds are
those of the kernel (src/syscall/microkernel/capsule_load/bounds.rs and
kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs).
The probe checks no signature and reads no manifest: a child is started
with the capabilities of its parent, the most the kernel would allow it.
An image over the kernel bound is refused as the kernel refuses it,
unless the probe was told to lift that bound, and is noted either way.
A child is started in one step, so the bytes the spawns in flight hold
together (capsule_load/hold.rs) are never met here: the probe refuses no
spawn ENOMEM."""

import os
import struct

from . import image, program, tool_spawn
from .host_calls import value

ENOEXEC, EAGAIN, EACCES, EINVAL = 8, 11, 13, 22
ELF_MAX, RECORD_MAX, TRAILER_MAX, ARGS_MAX = 16 << 20, 64 << 10, 260 << 10, 4096
MAX_LIVE_CHILDREN, MAX_DEPTH = 64, 16
ROUTES = 0x33


def _depth(p):
    return 0 if p.parent is None else 1 + _depth(p.parent)


def spawn(m, t, a):
    mem = t.proc.mem
    f = struct.unpack("<QQQQQQIIIIII", mem.read(a[0], 72))
    (elf, _, _, _, _, args), (elf_len, cert_len, manifest_len, trailer_len, args_len, word) = f[:6], f[6:]
    if word & (tool_spawn.TOOL_FORM | tool_spawn.NAMED_FORM):
        return tool_spawn.spawn(m, t, (f[:6], f[6:]))
    if getattr(t.proc, "root", None) is not None:
        # A rooted process is refused every form but the tool form.
        return value(-tool_spawn.EPERM)
    if word & ~ROUTES or not 0 < args_len <= ARGS_MAX or elf_len == 0:
        return value(-EINVAL)
    if cert_len == 0:
        m.note(f"{t.proc.name}: a spawn with no certificate is not one the probe starts")
        return value(-EACCES)
    if not (cert_len <= RECORD_MAX and 0 < manifest_len <= RECORD_MAX and 0 < trailer_len <= TRAILER_MAX):
        return value(-EINVAL)
    block = mem.read(args, args_len)
    name = block.split(b"\x01\0")[-1].split(b"\0")[0].decode(errors="replace") or "child"
    if elf_len > ELF_MAX:
        m.note(f"spawn of {name}: an image of {elf_len} bytes is over the kernel bound of {ELF_MAX}")
        if not m.lift:
            return value(-EINVAL)
    live = sum(1 for p in m.procs.values() if p.parent is t.proc and p.code is None)
    if live >= MAX_LIVE_CHILDREN or _depth(t.proc) >= MAX_DEPTH:
        return value(-EAGAIN)
    path = os.path.join(m.work, f"image-{len(m.procs)}.elf")
    with open(path, "wb") as out:
        out.write(mem.read(elf, elf_len))
    os.chmod(path, 0o755)
    try:
        proc, thread = program.launch(path, name, block, t.proc.caps, t.proc)
    except image.Refused as why:
        m.note(f"spawn of {name}: {why}")
        return value(-ENOEXEC)
    m.adopt(proc, thread)
    return value(proc.pid)
