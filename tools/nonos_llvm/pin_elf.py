# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Small programs linked by ld.lld and changed in their section headers,
for the tests of the pin table (adr/0008) that try to make the native
check decode bytes other than those the kernel maps."""

import struct
from pathlib import Path

from nonos_llvm.test_dev_probe_build import run

TARGET = {"x86_64": [], "aarch64": ["--target=aarch64-linux-gnu"]}


def link(tmp, name, text, arch="x86_64", *flags):
    """tmp/name, the assembly text linked as a static PIE for arch."""
    (Path(tmp) / f"{name}.s").write_text(text)
    run("clang", *TARGET[arch], "-c", Path(tmp) / f"{name}.s", "-o", Path(tmp) / f"{name}.o", check=True)
    run("ld.lld", "-pie", "--no-dynamic-linker", *flags, Path(tmp) / f"{name}.o", "-o", Path(tmp) / name, check=True)
    return Path(tmp) / name


def symbol(exe, name):
    """The address of the symbol name of exe."""
    rows = [line.split() for line in run("llvm-nm", exe, check=True).stdout.splitlines()]
    return next(int(row[0], 16) for row in rows if row[-1] == name)


def function(exe, name):
    """The bytes of the function name of exe, as llvm-objdump prints them."""
    dis = run("llvm-objdump", "-d", f"--disassemble-symbols={name}", exe, check=True).stdout
    rows = [line.split(":", 1)[1].split("\t")[0] for line in dis.splitlines() if line.startswith(" ") and "\t" in line]
    return bytes.fromhex("".join(rows).replace(" ", ""))


def headers(data):
    """{name: (byte of its header, addr, offset, size)} of each section."""
    shoff, = struct.unpack_from("<Q", data, 0x28)
    count, names = struct.unpack_from("<HH", data, 0x3C)
    strtab = struct.unpack_from("<Q", data, shoff + 64 * names + 24)[0]
    out = {}
    for i in range(count):
        at = shoff + 64 * i
        start = strtab + struct.unpack_from("<I", data, at)[0]
        name = bytes(data[start:data.index(b"\0", start)]).decode()
        out[name] = (at, *struct.unpack_from("<QQQ", data, at + 16))
    return out


def changed(path, out, name, flags=None, kind=None, addr=None, offset=None, size=None):
    """path with the header of section name changed, as out."""
    data = bytearray(Path(path).read_bytes())
    at = headers(data)[name][0]
    for value, where, form in ((flags, 8, "<Q"), (kind, 4, "<I"), (addr, 16, "<Q"), (offset, 24, "<Q"), (size, 32, "<Q")):
        if value is not None:
            struct.pack_into(form, data, at + where, value)
    Path(out).write_bytes(data)
    return Path(out)


def added(path, out, name, code, addr, offset=None, flags="code,readonly"):
    """path with a section name of code that llvm-objdump prints at addr,
    read at offset if given, else where llvm-objcopy puts it, as out."""
    Path(f"{out}.bin").write_bytes(code)
    run("llvm-objcopy", "--add-section", f"{name}={out}.bin", "--set-section-flags", f"{name}={flags}",
        path, out, check=True)
    return changed(out, out, name, addr=addr, offset=offset)


def flipped(path, out, at):
    """path with its byte at at turned, as out."""
    data = bytearray(Path(path).read_bytes())
    data[at] ^= 0xFF
    Path(out).write_bytes(data)
    return Path(out)
