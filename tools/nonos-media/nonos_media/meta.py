# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""What a delivered file may say about itself: its title and its licence,
nothing else. Encodes drop every inherited field (presets.STRIP), write no
encoder name (presets.BITEXACT) and add the two (tags). check() reads a
file back with ffprobe and names each field beyond them; a PNG poster is
read chunk by chunk and may hold only the chunks that draw it. clean.py
takes out what ffmpeg writes in spite of the flags."""

import json
import struct
import subprocess
from pathlib import Path

# The fields a container writes for itself, with the only values allowed:
# the brand of an MP4 and its handler names say what the file is, not who
# or where made it.
STRUCTURAL = {
    "major_brand": None, "minor_version": None, "compatible_brands": None,
    "handler_name": {"VideoHandler", "SoundHandler", "SubtitleHandler"},
    "vendor_id": {"[0][0][0][0]", "apl0", "FFMP"},
    "language": {"und", "eng"},
    # Matroska requires MuxingApp and WritingApp; bitexact leaves the name
    # alone, no version. The stream length is the stream length.
    "encoder": {"Lavf"},
    "duration": None,
}
ALLOWED = {"title", "copyright", "license", "licence"}
# Text a film carries: no container fields; leaks.py reads its words.
TEXT = {".vtt", ".json", ".toml", ".steps", ".ass", ".md"}
PNG_CHUNKS = {b"IHDR", b"PLTE", b"IDAT", b"IEND", b"sRGB", b"gAMA", b"cHRM", b"pHYs", b"tRNS", b"sBIT"}


def tags(title, licence, container="mp4"):
    """The -metadata arguments for a file: its title and licence, under
    the key the container keeps (copyright in MP4 and QuickTime, LICENSE
    in Matroska)."""
    key = "LICENSE" if container in ("mkv", "webm") else "copyright"
    return ["-metadata", f"title={title}", "-metadata", f"{key}={licence}"]


def probe(path):
    out = subprocess.run(["ffprobe", "-v", "error", "-print_format", "json", "-show_format",
                          "-show_streams", "-show_chapters", "-show_programs", str(path)],
                         capture_output=True, text=True, check=True).stdout
    return json.loads(out)


def extra(info):
    """Each field of an ffprobe report that is neither allowed nor a
    structural field at an allowed value, as `where: key=value`."""
    out = []

    def scan(where, t):
        for k, v in (t or {}).items():
            key = k.lower()
            if key in ALLOWED:
                continue
            if key in STRUCTURAL and (STRUCTURAL[key] is None or v in STRUCTURAL[key]):
                continue
            out.append(f"{where}: {k}={v}")

    scan("format", info.get("format", {}).get("tags"))
    for s in info.get("streams", []):
        scan(f"stream {s.get('index')}", s.get("tags"))
    if info.get("chapters"):
        out.append(f"chapters: {len(info['chapters'])}")
    return out


def png_chunks(path):
    data = Path(path).read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"meta: {path} is not a PNG")
    i, names = 8, []
    while i < len(data):
        (n,) = struct.unpack(">I", data[i:i + 4])
        names.append(data[i + 4:i + 8])
        i += 12 + n
    return names


def check(path):
    """Every field `path` carries beyond its title and licence; empty when
    the file is clean."""
    path = Path(path)
    if path.suffix.lower() == ".png":
        return [f"png chunk {c.decode('latin-1')}" for c in png_chunks(path) if c not in PNG_CHUNKS]
    if path.suffix.lower() in TEXT:
        return []
    return extra(probe(path))


def titled(path):
    """The title and licence a file carries, read back."""
    t = {k.lower(): v for k, v in (probe(path).get("format", {}).get("tags") or {}).items()}
    return t.get("title"), t.get("copyright") or t.get("license")
