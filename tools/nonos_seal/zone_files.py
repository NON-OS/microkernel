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

"""The compiled zones of the pinned time zone data, read for the pack of
zones (zone_pack.py): only regular files inside the data, by any link."""

import os
import re
import sys

NAME_LEN, MAX_ZONES, MAX_ZONE, MAX_HOPS = 40, 4096, 64 * 1024, 40
NAME = re.compile(r"[A-Za-z][A-Za-z0-9_+-]*(/[A-Za-z][A-Za-z0-9_+-]*)*")
# posix/ holds the same zones again; right/ the zones that count leap
# seconds, which no program here asks for by default.
SKIPPED = ("posix", "right")


def inside(path, root):
    """The file path names once its links are followed, or None if any hop
    leaves root or passes a linked directory: such a link would bring what
    the build machine holds, not the pinned data."""
    base, real = os.path.abspath(root), os.path.realpath(root)
    for _ in range(MAX_HOPS):
        rel = os.path.relpath(os.path.dirname(path), base)
        if rel.split(os.sep)[0] == os.pardir:
            return None
        if os.path.realpath(os.path.dirname(path)) != os.path.normpath(os.path.join(real, rel)):
            return None
        if not os.path.islink(path):
            return path
        path = os.path.normpath(os.path.join(os.path.dirname(path), os.readlink(path)))
    return None


def compiled(path):
    """The first MAX_ZONE + 1 bytes of the file, or None for a link to
    nothing; a file that cannot be read stops the seal, or what the pack
    holds would follow the build machine. A FIFO opened without O_NONBLOCK would wait
    for a writer; with it a FIFO reads empty, as does any file that is no
    zone."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    except FileNotFoundError:
        return None
    except OSError as error:
        sys.exit(f"  the time zone data cannot be read: {error}")
    with os.fdopen(fd, "rb") as zone:
        return zone.read(MAX_ZONE + 1)


def unreadable(error):
    sys.exit(f"  the time zone data cannot be read: {error}")


def zones(root):
    """Name -> compiled zone, for every zone file of the data under root."""
    found = {}
    for here, dirs, files in os.walk(root, onerror=unreadable):
        if os.path.samefile(here, root):
            dirs[:] = [d for d in dirs if d not in SKIPPED]
        for file in files:
            path = os.path.join(here, file)
            target = inside(path, root)
            body = compiled(target) if target else None
            if body is None or body[:4] != b"TZif":
                continue
            name = os.path.relpath(path, root).replace(os.sep, "/")
            if not NAME.fullmatch(name) or len(name) >= NAME_LEN:
                sys.exit(f"  a zone name the C library cannot read: {name!r}")
            if len(body) > MAX_ZONE:
                sys.exit(f"  a compiled zone over {MAX_ZONE} bytes: {name}")
            found[name] = body
    if "UTC" not in found:
        sys.exit("  the time zone data has no compiled UTC")
    if len(found) > MAX_ZONES:
        sys.exit(f"  the time zone data has {len(found)} zones; the C library reads at most {MAX_ZONES}")
    return found
