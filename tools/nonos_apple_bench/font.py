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
"""The boot log font, read from the source of the kernel.

Both consoles that draw on the panel use it, the stage at twice its size and
the kernel at the same scale on a panel this wide, so a glyph on the panel
names its character exactly.
"""

import re
from pathlib import Path

FONT = Path(__file__).resolve().parents[2] / "src/sys/boot_log/font"
ARM = re.compile(r"b'(\\?.)' => \[([^\]]+)\]")
OSLASH = re.compile(r"fn get_oslash\(\) -> \[u8; 16\] \{\s*\[([^\]]+)\]")


def _bitmap(text):
    if text.strip() == "0; 16":
        return bytes(16)
    glyph = bytes(int(v, 0) for v in text.split(",") if v.strip())
    if len(glyph) != 16:
        raise ValueError(f"a glyph of {len(glyph)} rows")
    return glyph


def glyphs(folder=FONT):
    """Character of each glyph. Two characters drawn alike are an error,
    since the panel could not tell them apart."""
    out = {}
    for path in sorted(folder.glob("*.rs")):
        text = path.read_text()
        found = [(m[1][-1], m[2]) for m in ARM.finditer(text)]
        found += [("\u00d8", m[1]) for m in OSLASH.finditer(text)]
        for char, rows in found:
            glyph = _bitmap(rows)
            if out.setdefault(glyph, char) != char:
                raise ValueError(f"{out[glyph]!r} and {char!r} are drawn alike")
    if len(out) < 90:
        raise ValueError(f"only {len(out)} glyphs in {folder}")
    return out
