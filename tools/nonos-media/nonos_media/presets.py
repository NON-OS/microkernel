# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Every encode the films use, as fixed ffmpeg arguments.

Capture: libx264rgb at qp 0, the ultrafast preset. It is lossless in RGB
and the one lossless encoder fast enough to keep up with 3840x2160 at 60
frames a second on a many-core host; it is transcoded to FFV1 at once.

Masters: FFV1 version 3 in Matroska, RGB, every frame a key frame and every
slice checksummed (master); ProRes 4444 with alpha in QuickTime for an
editor that wants it (prores4444).

Web: H.264 High and AV1 (libaom), two passes to an average bitrate with a
ceiling of 1.5 times it over a two second buffer, BT.709 limited range,
4:2:0, a key frame every two seconds; AAC-LC at 256 kb/s and 48 kHz.
Each raster has its own bitrate (WEB), in kb/s.

Every preset fixes its thread count and sets the bitexact flags, so the
same input gives the same bytes on every run: the rebuild check of an edit
(edl.py) leans on that. x264 with frame threads does not repeat at an
average bitrate: its rate control predicts from frames still being coded,
so the result depends on timing. It runs sliced threads instead (each
frame split between the threads, frames in order) with the lookahead on
one thread, which repeats to the byte."""

THREADS = "8"
BITEXACT = ["-fflags", "+bitexact", "-flags:v", "+bitexact", "-flags:a", "+bitexact"]
STRIP = ["-map_metadata", "-1", "-map_chapters", "-1"]

# raster: (H.264 kb/s, AV1 kb/s)
WEB = {
    "3840x2160": (40_000, 18_000),
    "1920x1080": (12_000, 6_000),
    "1280x720": (5_000, 2_500),
    "1080x1920": (10_000, 5_000),
    "1080x1080": (8_000, 4_000),
}
AUDIO = ["-c:a", "aac", "-b:a", "256k", "-ar", "48000", "-ac", "2"]
BT709 = ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv"]
TO_709 = "scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_int,format=yuv420p"


# The clock of an x11grab take. ffmpeg's cfr grid starts on the first
# grabbed frame and repeats a frame when one comes half a period late or
# more. x11grab is never early, only late (it sleeps to each tick and
# stamps the frame when it wakes), so the first frame that comes half a
# period late re-seats the grid by one repeat, after which it tolerates a
# frame up to a period and a half late: the one repeated frame of every
# take, at whatever second that first late frame falls. Starting the grid
# a period earlier puts it there from frame 0, so a take has no repeat by
# its start alone. A frame later than that, or a stall, still repeats or
# drops and fails the take.
CLOCK = ["-vf", "setpts=PTS-1/(FRAME_RATE*TB)", "-fps_mode", "cfr"]


def capture(fps=60):
    return ["-c:v", "libx264rgb", "-preset", "ultrafast", "-qp", "0", "-g", str(fps),
            "-pix_fmt", "bgr0", "-threads", "0"]


def master():
    return ["-c:v", "ffv1", "-level", "3", "-g", "1", "-slices", "16", "-slicecrc", "1",
            "-pix_fmt", "bgr0", "-threads", THREADS, *BITEXACT]


def master_audio():
    # FLAC blocks of 4608 samples, the size older ffmpeg chose at 48 kHz. Newer
    # ffmpeg takes the frame the filter graph hands over, past the FLAC limit.
    return ["-c:a", "flac", "-ar", "48000", "-sample_fmt", "s32", "-frame_size", "4608"]


def prores4444():
    return ["-c:v", "prores_ks", "-profile:v", "4", "-vendor", "apl0", "-pix_fmt", "yuva444p10le",
            "-threads", THREADS, *BITEXACT]


def rate(raster, codec):
    """The average bitrate, kb/s, of a raster and codec (h264 or av1)."""
    if raster not in WEB:
        raise ValueError(f"presets: no web bitrate for {raster}; known: {', '.join(WEB)}")
    return WEB[raster][0 if codec == "h264" else 1]


def video(codec, raster, fps=60, passno=1, log="pass"):
    """One pass of a web encode, video only."""
    kbps = rate(raster, codec)
    gop = str(2 * fps)
    common = ["-b:v", f"{kbps}k", "-maxrate", f"{kbps * 3 // 2}k", "-bufsize", f"{kbps * 2}k",
              "-g", gop, "-pass", str(passno), "-passlogfile", log, "-threads", THREADS, *BT709]
    if codec == "h264":
        return ["-c:v", "libx264", "-profile:v", "high", "-preset", "slow", "-keyint_min", gop,
                "-sc_threshold", "0", "-x264-params", "sliced-threads=1:sync-lookahead=0:lookahead-threads=1", *common]
    if codec == "av1":
        return ["-c:v", "libaom-av1", "-cpu-used", "4", "-row-mt", "1", "-tiles", "2x2",
                "-keyint_min", gop, *common]
    raise ValueError(f"presets: unknown codec {codec!r}")


def web(codec, raster, src, out, fps=60, audio=True, log="pass", tags=()):
    """The two ffmpeg command lines of a web encode, first pass then
    second; `tags` are the -metadata arguments meta.tags() gives."""
    vf = ["-vf", TO_709]
    first = ["ffmpeg", "-hide_banner", "-nostdin", "-y", "-i", str(src), *vf,
             *video(codec, raster, fps, 1, log), "-an", "-f", "null", "-"]
    sound = AUDIO if audio else ["-an"]
    # x264 writes its version and options into an SEI unit; none leave.
    sei = ["-bsf:v", "filter_units=remove_types=6"] if codec == "h264" else []
    second = ["ffmpeg", "-hide_banner", "-nostdin", "-y", "-i", str(src), *vf,
              *video(codec, raster, fps, 2, log), *sei, *sound, *STRIP, *BITEXACT, *tags,
              "-movflags", "+faststart", str(out)]
    return [first, second]
