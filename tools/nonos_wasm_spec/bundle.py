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
"""The core spec suite as one file for a NONOS store: every core/*.json and
each module a "module" command loads, the rest (text modules, the modules of
assert_invalid and the like, which the driver never loads) left out.

The format, which userland/capsule_wasm_spec/src/bundle.rs reads: MAGIC,
then per file, in name order, the length of its name (u32, little-endian), the
name, its length (u32, little-endian) and its bytes."""

import json
import os
import struct

MAGIC = b"NONOS-WASM-SPEC 1\n"


def files(core):
    """{name: bytes} for every file the bundle carries."""
    out = {}
    for name in sorted(os.listdir(core)):
        if not name.endswith(".json"):
            continue
        with open(os.path.join(core, name), "rb") as f:
            raw = f.read()
        out[name] = raw
        for cmd in json.loads(raw)["commands"]:
            if cmd["type"] == "module":
                module = cmd["filename"]
                if os.path.basename(module) != module:
                    raise ValueError(f"{name}: module {module!r} is not a file beside it")
                with open(os.path.join(core, module), "rb") as f:
                    out[module] = f.read()
    return out


def pack(found):
    parts = [MAGIC]
    for name in sorted(found):
        key = name.encode("utf-8")
        parts += [struct.pack("<I", len(key)), key, struct.pack("<I", len(found[name])), found[name]]
    return b"".join(parts)


def unpack(blob):
    if not blob.startswith(MAGIC):
        raise ValueError("not a spec bundle")
    out, at = {}, len(MAGIC)
    while at < len(blob):
        (n,) = struct.unpack_from("<I", blob, at)
        name = blob[at + 4:at + 4 + n].decode("utf-8")
        at += 4 + n
        (size,) = struct.unpack_from("<I", blob, at)
        out[name] = blob[at + 4:at + 4 + size]
        at += 4 + size
        if at > len(blob):
            raise ValueError(f"{name}: cut short")
    return out


def write(core, out):
    blob = pack(files(core))
    with open(out + ".part", "wb") as f:
        f.write(blob)
    os.replace(out + ".part", out)
    return blob
