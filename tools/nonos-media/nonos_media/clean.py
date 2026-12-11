# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The fields ffmpeg writes whatever its flags say, taken out of a file in
place, without moving a byte of media:

- MP4: the compressor name of each visual sample entry (32 bytes in
  stsd), which ffprobe reports as the stream `encoder`, is zeroed.
- Matroska: each SimpleTag named ENCODER becomes an EBML Void element of
  the same size, which every reader skips. MuxingApp and WritingApp stay:
  Matroska requires both; with the bitexact flags they read `Lavf`, with
  no version (meta.STRUCTURAL allows exactly that).

x264 also writes its version and options into the stream itself, an SEI
unit; the web preset drops SEI units with a bitstream filter (presets.py),
so nothing is left for this pass to find there."""

from pathlib import Path

VISUAL = {b"avc1", b"avc3", b"av01", b"hvc1", b"hev1", b"apch", b"ap4h", b"ap4x", b"mp4v"}
CONTAINERS = {b"moov", b"trak", b"mdia", b"minf", b"stbl"}
VOID = 0xEC


def _mp4(buf, start, end, hits):
    i = start
    while i + 8 <= end:
        size = int.from_bytes(buf[i:i + 4], "big")
        kind = bytes(buf[i + 4:i + 8])
        head = 8
        if size == 1:
            size, head = int.from_bytes(buf[i + 8:i + 16], "big"), 16
        elif size == 0:
            size = end - i
        if size < head:
            break
        if kind in CONTAINERS:
            _mp4(buf, i + head, i + size, hits)
        elif kind == b"stsd":
            j, n = i + head + 8, int.from_bytes(buf[i + head + 4:i + head + 8], "big")
            for _ in range(n):
                esize = int.from_bytes(buf[j:j + 4], "big")
                if bytes(buf[j + 4:j + 8]) in VISUAL:
                    # 8 header, 6 reserved, 2 index, 16 predefined, 4 size,
                    # 8 resolution, 4 reserved, 2 frame count: then 32 bytes.
                    at = j + 8 + 6 + 2 + 16 + 4 + 8 + 4 + 2
                    buf[at:at + 32] = bytes(32)
                    hits.append("mp4 compressor name")
                j += esize
        i += size


def _vint(b, i, mask=True):
    first, n = b[i], 1
    while n <= 8 and not first & (0x80 >> (n - 1)):
        n += 1
    v = first & ((0x80 >> (n - 1)) - 1) if mask else first
    for k in range(1, n):
        v = (v << 8) | b[i + k]
    return v, n


def _mkv(buf, start, end, hits):
    i = start
    while i < end:
        ident, n = _vint(buf, i, False)
        size, m = _vint(buf, i + n)
        head = n + m
        unknown = size == (1 << (7 * m)) - 1
        stop = end if unknown else i + head + size
        if ident in (0x18538067, 0x1254C367, 0x7373):  # Segment, Tags, Tag
            _mkv(buf, i + head, stop, hits)
        elif ident == 0x67C8:  # SimpleTag
            body = bytes(buf[i + head:stop])
            if b"\x45\xa3" in body[:4] and b"ENCODER" in body[:16]:
                # A one-byte ID (Void) and a size field as long as the old
                # ID and size together: the element keeps its length.
                width = head - 1
                buf[i] = VOID
                buf[i + 1:i + head] = ((1 << (7 * width)) | size).to_bytes(width, "big")
                buf[i + head:stop] = bytes(stop - i - head)
                hits.append("matroska ENCODER tag")
        i = stop


def clean(path):
    """Take the written-anyway fields out of `path`; what was taken."""
    path = Path(path)
    buf = bytearray(path.read_bytes())
    hits = []
    if bytes(buf[4:8]) == b"ftyp":
        _mp4(buf, 0, len(buf), hits)
    elif bytes(buf[:4]) == b"\x1a\x45\xdf\xa3":
        _mkv(buf, 0, len(buf), hits)
    if hits:
        path.write_bytes(bytes(buf))
    return hits
