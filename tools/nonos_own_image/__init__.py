# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""An image of your own, from make: what .nonos-config asks for, refused
before the build when the kernel cannot build it, and proved after.

make menu writes .nonos-config: the capsules chosen and the kernel features
they need (NONOS_CUSTOM_FEATURES). make image first checks that set: every
name is a feature of Cargo.toml, and no compile_error! of the kernel goes
off for it (guards.py), each refusal said in the kernel's own words. After
the build it proves the result: the kernel the ESP holds was built with
exactly the features asked (the record every kernel build writes,
$(TARGET_DIR)/kernel.profile), and it writes target/own-image.json with the
config, both feature lists and the sha256 of the kernel and the loader."""

import hashlib
import json
import re
from pathlib import Path

from . import guards

RECORD = "target/kernel.profile"
KERNEL = "target/esp/EFI/nonos/kernel.bin"
LOADER = "target/esp/EFI/Boot/BOOTX64.EFI"
PROOF = "target/own-image.json"
# The build adds this unless NONOS_SMP=0 (mk/05-smp.mk, NONOS_SMP_FEATURE).
SMP = "nonos-smp"
LINE = re.compile(r"^([A-Z_][A-Z0-9_]*)\s*[:?]?=\s*(.*?)\s*$")
NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.+-]*\Z")


class ConfigError(ValueError):
    pass


def read_config(text):
    """The variables of a .nonos-config, a Make fragment of NAME := VALUE."""
    out = {}
    for n, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        m = LINE.match(line)
        if not m:
            raise ConfigError(f"line {n}: not NAME := VALUE")
        out[m.group(1)] = m.group(2)
    return out


def asked(cfg):
    """The kernel features a config builds: its custom features, or its
    profile's name when it has none (mk/20-build.mk, FROM_CONFIG_FEATURES)."""
    custom = [f.strip() for f in cfg.get("NONOS_CUSTOM_FEATURES", "").split(",") if f.strip()]
    for f in custom:
        if not NAME.match(f):
            raise ConfigError(f"NONOS_CUSTOM_FEATURES: {f!r} is not a feature name")
    if custom:
        return custom
    profile = cfg.get("NONOS_PROFILE", "").strip()
    if not profile or profile == "custom":
        raise ConfigError("no NONOS_CUSTOM_FEATURES and no profile to build")
    if not NAME.match(profile):
        raise ConfigError(f"NONOS_PROFILE: {profile!r} is not a profile name")
    return [profile]


def with_smp(features, smp):
    return list(features) + ([SMP] if smp and SMP not in features else [])


# Features of Cargo.toml no kernel for NONOS builds with, and why.
HOST_ONLY = {"std": "builds the kernel for the tests of the host, not for NONOS (Cargo.toml)",
             "nonos-matrix-usb-probe": "is a boot-matrix probe; only the matrix USB kernel builds it "
                                       "(mk/40-boot-verify.mk)"}
NOT_IN_IMAGE = re.compile(r"^CAPSULE_NOT_IN_IMAGE\s*:=\s*1\s*$", re.M)
FEATURE = re.compile(r"^CAPSULE_FEATURE\s*:=\s*(\S+)\s*$", re.M)


def outside(root, features):
    """The features a kernel for NONOS cannot be built with though no guard
    says so: one for the host or the boot matrix alone, and one whose capsule its Capsule.mk
    keeps out of every image, so nothing builds what the kernel would embed."""
    kept_out = {}
    for mk in sorted(Path(root, "userland").glob("*/Capsule.mk")):
        text = mk.read_text(encoding="utf-8", errors="replace")
        name = FEATURE.search(text)
        if name and NOT_IN_IMAGE.search(text):
            kept_out[name.group(1)] = mk.relative_to(root).as_posix()
    return ([f"refused: {f} {HOST_ONLY[f]}" for f in features if f in HOST_ONLY]
            + [f"refused: {f} names a capsule no image carries ({kept_out[f]})" for f in features if f in kept_out])


def check(root, cfg, smp=True, found=None):
    """The lines that refuse a build of `cfg`; [] when it can be built."""
    features = with_smp(asked(cfg), smp)
    lines = [f"missing feature {f}: Cargo.toml defines no such kernel feature; run make menu again"
             for f in guards.unknown(root, features)]
    if lines:
        return lines
    found = guards.sites(root) if found is None else found
    on = guards.closure(root, features)
    return outside(root, features) + [f"refused: {s.message} ({s.file}:{s.line})" for s in guards.refusals(found, on)]


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def prove(root, cfg, config_bytes, smp=True):
    """(lines that say the result is not what was asked, the proof record).
    The record of the last kernel build has to name the asked features,
    with nonos-smp when the build adds it, and the ESP has to hold a kernel
    and a loader."""
    root = Path(root)
    want = with_smp(asked(cfg), smp)
    rec = root / RECORD
    if not rec.is_file():
        return [f"no {RECORD}: no kernel build recorded what it built; run make image again"], None
    lines = rec.read_text().splitlines()
    built = [f for f in (lines[1] if len(lines) > 1 else "").split(",") if f]
    problems = []
    if set(built) - {SMP} != set(want) - {SMP}:
        extra, lost = sorted(set(built) - set(want) - {SMP}), sorted(set(want) - set(built) - {SMP})
        problems.append(f"the kernel was built as {lines[0] if lines else '?'}, not as asked"
                        + (f"; it has {', '.join(extra)}" if extra else "")
                        + (f"; it lacks {', '.join(lost)}" if lost else "") + "; run make image again")
    if smp and SMP not in built:
        problems.append(f"the kernel was built without {SMP}, which the build adds unless NONOS_SMP=0; run make image again")
    for f in (KERNEL, LOADER):
        if not (root / f).is_file():
            problems.append(f"no {f}: the image was not packed; run make image again")
    if problems:
        return problems, None
    record = {"config_sha256": hashlib.sha256(config_bytes).hexdigest(), "asked": want, "built": built,
              "built_as": lines[0], "slugs": cfg.get("NONOS_CUSTOM_SLUGS", "").split(),
              "kernel": KERNEL, "kernel_sha256": sha256(root / KERNEL),
              "loader": LOADER, "loader_sha256": sha256(root / LOADER)}
    return [], record


def write(root, record):
    path = Path(root) / PROOF
    path.write_text(json.dumps(record, indent=1, sort_keys=True) + "\n")
    return path
