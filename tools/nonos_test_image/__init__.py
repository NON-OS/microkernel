# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The shared test image: one development image that every row waiting for
a boot runs on, so that one boot closes many rows.

It is the standard profile's development twin, with first-boot setup, Docs
and the media apps the standard kernel already carries, and on top: Tide
(--tide), the image viewer, every runtime runner a row of rows.toml names,
and the packages drive of --rust-drive for /pkg. The runner features are
read from the rows, never listed here, so the image holds what the rows
need. tools/nonos-test-image builds it and writes a stamp beside it: the
image's sha256, what it was built with, and the least memory its kernel
boots in (nonos_dev_image/kernel_fit.py). tools/nonos-drive-rows runs only
on an image whose sha256 the stamp names.

A row that installs an app image from the stick names it on a `# Medium:`
line of its steps file; the image then carries each such image and its
chunk list at /toolchains/linux, as a full image carries the languages
(nonos_dev_image/medium.py), from the folder tools/nonos-mirror-folder
makes, each held to its pin before the build.

A row that asks engine.tide for a Qwen tier names it on a `# Models:`
line, and its machine is the guest of a class of engine.tide that holds the
tier in memory (`--mem class-4g`, abi/engine.toml). The tiers are fetched
to their pins before the build and packed on a models drive signed with
the throwaway anchor of the copy (models.py); the stamp names it, and
tools/nonos-drive-rows gives it to the boots of those rows alone.

Before any build, tools/nonos-test-image judges the store's loaded bound
from the sizes the build machine measured (sizes.py, store-sizes.txt) and
says how much room is left. The packs of java-test and r-test are not in
the store: the seal lays them in NONOS-TOOLS (tools/nonos_seal/test_region.py)."""

import hashlib
import json
from pathlib import Path

from nonos_qemu.install_target import carries_tools

from . import models

PROFILE = "standard"
ATTR = f"{PROFILE}-dev"
IMAGE = f"target/dev/tree/target/release/{ATTR}/nonos.img"
DRIVE = "target/dev/tree/target/dev/pkg-rust.img"
STAMP = "target/dev/test-image.json"
# Beside what the rows name: apps of the image a person opens by hand.
EXTRA = ("nonos-capsule-image-viewer",)
REGISTRY = "tools/nonos_test_image/rows.toml"
# What the walk boots every machine with: the sealed stick as hardware boots
# it, so its NONOS-TOOLS partition is there and /toolchains is not empty. The
# other boot of nonos-qemu lays the ESP out as a FAT folder beside a data disk
# and drops the partition table, toolchains and all.
BOOT = ("--stick",)
# The halves the test image can also be built in, so that one still gives
# rows when the other does not build: "runners", the rows that run a
# language runner made from an upstream toolchain (an entry of the capsule
# catalogue with `prebuilt`), the longest part of the build; "desktop", every
# other row; "all", every row on one image.
SETS = ("all", "desktop", "runners")
CATALOGUE = "tools/nix/capsules.json"


class StampError(ValueError):
    pass


def runner_features(root):
    """The kernel features of the capsules made from an upstream toolchain."""
    return frozenset(e["feature"] for e in json.loads((Path(root) / CATALOGUE).read_text()) if e.get("prebuilt"))


def pick(root, rows, which):
    """The rows of set `which` (SETS), in registry order."""
    if which not in SETS:
        raise StampError(f"{which!r} is not one of {', '.join(SETS)}")
    if which == "all":
        return list(rows)
    runners = runner_features(root)
    return [r for r in rows if bool(set(r.features) & runners) == (which == "runners")]


def check_set(record, which):
    """Refuse a stamp written for another set than the rows to walk."""
    built = record.get("set", "all")
    if built != which:
        raise StampError(f"{STAMP} is a test image for the {built} rows, not the {which} rows; "
                         f"run tools/nonos-test-image --set {which}")


def features(rows):
    """Every kernel feature the test image adds to its profile's twin."""
    return sorted(set(EXTRA).union(*(r.features for r in rows)))


def drive_needed(rows):
    return any(r.drive for r in rows)


# Where the app images the rows install from the stick are laid, as the
# bundle `linux` of NONOS-TOOLS (tools/nonos_dev_image/medium.py), from the
# folder tools/nonos-mirror-folder makes.
MEDIUM_TREE = "target/dev/test-medium-linux"


def images(rows):
    """The app images the rows install from the stick, sorted, each once."""
    return sorted(set().union(*(r.images for r in rows)))


def build_args(rows, without=()):
    """The arguments of tools/nonos-dev-image that build the test image,
    the app images of `without` left off the stick (lacking.py)."""
    args = ["--profile", PROFILE, "--tide"]
    if drive_needed(rows):
        args.append("--rust-drive")
    for f in features(rows):
        args += ["--with-feature", f]
    if set(images(rows)) - set(without):
        args += ["--toolchain", f"linux={MEDIUM_TREE}"]
    return args


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def kernel_of(root):
    """The kernel file of the image at `root`, as the loader reads it."""
    from nonos_kernel_replay import esp
    try:
        return esp.kernel_of(Path(root) / IMAGE)
    except esp.EspError as e:
        raise StampError(f"{IMAGE}: no kernel to measure: {e}") from None


def least_memory_mib(root):
    """The least memory, in MiB, the system of the image at `root` starts
    in, as its loader counts it before the handoff: what is in place by
    then (the kernel file and its segments, the copies of the loader and
    the store, the firmware), and what the services and the kernel heap
    take after it."""
    from nonos_dev_image import kernel_fit
    from nonos_kernel_replay import esp
    image, kernel = Path(root) / IMAGE, kernel_of(root)
    try:
        loader = esp.file_of(image, esp.LOADER)
    except esp.EspError as e:
        raise StampError(f"{IMAGE}: no loader to measure: {e}") from None
    with open(image, "rb") as f:
        f.seek(kernel_fit.STORE_AT)
        head = f.read(kernel_fit.STORE_HEAD)
    held = kernel_fit.held(kernel, loader, head)
    return kernel_fit.least_memory(held, *kernel_fit.need(root))


def kernel_mib(root):
    """The kernel file of the image at `root`, in whole MiB, rounded down:
    memory no larger than it cannot hold the file the loader reads."""
    return len(kernel_of(root)) >> 20


def stamp(root, rows, commit, which="all", not_made=None):
    """The record of a test image just built for the rows of set `which`, as
    written beside it: `not_made` is {package: reason} of the app images it
    was built without, and each row that installs one is not run."""
    from . import lacking
    root = Path(root)
    not_made = dict(not_made or {})
    return {"image": IMAGE, "sha256": sha256(root / IMAGE), "commit": commit, "set": which,
            "args": build_args(rows, not_made), "features": features(rows),
            "not_made": not_made, "rows_not_run": lacking.not_run(rows, not_made),
            "drive": DRIVE if drive_needed(rows) else None,
            "models": models.tiers(rows), "models_drive": models.DRIVE if models.tiers(rows) else None,
            "least_memory_mib": least_memory_mib(root), "kernel_mib": kernel_mib(root)}


def check(root, record):
    """The image the stamp names, and its packages drive (or None), when the
    image on disk is the one the stamp was written for; StampError otherwise."""
    root = Path(root)
    if not isinstance(record, dict) or not isinstance(record.get("sha256"), str):
        raise StampError(f"{STAMP}: not a test image stamp; run make test-image")
    img = root / IMAGE
    if not img.is_file():
        raise StampError(f"no {IMAGE}; run make test-image")
    if sha256(img) != record["sha256"]:
        raise StampError(f"{IMAGE} is not the test image {STAMP} names (make full builds the same path); "
                         "run make test-image")
    if not carries_tools(img):
        raise StampError(f"{IMAGE} is not a sealed stick image: its partition table names no NONOS-TOOLS "
                         "partition, so /toolchains would be empty; run make test-image")
    drive = record.get("drive")
    if drive is not None:
        if drive != DRIVE or not (root / DRIVE).is_file():
            raise StampError(f"no packages drive at {DRIVE}; run make test-image")
        return img, root / DRIVE
    return img, None


# The step memory is given in, as QEMU's firmware lays it out in whole steps.
# The guest memory of each class of engine.tide (abi/engine.toml), as a
# row names it: --mem class-4g is the guest that holds coder-1.5b. It is
# refused when the least memory of the image is above it.
from nonos_tide_ladder.table import MEMORY as _TIDE_MEMORY  # noqa: E402

CLASS_MEM = {f"class-{name}": mem for name, mem in _TIDE_MEMORY.items()}
MEM_STEP = 64
# The least memory the firmware boots the loader in, below which no row can
# reach the loader's own refusal.
FIRMWARE_MIB = 128


def machine_args(machine, least=None, kernel=None):
    """The nonos-qemu options of a boot of a row's `machine`: the sealed
    stick (BOOT) and a new TPM, so no row reads what an earlier boot left.
    A --mem of "least" is the least memory the stamp measured for the
    image's kernel, `least` MiB, rounded up to MEM_STEP; "below-least" is
    the image's kernel file, `kernel` MiB, rounded down to MEM_STEP, so the
    file the loader reads does not fit beside the firmware, whatever size
    the kernel grows or shrinks to; "short" is halfway between the two,
    rounded down to MEM_STEP, so the loader reads the kernel and lays out
    its copies and then finds too little left for the system."""
    args = list(machine)
    for i in range(len(args) - 1):
        if args[i] == "--mem" and args[i + 1] in CLASS_MEM:
            need = int(CLASS_MEM[args[i + 1]].rstrip("M"))
            if isinstance(least, int) and least > need:
                raise StampError(f"the system of {IMAGE} needs {least} MiB, more than the {args[i + 1]} "
                                 f"guest of engine.tide ({need} MiB)")
            args[i + 1] = CLASS_MEM[args[i + 1]]
        elif args[i] == "--mem" and args[i + 1] == "least":
            if not isinstance(least, int) or least <= 0:
                raise StampError(f"{STAMP} holds no least memory for --mem least; run make test-image")
            args[i + 1] = f"{-(-least // MEM_STEP) * MEM_STEP}M"
        elif args[i] == "--mem" and args[i + 1] == "below-least":
            if not isinstance(kernel, int) or kernel <= 0:
                raise StampError(f"{STAMP} holds no kernel size for --mem below-least; run make test-image")
            below = kernel // MEM_STEP * MEM_STEP
            if below < FIRMWARE_MIB:
                raise StampError(f"the kernel file of {IMAGE} is {kernel} MiB: memory below it is too little "
                                 f"for the firmware ({FIRMWARE_MIB} MiB) to reach the loader")
            args[i + 1] = f"{below}M"
        elif args[i] == "--mem" and args[i + 1] == "short":
            if not (isinstance(least, int) and isinstance(kernel, int) and 0 < kernel < least):
                raise StampError(f"{STAMP} holds no least memory and kernel size for --mem short; "
                                 "run make test-image")
            args[i + 1] = f"{(kernel + least) // 2 // MEM_STEP * MEM_STEP}M"
    return [*BOOT, *args] + ([] if "--fresh" in args else ["--fresh"])


# The blank target of the kept disk, in GiB: room for the toolchains the
# later boots read ([TOOLS] tools list), which an install lays out only on a
# disk past the data floor, the smallest data volume, the ESP, the tools
# region ceiling and a MiB (nonos_disk layout/plan.rs, Layout::needed), 8321
# MiB with today's ceiling of 6 GiB. Below it the installer leaves them out.
KEPT_TARGET_GB = "10"

# The machine of each boot of the kept disk (rows.KEPT): the sealed stick
# beside a blank NVMe target with a new TPM, for the installer; then the disk
# it wrote, alone, on virtio-blk (the target=virtio-blk lane), with the TPM
# its volume key was sealed to, so never --fresh (tools/nonos_records/boot.py).
KEPT_MACHINE = {
    "install": (*BOOT, "--tpm", "--install-target", KEPT_TARGET_GB, "--fresh"),
    "first": ("--installed", "--lane", "target=virtio-blk", "--tpm"),
    "second": ("--installed", "--lane", "target=virtio-blk", "--tpm"),
}


def models_drive(root, record):
    """The models drive the stamp names, or None when no row names a tier;
    StampError when it is named and not there as a drive of models."""
    drive = record.get("models_drive")
    if drive is None:
        return None
    from nonos_qemu import pkg_drive
    path = Path(root) / drive
    if drive != models.DRIVE or not path.is_file() or pkg_drive.role_of(path) != pkg_drive.ROLES["models"]:
        raise StampError(f"no models drive at {models.DRIVE}, for {', '.join(record.get('models') or [])}; "
                         "run make test-image")
    return path


def read(root):
    try:
        return json.loads((Path(root) / STAMP).read_text())
    except FileNotFoundError:
        raise StampError(f"no {STAMP}; run make test-image") from None
    except ValueError as e:
        raise StampError(f"{STAMP}: {e}") from None
