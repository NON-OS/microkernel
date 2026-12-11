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

"""The members of an image from authenticated packages: each package files
as the check of the device yields them (capsule_linux install/auth/
package.rs, the catalogue alpine_auth.py), cut where a pack needs it,
and stored xz-compressed when that is smaller."""

import lzma

from nonos_market_catalogue import tarwalk

from . import image_format, image_split

# One preset, one check, one thread: the same tar gives the same stream on
# the same liblzma. The device reads every check type (userland/xz).
XZ = {"format": lzma.FORMAT_XZ, "check": lzma.CHECK_CRC64, "preset": 9}


def stored(tar: bytes) -> tuple:
    packed = lzma.compress(tar, **XZ)
    return (image_format.XZ, packed) if len(packed) < len(tar) else (image_format.TAR, tar)


def members(packages: list, program: str = None) -> list:
    """`packages` is [(name, files tar)], the listed package first. Each
    becomes one member, or several when its files need more than one pack;
    the listed package first is the one carrying `program`, its path."""
    parts = []
    named = program.lstrip("/").encode() if program else None
    for i, (name, tar) in enumerate(packages):
        cuts = image_split.split(tar, held=i == 0, program=named if i == 0 else None)
        for member, cut in zip(image_split.names(name, len(cuts)), cuts):
            codec, body = stored(cut)
            parts.append(image_format.Part(member.encode(), codec, cut, body))
    return parts


def version(parts: list) -> int:
    """The image version `parts` need: VERSION_PIECES when a member carries
    a piece of a file, else VERSION, so an image with none is as it was."""
    pieced = any(e.piece is not None for p in parts for e in tarwalk.files(p.tar))
    return image_format.VERSION_PIECES if pieced else image_format.VERSION
