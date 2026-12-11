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

"""The gate of the rollback floor on release media (NKA-2026-006). A release image
must carry a floor.approval that tools/nonos_policy/floor_check.py finds fit:
without one, a Hardened or Air-Gapped boot on a new TPM can start no floor
and refuses to boot. The seal places the staged file in the ESP and, for a
release profile, refuses to write the USB image and the ISO until it is fit.
Development profiles are not gated; make dev-floor-approve serves them."""

import os
import sys

from . import keys

APPROVAL = f"{keys.TRUST}/policy/floor.approval"
PATHS = f"{keys.TRUST}/policy/floor_paths.toml"
RELEASE_KEY = f"{keys.TRUST}/policy/device_policy_p256.pub"
ESP_APPROVAL = "EFI/nonos/floor.approval"


def staged():
    """The staged floor.approval to place in the ESP, or None."""
    return APPROVAL if os.path.isfile(APPROVAL) else None


def problems(esp_root, paths=PATHS, release_key=RELEASE_KEY):
    """Every reason the floor.approval of the ESP is not fit to ship."""
    sys.path.insert(0, "tools")
    from nonos_policy import floor_check, floor_paths
    declared = []
    if os.path.isfile(paths):
        with open(paths) as f:
            declared = floor_paths.declared(f.read())
    with open(release_key, "rb") as f:
        key = floor_check.release_key(f.read())
    path = os.path.join(esp_root, ESP_APPROVAL)
    data = None
    if os.path.isfile(path):
        with open(path, "rb") as f:
            data = f.read(floor_check.MAX_FILE_BYTES + 1)
    return floor_check.problems(data, key, declared)


def require(esp_root, release, paths=PATHS, release_key=RELEASE_KEY):
    """Refuse release media whose ESP lacks a fit floor.approval. The ESP
    stays in place: its loader is the one to boot on each declared platform
    to read PCR 4 (its `floor PCR 4` line) before the approvals are signed."""
    if not release:
        return
    found = problems(esp_root, paths, release_key)
    if found:
        sys.exit("  release media refused, floor.approval is not fit to ship:\n    " + "\n    ".join(found) +
                 f"\n  Boot the loader in {esp_root} on each family in {paths}, record each path's PCR 4 there,"
                 f"\n  sign them (nonos-policy-approve floor --key <release key> --pcr4 ... --out {APPROVAL})"
                 "\n  and seal again.")
    print("  floor.approval covers every declared platform family and boot path")
