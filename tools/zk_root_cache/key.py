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
"""The cache key of an enrollment: what the proof is a function of."""

import hashlib


def _file(h, path):
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)


def input_key(enroll, slots):
    """SHA-256, hex, over the bytes of the enroll tool and, in order, each
    capsule caps and binary; the trailer paths are where results go, not
    inputs, so they do not count."""
    h = hashlib.sha256(b"nonos-zk-root-cache-v1\0")
    _file(h, enroll)
    for caps, bin_, _ in slots:
        h.update(caps.encode() + b"\0")
        inner = hashlib.sha256()
        _file(inner, bin_)
        h.update(inner.digest())
    return h.hexdigest()
