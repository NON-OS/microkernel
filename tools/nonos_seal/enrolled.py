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

"""Which capsules a seal enrolls: kept when the enrollment in the tree still
proves what was built, else built again at HEAD and enrolled anew."""

import os
import subprocess

from . import capsules, keys, stale
from .run import nix_build, say


# What the capsules are built from (tools/nix/src.nix, userland): their code
# and the data they embed. Documentation is left out: it changes no byte. The
# Nix recipes are left out too: a recipe change usually changes no capsule
# byte, and the trailer check below is what decides when one did.
CAPSULE_SOURCES = [
    "userland", "toolchain", "third_party/minimp3", "nonos-data", "nonos-bootloader/firmware",
    "nonos-bench", "nonos-device-attest", "nonos-attest-path", "nonos-boot-measure", "nonos-sign",
    "tools/nonos-pack", "LICENSE", "VERSION", "rust-toolchain.toml", ".cargo",
    ":(exclude)nonos-data/trust", ":(exclude,glob)**/*.md",
    # The host proof crates read capsule code; no capsule reads them.
    ":(exclude,glob)userland/*_proofs/**",
    # Phase 1 writes these two and they are committed after the seal, so they
    # always differ from the enrolled commit. Whether the capsules that embed
    # them kept their bytes is what the enrollment check below decides.
    ":(exclude)nonos-data/market", ":(exclude)nonos-data/models",
]


def unchanged_since(commit):
    """Whether no capsule source differs between `commit` and the tree as it
    stands; None when git cannot say (a shallow history)."""
    r = subprocess.run(["git", "diff", "--quiet", commit, "--", *CAPSULE_SOURCES], capture_output=True)
    return {0: True, 1: False}.get(r.returncode)


def current_capsules(step, tools, release=False):
    """The capsules to seal. Every capsule build reads nonos-data/trust/COMMIT,
    the commit the set was enrolled at, so writing a new one changes their
    bytes and costs a whole enrollment. When git shows no capsule source has
    changed since that commit, COMMIT stays, and the enrollment in the tree is
    checked against what was built. When a source did change, COMMIT becomes
    HEAD before the one build. Only a recipe change that did change their
    bytes builds them twice. A release (`release`, nonos-seal --release)
    first lists every capsule and Linux program the committed trust set no
    longer proves, and stops there unless the owner acknowledged that list
    (stale.py)."""
    commit = f"{keys.TRUST}/COMMIT"
    recorded = open(commit).read().strip() if os.path.isfile(commit) else ""
    # A source that differs in text (a comment, a lint) often builds the same
    # bytes, and the enrollment is a statement about bytes. So the recorded
    # commit is tried either way, and the capsules are enrolled again only when
    # the check on what was built says they must be.
    if recorded:
        same = unchanged_since(recorded)
        if same:
            say(f"  no capsule source changed since {recorded[:12]}, their enrolled commit")
        else:
            say(f"  capsule sources differ from {recorded[:12]}, their enrolled commit; checking whether the built bytes do")
        built = nix_build(step, capsules.attr())
        if release:
            stale.refuse_unacknowledged(stale.stale(tools.sign, built, capsules.catalogue()))
        if capsules.enrolled(step, tools, capsules.specs(built)):
            say("  kept: the enrollment in the tree proves these capsules")
            return built, True
        # A development image whose carried set differs from the one enrolled
        # (ADR 0007, Decision 6) enrolls the bytes it built under the commit
        # they were built at; git that cannot say (None) counts as changed.
        if capsules.DEVELOPMENT and same is True:
            say(f"  another carried set: enrolling it anew at {recorded[:12]}, the commit it was built at")
            return built, False
    head = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout
    with open(commit, "w") as f:
        f.write(head)
    keys.stage(commit)
    say(f"  the capsules changed: enrolling them at {head.strip()[:12]}")
    return nix_build(step, capsules.attr()), False
