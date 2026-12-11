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
"""The GPT identifiers of the stick, named by what the stick holds rather than
drawn at random: sgdisk -o and -n give the disk and the ESP a fresh GUID on
every run, so two seals of the same inputs wrote different images. Each is a
name-based UUID over the files of the ESP (path and bytes, in path order): the
same inputs give the same GUIDs, and two builds that differ give two sticks
that differ. The installer writes its own table, and the kernel compares the
disk GUID only between the two headers of a table (gpt/choose.rs)."""

import hashlib
import os
import uuid

# The namespace the names live in: a UUID of the project, fixed here.
NAMESPACE = uuid.UUID("4e4f4e4f-5345-4c47-8054-5049444e5321")


def digest(esp_root):
    """SHA-256 over each file under `esp_root`: its relative path, then its bytes."""
    h = hashlib.sha256()
    for d, dirs, names in sorted(os.walk(esp_root)):
        dirs.sort()
        for n in sorted(names):
            path = os.path.join(d, n)
            h.update(os.path.relpath(path, esp_root).encode() + b"\0")
            with open(path, "rb") as f:
                while chunk := f.read(1 << 20):
                    h.update(chunk)
            h.update(b"\0")
    return h.hexdigest()


def flags(esp_root):
    """the arguments of sgdisk naming the disk and partition 1 GUIDs."""
    name = digest(esp_root)
    disk = uuid.uuid5(NAMESPACE, "disk:" + name)
    esp = uuid.uuid5(NAMESPACE, "esp:" + name)
    return ["-U", str(disk), "-u", f"1:{esp}"]


def table(esp_root, start, name):
    """the arguments of sgdisk for a fresh table holding one ESP from sector
    `start`, with both GUIDs named. sgdisk applies its options in order, so
    the -u of the partition comes after the -n that creates partition 1: given
    before it, -u finds no partition and -n draws a random GUID."""
    u, disk, little_u, part = flags(esp_root)
    return ["-o", u, disk, "-n", f"1:{start}:0", little_u, part, "-t", "1:EF00", "-c", f"1:{name}"]


if __name__ == "__main__":
    import sys

    print(" ".join(table(sys.argv[1], int(sys.argv[2]), sys.argv[3])))
