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
"""nonos-nsh-lane: the nsh lane, one phase at a time (docs/nsh/nsh-lane.md).

    tools/nonos-nsh-lane plan            print every command, run none
    tools/nonos-nsh-lane up              the bridge, the tap, the namespace
    tools/nonos-nsh-lane seal            check the namespace has no way out
    tools/nonos-nsh-lane dhcp            the DHCP server for vault (foreground)
    tools/nonos-nsh-lane vault IMG OUT STEPS     boot vault on the lane
    tools/nonos-nsh-lane client honest|tampered NSH FLAG...  run nsh, judge it
    tools/nonos-nsh-lane down            undo up

up, seal, dhcp, client and down need CAP_NET_ADMIN. Exit 1 when a check fails."""

import os
import subprocess
import sys

from . import check, plan


def run(cmd, env=None):
    return subprocess.run(cmd, capture_output=True, text=True, env=env)


def seal(l):
    out = {}
    for name, cmd in check.probes(l).items():
        r = run(cmd)
        out[name] = r.returncode if name == "outside" else r.stdout
    bad = check.judge(out, l)
    for b in bad:
        print(f"nonos-nsh-lane: seal broken: {b}")
    print(f"nonos-nsh-lane: {'sealed' if not bad else 'NOT sealed'}")
    return 1 if bad else 0


def main(argv):
    l = plan.Lane()
    what = argv[0] if argv else "plan"
    if what == "plan":
        for c in plan.up(l) + [plan.dhcp(l)] + list(check.probes(l).values()) + plan.down(l):
            print(" ".join(c))
        print(f"NONOS_QEMU_EXTRA={plan.vault_extra(l)!r}")
        policy = plan.client_policy("nsh-enrol", "KEY", "FLEET", "SERIAL", "AUTHORITY",
                                    "RELEASES", "OUT", l)
        print(" ".join(policy))
        return 0
    if what == "up":
        os.makedirs(f"/etc/netns/{l.netns}", exist_ok=True)
        with open(f"/etc/netns/{l.netns}/hosts", "w") as f:
            f.write(plan.hosts(l))
        for c in plan.up(l):
            subprocess.run(c, check=True)
        return 0
    if what == "down":
        for c in plan.down(l):
            run(c)
        return 0
    if what == "seal":
        return seal(l)
    if what == "dhcp":
        return subprocess.run(plan.dhcp(l)).returncode
    if what == "vault" and len(argv) == 4:
        cmd, extra = plan.vault(*argv[1:], l)
        return subprocess.run(cmd, env={**os.environ, **extra}).returncode
    if what == "client" and len(argv) >= 3 and argv[1] in ("honest", "tampered"):
        r = run(check.client(argv[2], argv[3:], l))
        sys.stderr.write(r.stderr)
        why = check.verdict(argv[1], r.returncode, r.stderr)
        print(f"nonos-nsh-lane: {argv[1]} vault: {why or 'as it should be'}")
        return 1 if why else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
