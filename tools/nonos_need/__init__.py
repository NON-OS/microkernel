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

The rules read facts, not the machine: gather() (facts.py) reads the machine
once, and the tests hand the rules made-up facts. A line that starts with
"missing" stops the target; one that starts with "note" does not. make doctor
says the same rules of every target at once (tools/nonos_doctor)."""

from .facts import FULL_IMAGE, TEST_STAMP, Facts, found, gather
from .install import ADDRESS

# tools/kvm-host/gate.sh stops below this many GB free (NONOS_GATE_MIN_FREE_GB).
GATE_FREE_GB = 70
# The free disk a first build fills, toolchains included. A WSL2 distribution
# held 32 GB when make build ended there; make check after it filled the 48 GB
# its Windows drive had left. Once a build is there the next one writes little,
# but the check still builds every debug kernel.
BUILD_FREE_GB = 35
CHECK_FREE_GB = 60
AGAIN_FREE_GB = 5
CHECK_AGAIN_FREE_GB = CHECK_FREE_GB - BUILD_FREE_GB
# One rustc over the kernel holds a few gigabytes (mk/00-config.mk).
LEAST_MEM_GB = 4
ROOMY_MEM_GB = 8
# The memory a boot gives the guest (--mem, tools/nonos_qemu/options.py).
GUEST_MEM_GB = 8
HOSTS = ("Linux-x86_64", "Linux-aarch64", "Darwin-arm64")

# The seal builds the host tools, the userland and every capsule before it signs
# them, as make build does; its keys it checks itself (tools/nonos_seal).
BUILDS = {"build": BUILD_FREE_GB, "check": CHECK_FREE_GB, "image": BUILD_FREE_GB, "dev-image": BUILD_FREE_GB,
          "full": BUILD_FREE_GB, "test-image": BUILD_FREE_GB, "twice": BUILD_FREE_GB, "selftest": BUILD_FREE_GB,
          "seal": BUILD_FREE_GB}
BOOTS = ("boot", "dev-boot", "boot-full", "boot-image", "test-rows")
TARGETS = (*BUILDS, *BOOTS, "gate", "usb", "inspect")
# What runs without the flake: the copy of an image to a stick, and the read
# of a program built already.
NO_NIX = ("usb", "inspect")

NIX = (f"nix: every build runs in the flake; install Nix ({ADDRESS}), "
       "open a new terminal and see docs/build/README.md")
# What has to be made first, by a make target: (the fact, the line).
FIRST = {
    "boot-full": ("full_image", f"{FULL_IMAGE}: run make full first"),
    "test-rows": ("test_image", f"{TEST_STAMP}: run make test-image first"),
    "boot-image": ("own_image", "an image of your own: run make image first"),
    "dev-boot": ("dev_image", "a development image: run make dev-image first"),
    "boot": ("sealed_image", "a sealed image: make seal takes the release keys; "
                             "make dev-image, then make dev-boot, take none"),
    "usb": ("sealed_image", "a sealed image: make seal takes the release keys; "
                            "make dev-image takes none, and USB_IMG= names the image it prints"),
}


def least_free(f):
    """(GB, where) of the fullest disk a build writes to."""
    return min((f.free_gb, "where the checkout is"), (f.store_gb, "where /nix is"),
               (f.windows_gb, "on the Windows drive that holds the disk of WSL2"), key=lambda x: x[0])


def machine_lacks(target, f, min_free_gb=None):
    """What this machine lacks for a target that builds."""
    out = []
    if not f.checkout:
        out.append("a git checkout, and git: the build takes its files and commit from it, so clone the repository")
    if f.space_in_path and target == "image":
        out.append("a path without a space: make splits file names at one, so move the checkout")
    gb, where = least_free(f)
    want = BUILDS[target]
    # A twin of another profile seals afresh: only the image of the target
    # itself makes the next build of it small.
    again = {"full": f.full_image, "test-image": f.test_image}.get(target, f.built)
    if again:
        want = CHECK_AGAIN_FREE_GB if target == "check" else AGAIN_FREE_GB
    if target == "full":
        want += -(-f.languages_mb // 1000)
    want = want if min_free_gb is None else min_free_gb
    if gb < want:
        out.append(f"disk: {gb} GB free {where}, and make {target} fills up to {want} GB")
    if f.mem_gb < LEAST_MEM_GB:
        out.append(f"memory: {f.mem_gb} GB, and one compiler of the kernel takes {LEAST_MEM_GB} GB")
    return out


def build_notes(f):
    out = []
    if LEAST_MEM_GB <= f.mem_gb < ROOMY_MEM_GB:
        out.append(f"{f.mem_gb} GB of memory: JOBS=1 builds one thing at a time, which fits")
    if f.windows_files:
        out.append("the checkout is on a Windows drive: clone it inside WSL2 (cd ~), where the build is many times faster")
    return out


def virtualized(f):
    """Whether QEMU runs an x86_64 guest on the CPU itself (accel, tools/nonos_qemu/machine.py)."""
    return f.kvm and f.host == "Linux-x86_64"


def boot_notes(target, f, kvm_dev):
    out = []
    if not virtualized(f):
        why = f"{kvm_dev} is not usable here"
        if f.host == "Darwin-arm64":
            why = "the hypervisor of Apple silicon runs arm64 guests only"
        elif f.host == "Linux-aarch64":
            why = "KVM on an aarch64 machine runs aarch64 guests only"
        out.append(f"{why}: the boot runs under TCG, many times slower")
    if target != "boot-image" and f.mem_gb <= GUEST_MEM_GB:
        out.append(f"{f.mem_gb} GB of memory, and the guest is given {GUEST_MEM_GB} GB: QEMU_ARGS='--mem 4G' gives it less")
    return out


def wants(target, f, config_name=".nonos-config", kvm_dev="/dev/kvm", min_free_gb=GATE_FREE_GB, least_gb=None):
    """(kind, what) for each thing in the way of `target`, by facts `f`: kind
    is "machine" for what this machine lacks, "first" for what another make
    target makes, and "note" for what does not stop it."""
    if target not in TARGETS:
        raise ValueError(f"no rules for make {target}; known: {', '.join(TARGETS)}")
    machine, first, notes = [], [], []
    if f.host not in HOSTS:
        machine.append(f"a host NONOS builds on: this is {f.host}, not one of {', '.join(HOSTS)}")
    if not f.nix and target not in NO_NIX:
        machine.append(NIX)
    if target in BUILDS:
        machine += machine_lacks(target, f, least_gb)
        notes += build_notes(f)
    if target == "image" and not f.config:
        first.append(f"{config_name}: make image builds what it describes; run make menu first")
    if target in FIRST and not getattr(f, FIRST[target][0]):
        first.append(FIRST[target][1])
    if target in BOOTS:
        notes += boot_notes(target, f, kvm_dev)
    if target == "seal" and f.stick_wanting:
        from nonos_qwen_tier.stick import line
        first += [line(*w) for w in f.stick_wanting]
    if target == "usb" and (f.wsl or f.container):
        machine.append("a USB disk: WSL2 and containers see none, so write the image from Linux or macOS itself")
    if target == "inspect" and not f.objdump:
        pin = f" --toolchain {f.toolchain}" if f.toolchain else ""
        machine.append(f"llvm-objdump of the pinned toolchain: make inspect reads the program with it; "
                       f"rustup component add llvm-tools-preview{pin} installs it")
    if target == "gate":
        if not virtualized(f):
            machine.append(f"{kvm_dev} (readable and writable) on an x86_64 machine: the gate boots under KVM; run it on a KVM host")
        if not f.git:
            machine.append("git: the gate checks out the commit it runs")
        if not f.clean:
            first.append("a clean checkout: the gate refuses local changes to tracked files; commit or stash them")
        if f.free_gb < min_free_gb:
            machine.append(f"disk: {f.free_gb} GB free, the gate needs {min_free_gb} GB")
    return ([("machine", l) for l in machine] + [("first", l) for l in first] + [("note", l) for l in notes])


def needs(target, f, **kw):
    """The lines for `target` and facts `f`, missing ones first."""
    return [("note " if kind == "note" else "missing ") + line for kind, line in wants(target, f, **kw)]
