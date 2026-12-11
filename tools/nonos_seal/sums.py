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

"""The image sums of a seal: IMAGE-SHA256SUMS and IMAGE-BLAKE3SUMS beside
nonos.img and nonos.iso, one line per file, its name relative to the
directory, in the formats `sha256sum -c` and `b3sum -c` read. The release
notes tell users to check the published image with them."""

import hashlib
import os
import subprocess

SHA256 = "IMAGE-SHA256SUMS"
BLAKE3 = "IMAGE-BLAKE3SUMS"


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def write(out, *images):
    """Write both sums files into `out` over `images`, each a file directly in
    `out`. SystemExit when one is elsewhere or missing, or b3sum fails, so a
    seal never ends without its sums. Returns the two paths."""
    names = []
    for path in images:
        if os.path.dirname(os.path.abspath(path)) != os.path.abspath(out) or not os.path.isfile(path):
            raise SystemExit(f"  image sums: {path} is not a file in {out}")
        names.append(os.path.basename(path))
    lines = "".join(f"{sha256(os.path.join(out, n))}  {n}\n" for n in names)
    b3 = subprocess.run(["b3sum", "--", *names], cwd=out, capture_output=True, text=True)
    if b3.returncode != 0 or len(b3.stdout.splitlines()) != len(names):
        raise SystemExit(f"  image sums: b3sum failed: {b3.stderr.strip()}")
    paths = (os.path.join(out, SHA256), os.path.join(out, BLAKE3))
    for path, text in zip(paths, (lines, b3.stdout)):
        with open(path, "w") as f:
            f.write(text)
    return paths
