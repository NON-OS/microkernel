# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""tools/nonos-native-check run from a copy, for the tests of the pin table
(adr/0008): with a planted revert in one of its parts, and under mawk or
gawk, the two awks the check must run under (gawk as NONOS_GAWK names it,
else the one on the path)."""

import os
import shutil
import struct
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GAWK = os.environ.get("NONOS_GAWK") or shutil.which("gawk") or ""
AWKS = ["awk"] + (["gawk"] if GAWK and Path(GAWK).is_file() else [])
ARCHES = {62: "x86_64", 183: "aarch64"}


def copy(tmp, plant=None):
    """tmp/tools, the check and its parts, `plant` (FILE, NOW, BEFORE) put
    back to BEFORE, or a list of such; NOW must be in FILE once."""
    tools = Path(tmp) / "tools"
    shutil.rmtree(tools, ignore_errors=True)
    shutil.copytree(ROOT / "tools/nonos_native_check", tools / "nonos_native_check")
    shutil.copy(ROOT / "tools/nonos-native-check", tools)
    for path, now, before in [plant] if isinstance(plant, tuple) else plant or []:
        part = tools / ("nonos_native_check/" + path if path != "nonos-native-check" else path)
        text = part.read_text()
        if text.count(now) != 1:
            raise AssertionError(f"{now!r} is not once in {path}")
        part.write_text(text.replace(now, before))
    return tools


def check(tools, *args, awk="awk", env=None):
    """The check of `tools` run on args; with awk gawk, awk on the path is gawk."""
    env = {**os.environ, "NONOS_NATIVE_PROVED": "1", **(env or {})}
    if awk == "gawk":
        bind = Path(tools) / "gawk-bin"
        bind.mkdir(exist_ok=True)
        if not (bind / "awk").exists():
            (bind / "awk").symlink_to(GAWK)
        env["PATH"] = f"{bind}{os.pathsep}{env['PATH']}"
    return subprocess.run(["bash", str(Path(tools) / "nonos-native-check"), *map(str, args)],
                          capture_output=True, text=True, env=env)


def arch_of(data):
    return ARCHES.get(struct.unpack_from("<H", data, 18)[0], "x86_64")


def note_of(path):
    """(section header, note) of each SHT_NOTE note of the ELF at path, read
    with no tool of the check: the header (flags, offset, size) and the note
    (owner, type, descriptor)."""
    data = Path(path).read_bytes()
    shoff, = struct.unpack_from("<Q", data, 0x28)
    count, = struct.unpack_from("<H", data, 0x3C)
    out = []
    for i in range(count):
        _, kind, flags, _, off, size = struct.unpack_from("<IIQQQQ", data, shoff + 64 * i)
        at = off
        while kind == 7 and at < off + size:
            namesz, descsz, ntype = struct.unpack_from("<III", data, at)
            name = data[at + 12:at + 12 + namesz]
            start = at + 12 + (namesz + 3) // 4 * 4
            out.append(((flags, off, size), (name, ntype, data[start:start + descsz])))
            at = start + (descsz + 3) // 4 * 4
    return out


def loads_of(path):
    """(offset, filesz, vaddr, flags) of each PT_LOAD of the ELF at path."""
    data = Path(path).read_bytes()
    phoff, = struct.unpack_from("<Q", data, 0x20)
    count, = struct.unpack_from("<H", data, 0x38)
    rows = [struct.unpack_from("<IIQQQQ", data, phoff + 56 * i) for i in range(count)]
    return [(off, filesz, vaddr, flags) for kind, flags, off, vaddr, _, filesz in rows if kind == 1]
