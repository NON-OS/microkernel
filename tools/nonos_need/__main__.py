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

"""tools/nonos-need TARGET: the lines of what make TARGET lacks here; exit 2
when one of them is missing, else 0. NONOS_CONFIG_FILE and KVM_DEV name the
files it reads, as make passes them, NIX the command make runs for nix,
NONOS_GATE_MIN_FREE_GB the floor of free disk the gate keeps
(tools/kvm-host/gate.sh), and NONOS_MIN_FREE_GB that of a target that builds,
in place of its own.

With --lock N, N an open file the caller holds as a descriptor, the file is
locked too, so that two builds never write one image at once. The lock stays
with the caller when this ends, and goes when the caller does. A menu that
holds it for the make it started says so in NONOS_IMAGE_LOCK."""

import fcntl
import os
import sys

from . import BUILDS, GATE_FREE_GB, TARGETS, gather, needs


def busy(number):
    """Whether another build holds the open file `number`."""
    if os.environ.get("NONOS_IMAGE_LOCK") == "held":
        return False
    try:
        fcntl.flock(number, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        return True
    except OSError:                     # a filesystem without locks: build as before
        pass
    return False


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    lock = argv.pop() if len(argv) == 3 and argv[1] == "--lock" and argv[2].isdigit() else None
    if lock is not None:
        argv.pop()
    if len(argv) != 1 or argv[0] not in TARGETS:
        print(f"usage: nonos-need {{{'|'.join(TARGETS)}}} [--lock DESCRIPTOR]", file=sys.stderr)
        return 64
    root = os.getcwd()
    config = os.environ.get("NONOS_CONFIG_FILE") or ".nonos-config"
    kvm = os.environ.get("KVM_DEV") or "/dev/kvm"
    number = lambda name, default: int(os.environ[name]) if os.environ.get(name, "").isdigit() else default
    nix = os.environ.get("NIX") or "nix"
    facts = gather(root, os.path.join(root, config), kvm, nix, deep=argv[0] == "seal")
    lines = needs(argv[0], facts, config_name=config, kvm_dev=kvm,
                  min_free_gb=number("NONOS_GATE_MIN_FREE_GB", GATE_FREE_GB), least_gb=number("NONOS_MIN_FREE_GB", None))
    for line in lines:
        print(f"make {argv[0]}: {line}")
    if any(l.startswith("missing disk") for l in lines) and argv[0] in BUILDS:
        print(f"make {argv[0]}: NONOS_MIN_FREE_GB=0 starts it all the same")
    if any(l.startswith("missing") for l in lines):
        return 2
    if lock is not None and busy(int(lock)):
        print(f"make {argv[0]}: another one builds in this checkout; wait for it, or stop it there")
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
