# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The machine a boot in QEMU is given: one row for each thing that is chosen
about it. The saved file, the options of nonos-config, what it shows and the
Makefile variables all follow this table; no build reads any of it."""

import re
from dataclasses import dataclass

# 256 is MAX_CPUS of the kernel (src/smp/constants.rs); no count is the
# default of nonos-qemu.
MAX_CPUS = 256
# What the installer takes at least, and the most nonos-qemu makes (options.py).
BLANK_LEAST, BLANK_MOST = 3, 2048
MEMORY = re.compile(r"[1-9][0-9]{0,5}[GM]\Z")
SCREEN = re.compile(r"[1-9][0-9]{2,3}x[1-9][0-9]{2,3}\Z")
# A path make and a shell take as it is written.
PATH = re.compile(r"[A-Za-z0-9._/~+-]+\Z")


@dataclass(frozen=True)
class Field:
    name: str           # of Choice, and with NONOS_BOOT_ of the saved file
    make: str           # the variable of make boot
    label: str
    key: str            # in the JSON of nonos-config
    says: str           # what it takes, for a refusal
    values: tuple = ()  # all it takes, or
    form: object = None     # the pattern, or
    least: int = 0          # the range of a number; these three also take
    most: int = 0           # nothing at all, which is the default
    absent: str = ""        # what make takes where the file does not say

    @property
    def config(self):
        return "NONOS_BOOT_" + self.make

    @property
    def flag(self):
        return "--boot-" + self.make.lower().replace("_", "-")

    def takes(self, value):
        if self.values:
            return value in self.values
        if not value:
            return True
        if self.form:
            return bool(self.form.match(value))
        return value.isascii() and value.isdigit() and self.least <= int(value) <= self.most


FIELDS = (
    Field("smp", "SMP", "CPUs of a boot", "cpus", f"a number from 1 to {MAX_CPUS}", least=1, most=MAX_CPUS),
    Field("iommu", "IOMMU", "IOMMU of a boot", "iommu", "off, intel or amd", ("off", "intel", "amd"), absent="off"),
    Field("gpu", "GPU", "display of a boot", "display", "virtio-gpu, gop or bga", ("virtio-gpu", "gop", "bga"), absent="virtio-gpu"),
    Field("mem", "MEM", "memory of a boot", "memory", "a size such as 8G or 4096M", form=MEMORY),
    Field("tpm", "TPM", "TPM of a boot", "tpm", "crb, tis or none", ("crb", "tis", "none"), absent="crb"),
    Field("net", "NET", "network of a boot", "network", "nat, isolated or off", ("nat", "isolated", "off"), absent="nat"),
    Field("capture", "CAPTURE", "network capture of a boot", "capture", "on or off", ("off", "on"), absent="off"),
    Field("data", "DATA", "disk of a boot", "disk", "virtio, nvme or ahci", ("virtio", "nvme", "ahci"), absent="virtio"),
    Field("blank", "BLANK", "blank disk of a boot, in GiB", "blank_disk_gib", f"a number from {BLANK_LEAST} to {BLANK_MOST}",
          least=BLANK_LEAST, most=BLANK_MOST),
    Field("screen", "SCREEN", "screen of a boot", "screen", "a size such as 1280x800", form=SCREEN),
    Field("packages", "PACKAGE_DRIVE", "packages drive of a boot", "packages_drive", "the path of a drive image", form=PATH),
    Field("models", "MODEL_DRIVE", "models drive of a boot", "models_drive", "the path of a drive image", form=PATH),
)
BY_NAME = {f.name: f for f in FIELDS}


def faults(choice):
    return [f"the {f.label} must be {f.says}: {getattr(choice, f.name)}" for f in FIELDS if not f.takes(getattr(choice, f.name))]


def of_file(cfg):
    """{field: value} of the values of a saved file."""
    return {f.name: cfg.get(f.config, "") or f.absent for f in FIELDS}


def tidy(choice):
    """`choice` with each number written one way."""
    return choice.but(**{f.name: str(int(v)) for f in FIELDS if f.most and (v := getattr(choice, f.name))})
