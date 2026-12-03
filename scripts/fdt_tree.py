#!/usr/bin/env python3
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
"""A flattened device tree read into nodes and written back, for the boot
checks that hand the kernel a tree QEMU would not make itself.

Only what a check needs: nodes with their properties in order, the
reservation map kept as it was, and a blob written back at version 17 with
its strings shared. Property values stay bytes; `cells` and `strings` make
the common ones.
"""

import struct

MAGIC = 0xD00DFEED
BEGIN_NODE, END_NODE, PROP, NOP, END = 1, 2, 3, 4, 9


class Node:
    def __init__(self, name, props=None, children=None):
        self.name = name
        self.props = props if props is not None else []
        self.children = children if children is not None else []

    def get(self, name):
        return next((v for n, v in self.props if n == name), None)

    def set(self, name, value):
        for i, (n, _) in enumerate(self.props):
            if n == name:
                self.props[i] = (name, value)
                return
        self.props.append((name, value))

    def walk(self):
        yield self
        for child in self.children:
            yield from child.walk()


def cells(*values):
    return b"".join(struct.pack(">I", v) for v in values)


def strings(*values):
    return b"".join(v.encode() + b"\0" for v in values)


def compatible(node):
    raw = node.get("compatible") or b""
    return [s.decode() for s in raw.split(b"\0") if s]


def _pad4(n):
    return (n + 3) & ~3


def parse(blob):
    """The tree and the reservation map of `blob`."""
    (magic, total, off_struct, off_strings, off_rsv, _version, _last,
     _boot_cpu, size_strings, size_struct) = struct.unpack_from(">10I", blob)
    if magic != MAGIC or total > len(blob):
        raise ValueError("not a device tree, or one cut short")
    strtab = blob[off_strings:off_strings + size_strings]
    rsv = []
    at = off_rsv
    while True:
        base, size = struct.unpack_from(">QQ", blob, at)
        at += 16
        if base == 0 and size == 0:
            break
        rsv.append((base, size))
    stack, root = [], None
    at, end = off_struct, off_struct + size_struct
    while at < end:
        (token,) = struct.unpack_from(">I", blob, at)
        at += 4
        if token == BEGIN_NODE:
            stop = blob.index(b"\0", at)
            node = Node(blob[at:stop].decode())
            at = _pad4(stop + 1)
            if stack:
                stack[-1].children.append(node)
            else:
                root = node
            stack.append(node)
        elif token == END_NODE:
            stack.pop()
        elif token == PROP:
            length, name_off = struct.unpack_from(">II", blob, at)
            at += 8
            name = strtab[name_off:strtab.index(b"\0", name_off)].decode()
            stack[-1].props.append((name, bytes(blob[at:at + length])))
            at = _pad4(at + length)
        elif token == NOP:
            continue
        elif token == END:
            break
        else:
            raise ValueError(f"unknown structure token {token:#x}")
    if root is None or stack:
        raise ValueError("the structure block does not close")
    return root, rsv


def build(root, rsv=()):
    """`root` as a version 17 blob, every property name stored once."""
    strtab, offsets = bytearray(), {}
    out = bytearray()

    def name_offset(name):
        if name not in offsets:
            offsets[name] = len(strtab)
            strtab.extend(name.encode() + b"\0")
        return offsets[name]

    def emit(node):
        out.extend(struct.pack(">I", BEGIN_NODE))
        name = node.name.encode() + b"\0"
        out.extend(name + b"\0" * (_pad4(len(name)) - len(name)))
        for name, value in node.props:
            out.extend(struct.pack(">III", PROP, len(value), name_offset(name)))
            out.extend(value + b"\0" * (_pad4(len(value)) - len(value)))
        for child in node.children:
            emit(child)
        out.extend(struct.pack(">I", END_NODE))

    emit(root)
    out.extend(struct.pack(">I", END))
    rsvmap = b"".join(struct.pack(">QQ", b, s) for b, s in rsv) + struct.pack(">QQ", 0, 0)
    off_rsv = 40
    off_struct = off_rsv + len(rsvmap)
    off_strings = off_struct + len(out)
    total = off_strings + len(strtab)
    header = struct.pack(">10I", MAGIC, total, off_struct, off_strings, off_rsv, 17, 16, 0,
                         len(strtab), len(out))
    return header + rsvmap + bytes(out) + bytes(strtab)
