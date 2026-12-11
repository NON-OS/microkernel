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


"""A base-system service that failed to start, read from the serial log of a boot.

init starts each service capsule at boot and, when one fails, writes
"[ERROR] <PREFIX>: <reason>" (src/userspace/init/capsule_boot/error.rs).
Most reasons mean the image is broken: the service is built in and meant to
run, and the desktop depends on it. A boot that showed one used to run on to
its patterns with a black screen, and nothing read the line. Three reasons
are expected on a correct image and are not failures: a capsule the build
left out, one the boot profile does not start, and one in a stopped
developer workbench.

The kernel also marks an endpoint refused at spawn as
"capsule_endpoint_collision:<name>", which names the service where the
ERROR line names its prefix; either is enough."""

import re

# Every SpawnError message that means a built-in service did not come up.
BROKEN = (
    "service endpoint registration failed",
    "capsule ELF load failed",
    "process creation failed",
    "address space allocation failed",
    "reply inbox name refused",
    "capsule ZK attestation failed",
    "refused, its caps exceed the image ceiling",
    "refused, its manifest names no IPC peers",
    "killed while it was being installed",
    "capsule manifest decode failed",
    "capsule manifest rejected",
    "publisher signature on manifest is bad",
    "NØNOS ID cert decode failed",
    "NØNOS ID cert rejected",
    "trust-anchor signature on cert is bad",
)

ERROR = re.compile(r"^\[ERROR\] ([A-Z0-9_.\-]+): (.+)$", re.M)
COLLISION = re.compile(r"capsule_endpoint_collision:([\w.\-]+)")


def failed(body):
    """Every service that failed to start, as (service, reason), in log order;
    empty when none did. A failure is listed once."""
    seen = []
    for m in ERROR.finditer(body):
        reason = m.group(2).strip()
        if any(reason.startswith(b) for b in BROKEN):
            item = (m.group(1), reason)
            if item not in seen:
                seen.append(item)
    for m in COLLISION.finditer(body):
        item = (m.group(1), "endpoint refused at spawn")
        if item not in seen:
            seen.append(item)
    return seen


def refusal(body):
    """Why the boot is broken because a service did not start, or None."""
    found = failed(body)
    if not found:
        return None
    named = "; ".join(f"{svc}: {why}" for svc, why in found)
    return f"a service of the base system did not start ({named}); see the serial log"
