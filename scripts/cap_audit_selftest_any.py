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
"""What an any-of gate asks of a capsule. Read by cap_audit_selftest_or.

MkEnroll admits DeviceSecret or Enrol: a capsule calling it passes holding
either, is credited only the one it holds, and fails --strict holding neither."""

from types import SimpleNamespace

import cap_audit
import cap_audit_kernel as kern
import cap_audit_userland as user

PAIR = ("any", frozenset({"DeviceSecret", "Enrol"}))


def check_any_gate():
    """A capsule calling MkEnroll needs one of the pair; a bit no call needs is
    left without a site, which the report prints as no evidence."""
    bits = {"IPC": 8, "DeviceSecret": 1 << 35, "Enrol": 1 << 51, "Network": 1 << 3}
    k = SimpleNamespace(bits=bits, handlers={}, network=[], network_cite="t", keyed=[],
                        keyed_cite="t", owner_cite="t", acls=[],
                        syscalls={"MENR": kern.Gate("MkEnroll", *PAIR, kern.HARD, "t")})

    def run(*held):
        me = SimpleNamespace(granted=sum(bits[n] for n in held), own_names=["me"],
                             service_names=[], mk="userland/me/Capsule.mk")
        credit, lacks, _, _ = cap_audit.assess(me, [user.Use("capsule_me", "a:1", {"MENR"})],
                                               k, "capsule_me")
        fails = cap_audit.strict_failures([{"capsule": "me", "bits": [], "missing": [
            {"needs": n, "strength": f.strength} for n, f in lacks]}])
        return set(credit), fails
    assert run("Enrol", "Network") == ({"Enrol"}, [])
    assert run("DeviceSecret") == ({"DeviceSecret"}, [])
    assert run("Network") == (set(), ["me: would fail without one of DeviceSecret, Enrol"])
