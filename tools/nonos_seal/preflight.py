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

"""Before a seal: the host tools the flake built, and the refusals that stop
a seal before it starts (outside nix run, a dirty tree for a release, the
ceiling and key guards)."""

import os
import subprocess
import sys

from . import ceiling, keys


class Tools:
    """The host tools the flake built, from NONOS_HOST_TOOLS (the app sets it)."""

    def __init__(self, root):
        bin_ = os.path.join(root, "bin")
        self.sign = os.path.join(bin_, "capsule-sign")
        self.enroll = os.path.join(bin_, "nonos-stark-enroll")
        self.sign_kernel = os.path.join(bin_, "sign-kernel")
        self.embed = os.path.join(bin_, "embed-trailer")
        self.market_index = os.path.join(bin_, "marketplace-index")
        self.toolchain = os.path.join(bin_, "nonos_toolchain")


def preflight(release):
    if not os.path.isfile("flake.nix") or not os.environ.get("NONOS_HOST_TOOLS"):
        sys.exit("run the seal as `nix run .#seal` from the NONOS checkout")
    dirty = subprocess.run(["git", "status", "--porcelain", "--untracked-files=no"],
                           capture_output=True, text=True, check=True).stdout.splitlines()
    outside = [l for l in dirty if not l[3:].startswith(("nonos-data/trust/", "nonos-data/market/", "nonos-data/models/"))]
    if outside and release:
        sys.exit("  a release seals a committed tree; these files differ from HEAD:\n    " + "\n    ".join(outside))
    ceiling.require(release)
    keys.guard(release)
