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
"""The base system came up. The endpoint of No service was refused at spawn, in
any boot: a capsule whose endpoint collided, was refused for capabilities or
found the table full is a service the desktop needs and never got. And the
capsule boot, the full image, starts every capsule: init prints "[INIT]
Capsules spawned" only then (userland init, spawn_report.rs). The attacks
can all be refused while the base system is missing a service, as
NKA-2026-142 crypto_pool was: the image went black after the splash and
the suite passed. The capsule boot is the log that carries its own attacks;
the attest boot refuses capsules on purpose and is not held to this."""

import re

from .rules import BOOTS

FAILED = (
    re.compile(r"capsule_endpoint_(?:collision|unheld|full):(\S+)"),
    re.compile(r"(\S+): service endpoint registration failed"),
    re.compile(r"^\[SPAWN\] \S+: its endpoint asks caps"),
)
SPAWNED = "[INIT] Capsules spawned"
INCOMPLETE = "[INIT] capsule spawn incomplete"
CAPSULE_ONLY = sorted(set(BOOTS["capsule"]) - set().union(*(set(v) for k, v in BOOTS.items() if k != "capsule")))


def capsule_boot(log):
    return any(f"[ATTACK] {name} " in log for name in CAPSULE_ONLY)


def base_failures(log):
    """Each line that says a service did not start, and for the capsule boot
    a missing or failed spawn summary."""
    lines = log.splitlines()
    out = [l.strip()[:160] for l in lines if any(p.search(l) for p in FAILED)]
    if capsule_boot(log):
        out += [l.strip()[:160] for l in lines if l.startswith(INCOMPLETE)]
        if not any(l.startswith(SPAWNED) for l in lines):
            out.append(f"no {SPAWNED!r} line: init did not start every capsule")
    return out
