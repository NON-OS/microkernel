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
"""Look at the GNOME OS install image as it boots, before any timing exists:
the image under KVM with UEFI, the QEMU settings of the other guests, a
screenshot every few seconds, and keys sent at the times a steps list
names. Its pictures are what the installer and session steps of the
CMP-APP harness are written from; it measures nothing.

    bash benchmarks/app-start/fetch_pins.sh PINS
    python3 benchmarks/app-start/explore.py --pins PINS [--minutes 20] [--every 5] \\
        [--key 300:ret --key 330:tab+ret ...]"""

import argparse
import json
import os
import shutil
import socket
import struct
import subprocess
import sys
import time
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))

from nonos_qemu import machine  # noqa: E402

ISO = "gnome_os_51.2-x86_64.iso"
# The firmware nix run .#qemu names, else where distributions put it.
CODE = ("/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_CODE.fd")
VARS = ("/usr/share/OVMF/OVMF_VARS_4M.fd", "/usr/share/OVMF/OVMF_VARS.fd")


def firmware():
    code = os.environ.get("OVMF") or next((p for p in CODE if os.path.exists(p)), None)
    store = os.environ.get("OVMF_VARS") or next((p for p in VARS if os.path.exists(p)), None)
    if not code or not store:
        raise FileNotFoundError("no OVMF: run in the flake shell, or install the ovmf package")
    return code, store


def parse_key(text):
    """`SECONDS:key+key` as (seconds, [qcodes]); ValueError on anything else."""
    at, _, keys = text.partition(":")
    names = [k for k in keys.split("+") if k]
    if not names or not all(k.replace("_", "").isalnum() for k in names):
        raise ValueError(f"a key is SECONDS:name+name, not {text!r}")
    return float(at), names


def png(ppm):
    """A PNG of a binary PPM screendump, written with zlib alone."""
    _, dims, _, px = ppm.split(b"\n", 3)
    w, h = map(int, dims.split())
    raw = b"".join(b"\x00" + px[y * w * 3:(y + 1) * w * 3] for y in range(h))

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)

    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


def qmp(sock, command, **args):
    s = socket.socket(socket.AF_UNIX)
    s.connect(sock)
    f = s.makefile("rw")
    f.readline()
    for c in ({"execute": "qmp_capabilities"}, {"execute": command, "arguments": args}):
        f.write(json.dumps(c) + "\n")
        f.flush()
        reply = f.readline()
    s.close()
    return reply


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--pins", required=True)
    ap.add_argument("--minutes", type=float, default=20)
    ap.add_argument("--every", type=float, default=5)
    ap.add_argument("--key", action="append", default=[], type=parse_key)
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "app-start-explore"))
    ap.add_argument("--qemu", default="qemu-system-x86_64")
    a = ap.parse_args(argv)
    out = os.path.abspath(a.out)
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    code, store = firmware()
    shutil.copyfile(store, os.path.join(out, "vars.fd"))
    sock = os.path.join(out, "qmp.sock")
    argv = [a.qemu, "-machine", "q35", "-m", "4G", "-smp", "4", *machine.accel(),
            *machine.firmware(code, os.path.join(out, "vars.fd")), "-cdrom", os.path.join(a.pins, ISO),
            "-vga", "virtio", "-display", "none", "-qmp", f"unix:{sock},server,nowait",
            "-serial", f"file:{out}/serial.log"]
    p = subprocess.Popen(argv, stdout=open(os.path.join(out, "qemu.log"), "w"), stderr=subprocess.STDOUT)
    keys, start, n = sorted(a.key), time.monotonic(), 0
    try:
        while time.monotonic() - start < a.minutes * 60 and p.poll() is None:
            time.sleep(a.every)
            t = time.monotonic() - start
            while keys and keys[0][0] <= t:
                qmp(sock, "send-key", keys=[{"type": "qcode", "data": k} for k in keys.pop(0)[1]])
            qmp(sock, "screendump", filename=os.path.join(out, "frame.ppm"))
            with open(os.path.join(out, "frame.ppm"), "rb") as f:
                frame = f.read()
            with open(os.path.join(out, f"t{int(t):05d}.png"), "wb") as f:
                f.write(png(frame))
            n += 1
    finally:
        p.kill()
        p.wait()
        # A socket left in the output tree breaks any later copy of it into
        # a store, which refuses sockets.
        if os.path.exists(sock):
            os.remove(sock)
    print(f"explore: {n} screenshots in {out}")


if __name__ == "__main__":
    main()
