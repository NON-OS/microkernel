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
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The network services serve only a holder of Capability::Network
(src/capabilities/types/defs.rs). A capsule whose ceiling lacks it needs no
peer for them: the kernel refuses its send, which the C library returns as
an error, and a peer list naming them would only widen what it may reach."""

NETWORK = 1 << 2


def reachable(entry, found):
    """`found` without the net names when the ceiling of `entry` lacks
    Network."""
    if int(entry["caps_ceiling"], 16) & NETWORK:
        return set(found)
    return {n for n in found if n.split(".")[0] != "net"}
