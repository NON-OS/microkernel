# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Makes the picture files of make menu in tools/nonos_menu/art, once, for the
people who draw it: `python3 tools/nonos_menu/make_art.py MARKS TEAL` takes a
folder of mark-4, -30, -62 and -100 pictures and the background light. Nobody
who builds or runs the menu needs it, nor the Pillow it reads them with."""

import json
import os
import struct
import sys
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "art")
FONT = os.path.join(HERE, "../../userland/assets/fonts/Geist-SemiBold.ttf")
INK = (10, 11, 13)
SIZE, BOX = 60, 96              # a title of 60 dots in three rows of 32
TEXT = "".join(map(chr, range(33, 127))) + "Øø’…"
MARKS, LARGE, LIGHT, CELLS = (4, 30, 62, 100), (1280, 720), (640, 360), (320, 180)


def chunk(name, body):
    return struct.pack(">I", len(body)) + name + body + struct.pack(">I", zlib.crc32(name + body))


def png(w, h, dots, palette, extra=b""):
    """A PNG of 256 colours with no filter and no words in it."""
    lines = b"".join(b"\0" + dots[y * w:(y + 1) * w] for y in range(h))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 3, 0, 0, 0)) + chunk(b"PLTE", palette) + extra
            + chunk(b"IDAT", zlib.compress(lines, 9)) + chunk(b"IEND", b""))


def write(name, data):
    with open(os.path.join(OUT, name + ".png"), "wb") as f:
        f.write(data)
    print(name, len(data))


def shaded(image):
    """The left side and the foot towards the ink, where the words are."""
    from PIL import Image, ImageChops
    w, h = image.size
    line = bytes(round(255 * min(1, max(.34, .34 + (x / (w - 1) - .18) / .42))) for x in range(w))
    foot = b"".join(bytes([round(255 * (1 - .72 * min(1, max(0, (y / (h - 1) - .84) / .07))))]) * w for y in range(h))
    light = ImageChops.multiply(Image.frombytes("L", (w, h), line * h), Image.frombytes("L", (w, h), foot))
    return Image.composite(image, Image.new("RGB", image.size, INK), light)


def picture(image, name, size):
    from PIL import Image
    p = image.resize(size, Image.LANCZOS).quantize(256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG)
    palette = bytes(p.getpalette() or ())[:768]
    write(name, png(*size, p.tobytes(), palette + bytes(768 - len(palette))))


def letters():
    """Every letter of a title side by side, each dot the ink it has, and
    their widths and the space two of them share."""
    from PIL import Image, ImageDraw, ImageFont
    font = ImageFont.truetype(FONT, SIZE)
    pad, x, at, wide = 4, 0, {}, {" ": round(font.getlength(" "))}
    for ch in TEXT:
        w = round(font.getlength(ch))
        at[ch], wide[ch] = x, w
        x += w + 2 * pad
    sheet = Image.new("L", (x, BOX))
    draw = ImageDraw.Draw(sheet)
    for ch in TEXT:
        draw.text((at[ch] + pad, 0), ch, font=font, fill=255)
    kern = {a + b: k for a in wide for b in wide if (k := round(font.getlength(a + b) - font.getlength(a) - font.getlength(b)))}
    dots = bytes(v // 17 * 17 for v in sheet.tobytes())         # 16 steps are smooth enough
    write("letters", png(x, BOX, dots, bytes(768), chunk(b"tRNS", bytes(range(256)))))
    with open(os.path.join(OUT, "letters.json"), "w", encoding="utf-8") as f:
        json.dump({"pad": pad, "at": at, "wide": wide, "kern": kern}, f, ensure_ascii=False, separators=(",", ":"), sort_keys=True)
        f.write("\n")


def main(folder, teal):
    from PIL import Image
    os.makedirs(OUT, exist_ok=True)
    for n in MARKS:
        found = next(f for f in sorted(os.listdir(folder)) if f.rsplit(".", 1)[0].endswith(f"{n:03d}"))
        image = shaded(Image.open(os.path.join(folder, found)).convert("RGB"))
        picture(image, f"mark-{n}", LARGE)
        picture(image, f"mark-{n}-cells", CELLS)
    light = Image.open(teal).convert("RGB")
    picture(light, "teal", LIGHT)
    picture(light, "teal-cells", CELLS)
    letters()


if __name__ == "__main__":
    main(*sys.argv[1:3])
