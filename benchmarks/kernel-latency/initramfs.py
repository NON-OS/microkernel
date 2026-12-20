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
"""The initramfs of the Linux guest: /init, the latency program, and the
/dev/console it writes to (the kernel opens that node for init, so without
it the lines would go nowhere). Written here in the newc form the kernel
reads, every time and owner zero, so the same program gives the same bytes."""

import os

CONSOLE = (5, 1)


def _entry(ino, name, mode, data=b"", rdev=(0, 0)):
    name_b = name.encode() + b"\0"
    fields = [ino, mode, 0, 0, 1, 0, len(data), 0, 0, rdev[0], rdev[1], len(name_b), 0]
    head = b"070701" + b"".join(b"%08X" % f for f in fields) + name_b
    head += b"\0" * (-len(head) % 4)
    return head + data + b"\0" * (-len(data) % 4)


def build(program, out):
    """Write the initramfs holding `program` as /init to `out`."""
    with open(program, "rb") as f:
        init = f.read()
    blob = (_entry(1, "dev", 0o040755)
            + _entry(2, "dev/console", 0o020600, rdev=CONSOLE)
            + _entry(3, "init", 0o100755, init)
            + _entry(0, "TRAILER!!!", 0))
    with open(out, "wb") as f:
        f.write(blob)
    return os.path.getsize(out)
