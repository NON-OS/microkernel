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


# What, besides the binaries and caps, the proof is a function of at run
# time: whether the enroll tool records paths, and the user target the
# capsules were built for. The prover and verifier, the STARK parameters
# and the format of the root are compiled into the enroll tool, whose bytes the
# key covers.
CONTEXT = ("NONOS_ENROLL_PATHS", "NONOS_USER_TARGET")


def input_key(enroll, slots, env=None):
    """SHA-256, hex, over the cache format, the bytes of the enroll tool, the
    CONTEXT variables and, in order, each capsule caps and binary; the
    trailer paths are where results go, not inputs, so they do not count."""
    env = {} if env is None else env
    h = hashlib.sha256(b"nonos-zk-root-cache-v2\0")
    _file(h, enroll)
    for name in CONTEXT:
        h.update(("%s=%s\0" % (name, env.get(name, ""))).encode())
    for caps, bin_, _ in slots:
        h.update(caps.encode() + b"\0")
        inner = hashlib.sha256()
        _file(inner, bin_)
        h.update(inner.digest())
    return h.hexdigest()
