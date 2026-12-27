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

"""`nonos-linux-pack unpack IMAGE DIR`: an app image laid out as a tree, to
try its programs on a Linux host (chroot) before it is listed. Each member
is held to the digest its row gives, inflated, and its tar written under
DIR; a file the image carries in pieces (image_pieces.py) is put together
from them at their offsets, and held to the digest its pieces name. The
image's own measurement is not checked here: that is the chunk list's."""

import io
import lzma
import struct
import sys
import tarfile
from pathlib import Path

from nonos_market_catalogue import tarpiece

from .image_format import HEADER_LEN, IMAGE_MAGIC, MEMBER_LEN, XZ
from .image_hash import digest


def members(image: bytes) -> list:
    """[(name, tar)] of `image`, each held to its digest, or ValueError."""
    magic, _version, _, count, _, names_len, _, total = struct.unpack_from("<8sHHHHII Q", image)
    if magic != IMAGE_MAGIC or total != len(image):
        raise ValueError("not a whole NONOS app image")
    rows = [struct.unpack_from("<QQHBB12x32s", image, HEADER_LEN + MEMBER_LEN * i) for i in range(count)]
    at = HEADER_LEN + MEMBER_LEN * count
    names = []
    for stored, raw, name_len, codec, _listed, want in rows:
        names.append(image[at:at + name_len])
        at += name_len
    out = []
    for name, (stored, raw, _, codec, _, want) in zip(names, rows):
        body = image[at:at + stored]
        at += stored
        tar = lzma.decompress(body) if codec == XZ else body
        if len(tar) != raw or digest(tar) != want:
            raise ValueError(f"{name.decode(errors='replace')}: not the member its row names")
        out.append((name.decode(), tar))
    return out


def unpack(image: bytes, into: Path) -> int:
    """Write every member's files under `into`; how many members."""
    into.mkdir(parents=True, exist_ok=True)
    pieces = {}
    parts = members(image)
    for _, tar in parts:
        with tarfile.open(fileobj=io.BytesIO(tar)) as t:
            plain = []
            for m in t.getmembers():
                value = m.pax_headers.get(tarpiece.KEY.decode())
                if value is None:
                    plain.append(m)
                    continue
                p = tarpiece.read(value.encode())
                if p is None:
                    raise ValueError(f"{m.name}: a piece record that does not read")
                pieces.setdefault(m.name, (p, bytearray(p.whole)))[1][p.at:p.at + m.size] = t.extractfile(m).read()
            t.extractall(into, members=plain, filter="fully_trusted")
    for name, (p, whole) in pieces.items():
        if digest(bytes(whole))[:16] != p.id:
            raise ValueError(f"{name}: its pieces do not make the file they name")
        at = into / name.lstrip("/")
        at.parent.mkdir(parents=True, exist_ok=True)
        at.write_bytes(bytes(whole))
        at.chmod(0o755)
    return len(parts)


def main(argv) -> int:
    if len(argv) != 2:
        print("usage: nonos-linux-pack unpack IMAGE DIR", file=sys.stderr)
        return 2
    n = unpack(Path(argv[0]).read_bytes(), Path(argv[1]))
    print(f"nonos-linux-pack unpack: {n} members into {argv[1]}")
    return 0
