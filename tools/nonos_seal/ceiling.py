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

"""The image capability ceiling, regenerated from the capsule catalogue
(NKA-2026-023).

nonos-data/trust/policy/image_capability_ceiling.bin is what a make-built
kernel bakes: eight bytes, little endian, every bit a capsule of
tools/nix/capsules.json declares in its caps_ceiling and no other (nix writes
its own per profile, tools/nix/image.nix). The ceiling is regenerated here in
memory and compared byte for byte with the committed file; a release seal
stops on any difference, naming each capability and the capsules that declare
it. Nothing here writes the file: it is in the sealed trust set
(MANIFEST.sha256), so the key holder writes it at the release seal.
"""

import json
import os
import re
import struct
import sys

FILE = "nonos-data/trust/policy/image_capability_ceiling.bin"
CATALOGUE = "tools/nix/capsules.json"
CAPS = "src/capabilities/types/defs.rs"


def regenerate(catalogue):
    """The ceiling bytes the catalogue asks for."""
    union = 0
    for e in catalogue:
        union |= int(e["caps_ceiling"], 16)
    return struct.pack("<Q", union)


def names(text):
    """Capability name by bit, from the Capability enum of the kernel."""
    return {int(bit): name for name, bit in re.findall(r"(\w+)\s*=\s*1\s*<<\s*(\d+)", text)}


def differences(committed, catalogue, caps):
    """Every way the committed bytes differ from the regenerated ones, one
    line each; empty when they are the same bytes."""
    want = regenerate(catalogue)
    if committed == want:
        return []
    out = [f"the committed ceiling {committed.hex()} is not the regenerated {want.hex()} ({FILE} against {CATALOGUE})"]
    if len(committed) != 8:
        return out + [f"the committed ceiling is {len(committed)} bytes, not 8"]
    have, need = struct.unpack("<Q", committed)[0], struct.unpack("<Q", want)[0]
    for bit in range(64):
        cap = f"{caps.get(bit, 'an unnamed capability')} (bit {bit})"
        if need >> bit & 1 and not have >> bit & 1:
            who = [e["slug"] for e in catalogue if int(e["caps_ceiling"], 16) >> bit & 1]
            out.append(f"refuses {cap}, which these capsules declare: {' '.join(who)}")
        elif have >> bit & 1 and not need >> bit & 1:
            out.append(f"admits {cap}, which no capsule declares")
    return out


def load(root="."):
    """(committed bytes, catalogue, capability names) of the tree at `root`."""
    with open(os.path.join(root, FILE), "rb") as f:
        committed = f.read()
    with open(os.path.join(root, CATALOGUE)) as f:
        catalogue = json.load(f)
    caps = os.path.join(root, CAPS)
    if not os.path.isfile(caps):
        return committed, catalogue, {}
    with open(caps) as f:
        return committed, catalogue, names(f.read())


def require(release, root="."):
    """The seal step: a release stops on a ceiling the catalogue does not
    regenerate byte for byte; a development seal says so and goes on, since
    the nix build writes its own ceiling per profile."""
    found = differences(*load(root))
    if not found:
        print("  the committed image ceiling is the one the catalogue regenerates", flush=True)
        return
    if release:
        sys.exit("  a release seals only an image ceiling the catalogue regenerates byte for byte:\n    "
                 + "\n    ".join(found) + "\n  python3 scripts/check_image_ceiling.py --regen shows it again")
    print("  the committed image ceiling is not the one the catalogue regenerates; a release seal refuses it"
          " (scripts/check_image_ceiling.py --regen)", flush=True)
