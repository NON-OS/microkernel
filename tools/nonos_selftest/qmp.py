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

"""A screen capture of a running QEMU, by its QMP socket.

tools/nonos_qemu starts every boot with QMP on target/qemu/qmp.sock under the
directory it runs in. screendump writes the current frame of the guest as a
binary PPM (P6), which frame.py reads without a library; the display may be
"none", as in a headless lane, since QEMU keeps the surface of the console."""

import json
import socket

QMP_SOCK = "target/qemu/qmp.sock"


def _reply(f):
    """The next line from QEMU that answers a command, skipping events."""
    while True:
        line = f.readline()
        if not line:
            raise ConnectionError("QMP closed the connection")
        msg = json.loads(line)
        if "return" in msg:
            return msg["return"]
        if "error" in msg:
            raise RuntimeError(msg["error"].get("desc", "QMP error"))


def screendump(sock_path, out_path, timeout=10.0):
    """Write the current frame of the guest to `out_path` as P6. Raises OSError
    when no QEMU listens on `sock_path`, RuntimeError when QEMU refuses."""
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(timeout)
        s.connect(sock_path)
        with s.makefile("rw", encoding="utf-8", newline="\n") as f:
            greeting = json.loads(f.readline() or "{}")
            if "QMP" not in greeting:
                raise RuntimeError("no QMP greeting")
            for cmd in ({"execute": "qmp_capabilities"},
                        {"execute": "screendump", "arguments": {"filename": out_path}}):
                f.write(json.dumps(cmd) + "\n")
                f.flush()
                _reply(f)
