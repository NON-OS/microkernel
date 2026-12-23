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
"""The installer's brand assets, from the files the loader carries
(nonos-bootloader/assets): Geist cut to static Regular and Medium
TrueType (the toolkit's rasteriser reads static faces), JetBrains Mono, and
the logo with its wordmark (paper/logo/nonos-logo-white.svg) as 8-bit
coverage: "NXM1", width and height as u16 LE, then the bytes. Needs
fontTools, brotli, Pillow and rsvg-convert; the outputs are committed."""

import argparse
import io
import shutil
import struct
import subprocess

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from PIL import Image

LOADER = "../../../../nonos-bootloader/assets"


def geist(src, weight, out):
    font = TTFont(src)
    instantiateVariableFont(font, {"wght": weight}, inplace=True)
    font.flavor = None
    font.save(out)


def logo(svg, px, out):
    png = subprocess.run(["rsvg-convert", "-h", str(px), svg], check=True, capture_output=True).stdout
    a = Image.open(io.BytesIO(png)).getchannel("A")
    with open(out, "wb") as f:
        f.write(b"NXM1" + struct.pack("<HH", a.width, a.height) + a.tobytes())


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--loader", default=LOADER)
    a = ap.parse_args()
    for weight, name in ((400, "Regular"), (500, "Medium")):
        geist(f"{a.loader}/fonts/GeistVariable.woff2", weight, f"Geist-{name}.ttf")
    shutil.copy(f"{a.loader}/fonts/JetBrainsMono-Regular.ttf", "JetBrainsMono-Regular.ttf")
    logo("../../../../paper/logo/nonos-logo-white.svg", 132, "logo-132.nxm")


if __name__ == "__main__":
    main()
