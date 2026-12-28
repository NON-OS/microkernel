# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the rules of nonos_need read of this machine and checkout, gathered
once. Nothing here starts a build, and nothing needs more than the Python
standard library of the python3 macOS ships."""

import os
import platform
import shlex
import shutil
import subprocess
from dataclasses import dataclass

# What make full builds and make boot-full boots: the development twin of the
# standard profile (tools/nix/config.nix), sealed by tools/nonos-dev-image.
FULL_ATTR = "standard-dev"
DEV_IMAGES = "target/dev/tree/target/release"
FULL_IMAGE = f"{DEV_IMAGES}/{FULL_ATTR}/nonos.img"
# The stamp make test-image writes beside the test image (tools/nonos_test_image).
TEST_STAMP = "target/dev/test-image.json"
SEALED_IMAGES = "target/release"
# The kernel make image packs (tools/nonos_own_image, KERNEL).
OWN_KERNEL = "target/esp/EFI/nonos/kernel.bin"
# The kernel key of the set make image makes (tools/nonos_own_keys, there).
OWN_KEYS = ".nonos-keys/kernel_mldsa65.seed"
# The disk of a WSL2 distribution is one file on this drive of Windows, which
# grows as the build writes and does not shrink by itself.
WINDOWS_DRIVE = "/mnt/c"
# There while systemd runs the machine, as sd_booted(3) asks it.
SYSTEMD = "/run/systemd/system"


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
    host: str = "Linux-x86_64"      # system and CPU, as HOST of mk/top/host.mk
    store_gb: int = 1 << 20         # free space where /nix is
    windows_gb: int = 1 << 20       # free space of the Windows drive under WSL2
    mem_gb: int = 1 << 10           # memory of the machine
    cores: int = 1 << 10
    checkout: bool = True           # git answers here: no unpacked archive
    built: bool = False             # an earlier build left its output here
    own_image: bool = True          # the kernel make image packed
    dev_image: bool = True          # an image make dev-image or full sealed
    sealed_image: bool = True       # an image make seal sealed
    own_keys: bool = False          # the development keys make image signs with
    wsl: bool = False
    container: bool = False
    systemd: bool = True            # systemd runs the services here
    selinux: bool = False           # SELinux refuses, not only reports
    windows_files: bool = False     # the checkout is on a Windows drive, seen from WSL2
    space_in_path: bool = False
    languages_mb: int = 0           # what the language images of make full take (nonos_dev_image/medium.py)
    objdump: bool = True            # the llvm-objdump of the pinned toolchain runs
    toolchain: str = ""             # the toolchain rust-toolchain.toml pins
    # The files of the Qwen tier the seal lays on the stick and does not
    # fetch once started, each (path, bytes, sha256), those not there yet.
    stick_wanting: tuple = ()


def found(command):
    """Whether the program a make command line starts with can be run: NIX
    may name another nix, or a command standing in for it."""
    try:
        words = shlex.split(command)
    except ValueError:
        return False
    return bool(words) and shutil.which(words[0]) is not None


def host():
    """System and CPU, as HOST of mk/top/host.mk says it: a shell under
    Rosetta says x86_64 on Apple silicon, so the CPU itself is asked."""
    system, machine = platform.system(), platform.machine()
    if (system, machine) == ("Darwin", "x86_64"):
        try:
            r = subprocess.run(["sysctl", "-n", "hw.optional.arm64"], capture_output=True, text=True, check=False)
        except OSError:
            r = None
        if r and r.stdout.strip() == "1":
            machine = "arm64"
    return f"{system}-{machine}"


def free_gb(path):
    """Free GiB of the filesystem that holds `path`, or would."""
    path = os.path.abspath(path)
    while not os.path.exists(path):
        path = os.path.dirname(path)
    return shutil.disk_usage(path).free // (1 << 30)


def mem_gb():
    try:
        return (os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES") + (1 << 29)) >> 30
    except (OSError, ValueError):
        return 1 << 10


def in_wsl():
    try:
        with open("/proc/sys/kernel/osrelease", encoding="utf-8") as f:
            return "microsoft" in f.read().lower()
    except OSError:
        return False


def enforcing(path=""):
    """Whether SELinux is on and refuses what its policy does not allow."""
    try:
        with open(path or "/sys/fs/selinux/enforce", encoding="ascii") as f:
            return f.read().strip() == "1"
    except (OSError, ValueError):
        return False


def images(root, folder):
    """The images sealed below `folder`, one a profile, by name."""
    base = os.path.join(root, folder)
    names = sorted(os.listdir(base)) if os.path.isdir(base) else []
    return [f"{folder}/{n}/nonos.img" for n in names if os.path.isfile(os.path.join(base, n, "nonos.img"))]


def in_checkout(root):
    """Whether git, which every build asks for its files, answers at `root`."""
    r = subprocess.run(["git", "-C", root, "rev-parse", "--git-dir"], capture_output=True, check=False)
    return r.returncode == 0


def clean_tree(root):
    r = subprocess.run(["git", "status", "--porcelain", "--untracked-files=no"], cwd=root,
                       capture_output=True, text=True, check=False)
    return r.returncode == 0 and not r.stdout.strip()


def objdump(root):
    """(whether the llvm-objdump make inspect reads programs with is there, the
    toolchain it comes with), as tools/nonos_inspect/disasm.py finds it."""
    from nonos_inspect import disasm
    try:
        disasm.find(root)
    except disasm.Missing:
        return False, disasm.channel(root) or ""
    return True, disasm.channel(root) or ""


def stick_wanting(root, deep):
    """The files of the stick tier not where the seal reads them
    (nonos_qwen_tier/stick.py); `deep` reads each whole for its sha256."""
    from nonos_qwen_tier import stick
    return tuple(stick.wanting(root, deep=deep))


def languages_mb(root):
    """The MB the language images of make full take here, or 0 where the tree
    pins none (nonos_dev_image/medium.py room_mb)."""
    try:
        from nonos_dev_image import medium
        return medium.room_mb(root)
    except (OSError, ValueError, KeyError, ImportError):
        return 0


def gather(root, config_path, kvm_dev="/dev/kvm", nix="nix", deep=False):
    """The facts of this machine and the checkout at `root`; `nix` is the
    command make runs for nix (NIX). `deep` reads the files of the stick tier
    whole, for their sha256, as only make seal asks; else their sizes."""
    git = shutil.which("git") is not None
    checkout = git and in_checkout(root)
    wsl = in_wsl()
    has_objdump, toolchain = objdump(root)
    there = lambda rel: os.path.exists(os.path.join(root, rel))
    return Facts(
        nix=found(nix),
        git=git,
        kvm=os.access(kvm_dev, os.R_OK | os.W_OK),
        free_gb=free_gb(root),
        clean=not checkout or clean_tree(root),
        config=os.path.isfile(config_path),
        full_image=there(FULL_IMAGE),
        test_image=there(TEST_STAMP),
        host=host(),
        store_gb=free_gb("/nix/store"),
        windows_gb=free_gb(WINDOWS_DRIVE) if wsl and os.path.isdir(WINDOWS_DRIVE) else 1 << 20,
        mem_gb=mem_gb(),
        cores=os.cpu_count() or 1,
        checkout=checkout,
        built=there("result") or bool(images(root, DEV_IMAGES)) or there(OWN_KERNEL),
        own_image=there(OWN_KERNEL),
        dev_image=bool(images(root, DEV_IMAGES)),
        sealed_image=bool(images(root, SEALED_IMAGES)),
        own_keys=there(OWN_KEYS),
        wsl=wsl,
        container=there("/.dockerenv") or there("/run/.containerenv"),
        systemd=os.path.isdir(SYSTEMD),
        selinux=enforcing(),
        windows_files=wsl and os.path.abspath(root).startswith("/mnt/"),
        space_in_path=any(c.isspace() for c in os.path.abspath(root)),
        objdump=has_objdump,
        toolchain=toolchain,
        stick_wanting=stick_wanting(root, deep),
        languages_mb=languages_mb(root),
    )
