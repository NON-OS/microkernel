#!/usr/bin/env python3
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

"""Times one boot to the City: from the launch of a boot command to the first
frame after the first display flush that is not dark, and to the first frame
that then holds still.

It runs the boot command it is given, so the clock starts when QEMU does, and
reads the serial log and the QMP socket that command writes. Dark has the
meaning the selftest gives it (tools/nonos_selftest/frame.py), so a boot this
tool times is a boot the BOOT row would also pass. It judges nothing else: a
frame that is lit but wrong is for the screenshot kept beside the result."""

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
sys.path.insert(0, ROOT)
from tools.nonos_selftest import frame, qmp  # noqa: E402

FLUSHED = re.compile(r"\b(display_flush_first|virtio_gpu_flush_first)\b")
# Seconds a lit screen is watched for stillness before the boot is let go: the
# row is timed at the first lit frame, and stillness is reported beside it.
SETTLE = 30.0


class Watch:
    """The state of one boot, fed one poll at a time so tests drive it."""

    def __init__(self, t0, mark=FLUSHED):
        self.t0 = t0
        self.mark = mark
        self.flush = None
        self.lit = None
        self.still = None
        self.last = None

    def serial(self, text, now):
        if self.flush is None and self.mark.search(text):
            self.flush = now - self.t0

    def capture(self, data, now):
        """Record one screendump; True once the City is lit and holds still."""
        if self.flush is None or frame.dark(data):
            self.last = None
            return False
        digest = hashlib.sha256(data).digest()
        if self.lit is None:
            self.lit = now - self.t0
        elif digest == self.last and self.still is None:
            self.still = now - self.t0
        self.last = digest
        return self.still is not None

    def result(self):
        return {"first_flush_s": self.flush, "city_lit_s": self.lit, "city_still_s": self.still}


def read_from(path, offset):
    try:
        with open(path, "rb") as f:
            f.seek(offset)
            chunk = f.read()
    except OSError:
        return "", offset
    return chunk.decode("utf-8", "replace"), offset + len(chunk)


def run(cmd, serial, sock, shot, poll, deadline, mark=FLUSHED):
    t0 = time.monotonic()
    proc = subprocess.Popen(cmd)
    # Start reading where the log ends now: a file left by an earlier boot is
    # not this boot.
    offset = os.path.getsize(serial) if os.path.exists(serial) else 0
    w, tail = Watch(t0, mark), ""
    try:
        while time.monotonic() - t0 < deadline and proc.poll() is None:
            time.sleep(poll)
            text, offset = read_from(serial, offset)
            tail = (tail + text)[-4096:]
            w.serial(tail, time.monotonic())
            if w.flush is None:
                continue
            try:
                qmp.screendump(sock, shot)
                with open(shot, "rb") as f:
                    data = f.read()
            except (OSError, RuntimeError, ValueError):
                continue
            now = time.monotonic()
            if w.capture(data, now) or (w.lit is not None and now - t0 - w.lit > SETTLE):
                break
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=30)
        except subprocess.TimeoutExpired:
            proc.kill()
    out = w.result()
    out["deadline_s"] = deadline
    out["verdict"] = "reached" if out["city_lit_s"] is not None else "not reached"
    return out


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--serial", required=True, help="serial log the boot command writes")
    ap.add_argument("--qmp", default=os.path.join(ROOT, qmp.QMP_SOCK))
    ap.add_argument("--shot", required=True, help="where the last capture is kept")
    ap.add_argument("--poll", type=float, default=0.5, help="seconds between polls")
    ap.add_argument("--deadline", type=float, default=600.0, help="seconds before giving up")
    ap.add_argument("--mark", default=FLUSHED.pattern,
                    help="serial pattern after which frames count; a Linux guest names its own")
    ap.add_argument("cmd", nargs=argparse.REMAINDER, help="-- then the boot command")
    a = ap.parse_args(argv)
    cmd = a.cmd[1:] if a.cmd[:1] == ["--"] else a.cmd
    if not cmd:
        ap.error("no boot command after --")
    out = run(cmd, a.serial, a.qmp, a.shot, a.poll, a.deadline, re.compile(a.mark))
    out["command"] = cmd
    json.dump(out, sys.stdout, indent=2)
    sys.stdout.write("\n")
    return 0 if out["verdict"] == "reached" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
