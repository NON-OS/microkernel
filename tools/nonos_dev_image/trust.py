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

"""The throwaway keys of the copy, and the SimpleX core key its kernel pins."""

import re
import sys

from . import paths, tree


def keys(host_tools):
    """The throwaway keys of CI, made in the copy. Never a real key."""
    copy = paths.TREE
    if not (copy / ".keys/signing_key_v1.bin").is_file():
        print("nonos-dev-image: making throwaway keys in target/dev/tree, as CI does")
        paths.sh("bash", "nonos-ci/setup-signing-key.sh")
    # Every build: a capsule new since the keys of the copy were made needs its
    # own. Pairs already made are kept (NONOS_SCRATCH_KEEP), so a copy sealed
    # again builds the same capsules and kernel and opens an earlier data volume.
    paths.sh("nix", "develop", "--command", "bash", "nonos-ci/scratch-trust-bootstrap.sh",
             env={"NONOS_HOST_TOOLS": host_tools, "NONOS_SCRATCH_KEYS_ONLY": "1", "NONOS_SCRATCH_KEEP": "1"})
    # The market capsule embeds the public key of the market operator, and the
    # seal signs the market index and the model catalogue with it; the set of
    # CI has none, so the copy gets a throwaway one of its own.
    seed = copy / ".keys/marketplace_operator_ed25519.seed"
    pub = copy / ".keys/marketplace_operator_ed25519.pub"
    # The public key of the operator is the raw 32 bytes, as the market tools
    # read it; a pair in any other shape is made again.
    if not (seed.is_file() and pub.is_file() and pub.stat().st_size == 32):
        seed.unlink(missing_ok=True)
        pub.unlink(missing_ok=True)
        out = paths.sh(f"{host_tools}/bin/marketplace-index", "keygen", "--out", str(seed), capture=True)
        pub.write_bytes(bytes.fromhex(out.split()[-1]))
    # The checkout tracks the public key of its operator here; the copy tracks
    # the throwaway one instead, so the flake builds the capsule against the key
    # that signs the index of this image.
    paths.sh("git", "add", "-f", ".keys/marketplace_operator_ed25519.pub")
    tree.commit()


# The kernel serves the core of the SimpleX window its one listener only for a
# run bound to the listing key of the core, pinned in serves.rs as the key of
# that listing under the operator that signs the catalogue. The catalogue of the
# copy is signed under its throwaway operator, so its guest policy names another
# key, and every listen the core of the window made was refused: the window
# said the core did not start. The copy pins the key of its own operator; the
# one of the checkout stays.
SERVES = "src/services/registry/serves.rs"
SERVES_CONST = re.compile(r"(const SIMPLEX_CORE: \[u8; 32\] = \[\n)(.*?)(\n\];)", re.S)
SERVES_LISTING = re.compile(r'\("app\.simplex", "(linux\.[a-z0-9.-]+)"\)')


def serves_text(text, operator):
    """The text of serves.rs with SIMPLEX_CORE the key of the listing LISTINGS
    pairs the window with, under the 32-byte `operator`; None when the text
    has not exactly one of each, or the key is not 32 bytes."""
    from nonos_linux_pack.policy import listing_id

    consts, listings = SERVES_CONST.findall(text), SERVES_LISTING.findall(text)
    if len(consts) != 1 or len(listings) != 1 or len(operator) != 32:
        return None
    key = listing_id(operator, listings[0])
    rows = [", ".join(f"0x{b:02x}" for b in key[i:i + 16]) + "," for i in (0, 16)]
    body = "\n".join("    " + r for r in rows)
    return SERVES_CONST.sub(lambda m: m.group(1) + body + m.group(3), text)


def pin_serves():
    """The kernel of the copy pairs the SimpleX window with the listing of its
    core as the catalogue of the copy keys it; the copy only."""
    path = paths.TREE / SERVES
    operator = (paths.TREE / ".keys/marketplace_operator_ed25519.pub").read_bytes()
    was = path.read_text()
    text = serves_text(was, operator)
    if text is None:
        sys.exit(f"nonos-dev-image: {SERVES} has no one SIMPLEX_CORE and app.simplex listing to pin")
    if text != was:
        path.write_text(text)
        tree.commit()
