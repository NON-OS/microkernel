# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""A second screen filmed beside the guest, on the same clock: a browser
on the host showing a page the guest pointed at, for a film that checks
the machine from outside it (proven software: the verifier, any browser).

The companion is its own Xvfb display at the master raster with its own
lossless grab (companion.mkv), started while the guest is filmed. The
wall time each grab began is kept, so the edit lines the two up to the
frame (take.json: companion_offset, in frames). The browser runs in kiosk
mode with a throwaway profile: no address bar, no tabs, no window
decoration, nothing of the host on screen but the page.

Steps a scene may take for it:

    qr:              read the QR code on the guest screen now (a screendump
                     decoded by zbarimg) and open its address in the browser
    browse:URL       open URL in the browser
    flip:PATH:OFFSET flip the lowest bit of the byte at OFFSET in PATH (a
                     file under the take folder, such as a proof the
                     verifier reads), so a check that passed now fails
    strip:           read the code on the kernel consent strip and type it
                     with Enter (strip.py); needs no companion display
    button:          click the primary button of the prompt on screen
                     (button.py); needs no companion display

An address from a QR code must be http or https and is checked by
leaks.scan like every other text before it is opened."""

import os
import shutil
import subprocess
import tempfile
import time
from pathlib import Path

from . import button, leaks, presets, strip

BROWSERS = ("chromium", "chromium-browser", "google-chrome")


def browser():
    """The browser binary: NONOS_MEDIA_BROWSER, else the first on PATH."""
    named = os.environ.get("NONOS_MEDIA_BROWSER")
    if named:
        return named
    for b in BROWSERS:
        if shutil.which(b):
            return shutil.which(b)
    raise RuntimeError("companion: no browser; set NONOS_MEDIA_BROWSER")


def decode(png):
    """The text of the first QR code in a picture, by zbarimg."""
    r = subprocess.run(["zbarimg", "--quiet", "--raw", "-Sdisable", "-Sqrcode.enable", str(png)],
                       capture_output=True, text=True)
    lines = [l.strip() for l in r.stdout.splitlines() if l.strip()]
    if r.returncode != 0 or not lines:
        raise ValueError(f"companion: no QR code in {png}")
    return lines[0]


def checked_url(text):
    """A decoded address, refused unless http(s) and free of leaks."""
    if not text.startswith(("https://", "http://")):
        raise ValueError(f"companion: the QR code holds no web address: {text[:60]!r}")
    found = leaks.scan(text, "qr")
    if found:
        raise ValueError(f"companion: the address would leak {found}")
    return text


def flip(path, offset):
    """Flip the lowest bit of the byte at `offset` in `path`; the byte
    before and after, for the take log."""
    data = bytearray(Path(path).read_bytes())
    before = data[offset]
    data[offset] ^= 0x01
    Path(path).write_bytes(bytes(data))
    return before, data[offset]


def browser_cmd(url, size, profile):
    w, h = size
    return [browser(), "--kiosk", "--no-first-run", "--no-default-browser-check", "--disable-infobars",
            "--noerrdialogs", "--disable-translate", "--disable-features=Translate",
            f"--user-data-dir={profile}", f"--window-size={w},{h}", "--window-position=0,0", url]


class Companion:
    """The companion display, its grab and its browser."""

    def __init__(self, out, size, fps=60):
        self.out, self.size, self.fps = Path(out), size, fps
        self.profile = tempfile.mkdtemp(prefix="companion-")
        self.web = None

    def start(self):
        from nonos_drive import record
        self.display, self.xvfb = record.xvfb(open(self.out / "companion-xvfb.log", "w"))
        w, h = self.size
        cmd = ["ffmpeg", "-hide_banner", "-nostats", "-y", "-progress", str(self.out / "companion.progress"),
               "-f", "x11grab", "-framerate", str(self.fps), "-video_size", f"{w}x{h}", "-draw_mouse", "0",
               "-thread_queue_size", "4096", "-i", f":{self.display}", *presets.capture(self.fps),
               "-fps_mode", "cfr", *presets.STRIP, str(self.out / "companion-grab.mkv")]
        self.ffmpeg = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=open(self.out / "companion-ffmpeg.log", "w"),
                                       stderr=subprocess.STDOUT)
        self.started = time.time()
        return self

    def open(self, url):
        from nonos_drive import record
        if self.web is not None:
            record.stop(self.web)
        self.web = subprocess.Popen(browser_cmd(url, self.size, self.profile), env=record.display_env(self.display),
                                    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def stop(self):
        from nonos_drive import record
        if self.web is not None:
            record.stop(self.web)
        try:
            self.ffmpeg.stdin.write(b"q")
            self.ffmpeg.stdin.close()
        except OSError:
            pass
        try:
            self.ffmpeg.wait(timeout=600)
        except subprocess.TimeoutExpired:
            record.stop(self.ffmpeg)
        record.stop(self.xvfb)
        shutil.rmtree(self.profile, ignore_errors=True)


def step(s, comp, q, out):
    """Take a companion step (qr:, browse:, flip:, strip:, button:); None
    when `s` is not one, else whether it happened."""
    kind, _, arg = s.partition(":")
    if kind == "strip":
        return strip.take(q)
    if kind == "button":
        return button.take(q, arg)
    if kind not in ("qr", "browse", "flip"):
        return None
    if comp is None:
        raise RuntimeError(f"companion: step {s!r} in a scene filmed without --companion")
    if kind == "qr":
        png = Path(out) / f"qr-{int(time.time() * 1000)}.png"
        q.shot(str(png))
        url = checked_url(decode(png))
        comp.open(url)
        print(f"  qr: opened the address the guest showed ({len(url)} characters)", flush=True)
    elif kind == "browse":
        comp.open(checked_url(arg))
    else:
        path, _, offset = arg.rpartition(":")
        target = (Path(out) / path).resolve()
        if Path(out).resolve() not in target.parents:
            raise RuntimeError(f"companion: flip:{path} is outside the take folder")
        before, after = flip(target, int(offset, 0))
        print(f"  flip {path} at {offset}: {before:#04x} -> {after:#04x}", flush=True)
    return True
