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
"""The loader each profile's ESP is packed with, and the stamp beside it.

The NIC cells must bring a network up, which the standard-qemu loader keeps
off until a person has been through setup; the dev-qemu loader turns it on
for an emulator (nonos-bootloader/src/setup/start.rs), so the eth ESP alone
is packed with it. The loader is built at one path whatever its policy, so
make writes a stamp beside each matrix ESP naming the policy and the
digest of the loader in that ESP, and deletes the build output; an ESP
whose stamp names another policy, or another loader, is refused before
any cell boots from it."""

import hashlib
from pathlib import Path

POLICY = {"up": "standard-qemu", "smp": "standard-qemu", "eth": "dev-qemu", "usb": "standard-qemu"}
LOADER = "EFI/Boot/BOOTX64.EFI"


def stamp_path(esp):
    return Path(str(esp).rstrip("/") + ".policy")


def digest(esp):
    return hashlib.sha256((Path(esp) / LOADER).read_bytes()).hexdigest()


def write_stamp(profile, esp):
    """Stamp `esp` as packed for `profile`: its policy and loader digest."""
    stamp_path(esp).write_text(f"{POLICY[profile]} {digest(esp)}\n")


def refusal(profile, esp):
    """Why the ESP may not boot the cells of `profile`, or None."""
    stamp = stamp_path(esp)
    if not stamp.is_file():
        return f"no loader stamp beside the {profile} ESP ({stamp})"
    policy, _, sha = stamp.read_text().strip().partition(" ")
    if policy != POLICY[profile]:
        return f"the {profile} ESP carries the {policy} loader, not {POLICY[profile]}"
    if not (Path(esp) / LOADER).is_file() or sha != digest(esp):
        return f"the loader in the {profile} ESP is not the one its stamp names"
    return None
