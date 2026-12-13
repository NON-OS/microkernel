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
"""The runtime built from the pins and the gen_snapshot of the pinned SDK
are of one release, and a snapshot gen_snapshot wrote as assembly is one
the runtime takes: the version string gen_snapshot prints is the one the
runtime holds, the snapshot hash in the header of the snapshot is one the
runtime holds, and the features of the snapshot are those the build asks
for (product mode, x64, Linux, no compressed pointers)."""

import re
import struct

VERSION = re.compile(rb'\d+\.\d+\.\d+ \((?:stable|beta|dev|main|be)\) \([^()\n]+\) on "[a-z0-9_]+"')
QUAD = re.compile(r"\.quad 0x([0-9a-f]{16})$")
LABEL = "_kDartSnapshotData:"
MAGIC = b"\xf5\xf5\xdc\xdc"
# The header of a snapshot: the magic, its length and its kind (4, 8 and 8
# bytes), the snapshot hash (32 bytes) and the features, ended by a NUL.
HASH_AT, HASH_LEN = 20, 32
FEATURES = ("product", "x64", "linux", "no-compressed-pointers")


def sdk_version(text):
    """The version of `gen_snapshot --version`, None when it prints none."""
    m = re.fullmatch(r"Dart SDK version: (.+)", text.strip())
    return m.group(1) if m else None


def header(asm):
    """The snapshot hash and the features of the snapshot data in ASM."""
    lines = asm.split("\n")
    if LABEL not in lines:
        raise ValueError(f"no {LABEL[:-1]} in the assembly")
    data = b""
    for line in lines[lines.index(LABEL) + 1:]:
        m = QUAD.match(line)
        if not m or len(data) >= 512:
            break
        data += struct.pack("<Q", int(m.group(1), 16))
    if not data.startswith(MAGIC) or b"\0" not in data[HASH_AT + HASH_LEN:]:
        raise ValueError("the snapshot data has no header")
    found = data[HASH_AT:HASH_AT + HASH_LEN].decode("ascii", "replace")
    return found, data[HASH_AT + HASH_LEN:].split(b"\0")[0].decode("ascii", "replace").split()


def problems(gen_version, runtime, asm):
    """What keeps the snapshot of ASM from the runtime whose bytes are RUNTIME,
    given what gen_snapshot --version printed; an empty list when nothing."""
    bad = []
    want = sdk_version(gen_version)
    held = sorted({v.decode() for v in VERSION.findall(runtime)})
    if want is None:
        bad.append("gen_snapshot prints no version")
    elif held != [want]:
        bad.append(f"gen_snapshot is {want!r}, the runtime holds {held}")
    try:
        found, features = header(asm)
    except ValueError as e:
        return bad + [str(e)]
    if not re.fullmatch(r"[0-9a-f]{32}", found) or (found.encode() + b"\0") not in runtime:
        bad.append(f"the snapshot hash {found} is not one the runtime holds")
    for f in FEATURES:
        if f not in features:
            bad.append(f"the snapshot lacks the feature {f}: {' '.join(features)}")
    return bad


def read(paths):
    """The VERSION RUNTIME SNAPSHOT files as problems() takes them, or the
    problem of reading them."""
    try:
        texts = [open(p, "rb").read() for p in paths]
        return [texts[0].decode(), texts[1], texts[2].decode()], []
    except (OSError, UnicodeDecodeError) as e:
        return None, [f"agree: {e}"]
