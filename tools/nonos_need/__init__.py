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

"""What a top-level make target needs of the machine and the checkout before
it starts, said in one plain line per thing missing, so a build or a gate
never runs for an hour to fail on something it could have named at once.

The rules read facts, not the machine: gather() reads the machine once, and
the tests hand the rules made-up facts. A line that starts with "missing"
stops the target; one that starts with "note" does not."""

import os
import shlex
import shutil
import subprocess
from dataclasses import dataclass

# tools/kvm-host/gate.sh stops below this many GB free (NONOS_GATE_MIN_FREE_GB).
GATE_FREE_GB = 70
# What make full builds and make boot-full boots: the development twin of the
# standard profile (tools/nix/config.nix), sealed by tools/nonos-dev-image.
FULL_ATTR = "standard-dev"
FULL_IMAGE = f"target/dev/tree/target/release/{FULL_ATTR}/nonos.img"
# The stamp make test-image writes beside the test image (tools/nonos_test_image).
TEST_STAMP = "target/dev/test-image.json"
TARGETS = ("image", "full", "boot-full", "gate", "test-image", "test-rows", "twice")


@dataclass(frozen=True)
class Facts:
    nix: bool          # nix on PATH
    git: bool          # git on PATH
    kvm: bool          # /dev/kvm readable and writable
    free_gb: int       # free space where the checkout is
    clean: bool        # no change to a tracked file
    config: bool       # the .nonos-config make menu writes
    full_image: bool   # the image make full writes
    test_image: bool   # the stamp make test-image writes


NIX = "missing nix: every build runs in the flake; install Nix and see docs/build/README.md"


def needs(target, f, config_name=".nonos-config", kvm_dev="/dev/kvm", min_free_gb=GATE_FREE_GB):
    """The lines for `target` and facts `f`, missing ones first."""
    if target not in TARGETS:
        raise ValueError(f"no rules for make {target}; known: {', '.join(TARGETS)}")
    missing, notes = [], []
    if not f.nix:
        missing.append(NIX)
    if target == "image" and not f.config:
        missing.append(f"missing {config_name}: make image builds what it describes; run make menu first")
    if target == "boot-full" and not f.full_image:
        missing.append(f"missing {FULL_IMAGE}: run make full first")
    if target == "test-rows" and not f.test_image:
        missing.append(f"missing {TEST_STAMP}: run make test-image first")
    if target in ("boot-full", "test-rows"):
        if not f.kvm:
            notes.append(f"note {kvm_dev} is not usable here: the boot runs under TCG, many times slower")
    if target == "gate":
        if not f.kvm:
            missing.append(f"missing {kvm_dev} (readable and writable): the gate boots under KVM; run it on a KVM host")
        if not f.git:
            missing.append("missing git: the gate checks out the commit it runs")
        if not f.clean:
            missing.append("missing a clean checkout: the gate refuses local changes to tracked files; commit or stash them")
        if f.free_gb < min_free_gb:
            missing.append(f"missing disk: {f.free_gb} GB free, the gate needs {min_free_gb} GB")
    return missing + notes


def found(command):
    """Whether the program a make command line starts with can be run: NIX
    may name another nix, or a command standing in for it."""
    try:
        words = shlex.split(command)
    except ValueError:
        return False
    return bool(words) and shutil.which(words[0]) is not None


def gather(root, config_path, kvm_dev="/dev/kvm", nix="nix"):
    """The facts of this machine and the checkout at `root`; `nix` is the
    command make runs for nix (NIX)."""
    git = shutil.which("git") is not None
    clean = True
    if git and os.path.exists(os.path.join(root, ".git")):
        r = subprocess.run(["git", "status", "--porcelain", "--untracked-files=no"], cwd=root,
                           capture_output=True, text=True, check=False)
        clean = r.returncode == 0 and not r.stdout.strip()
    return Facts(
        nix=found(nix),
        git=git,
        kvm=os.access(kvm_dev, os.R_OK | os.W_OK),
        free_gb=shutil.disk_usage(root).free // (1 << 30),
        clean=clean,
        config=os.path.isfile(config_path),
        full_image=os.path.isfile(os.path.join(root, FULL_IMAGE)),
        test_image=os.path.isfile(os.path.join(root, TEST_STAMP)),
    )
