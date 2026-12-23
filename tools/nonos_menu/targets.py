# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The make targets the menu starts, in the order a stranger needs them. What
each does is what its ## line in the Makefiles says (tools/nonos_make_help);
only whose key signs it is said here."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Target:
    name: str
    about: str
    signs: str = ""             # one phrase on keys, for a list
    keys: str = ""              # the same in full
    config: bool = False        # reads the saved choice, so save it first
    boots: bool = False         # takes SMP=, IOMMU= and GPU=


LOCAL = "signed with the local development key", ("It is signed with the local development key of this checkout. No release key is needed.")
THROWAWAY = "sealed with throwaway keys", ("It is sealed with throwaway keys, made for it and used by nothing else. No release key is needed.")
NONE = "signs nothing", "It signs nothing. No release key is needed."
GROUPS = (
    ("Build", (
        Target("image", "your configuration as a bootable image, proved", *LOCAL, config=True),
        Target("dev-image", "the QEMU desktop with Tide and the City, to work on", *THROWAWAY, config=True),
        Target("full", "the full system, every driver included", *THROWAWAY),
        Target("build", "kernel, capsules, userland and loader, unsigned", *NONE))),
    ("Boot", (
        Target("boot-image", "the image of your configuration, in a window", *NONE, config=True, boots=True),
        Target("dev-boot", "the development image", *NONE, config=True, boots=True),
        Target("boot-full", "the full system, with a software TPM", *NONE, config=True, boots=True),
        Target("boot", "the sealed image, with a software TPM", "needs no key", "Booting needs no key. The seal it boots was made with "
               "the release keys, which only the maintainers hold.", config=True, boots=True))),
    ("Test", (
        Target("check", "every proof crate and static check", *NONE),
        Target("selftest", "the attack boots, and a verdict on every attempt", *THROWAWAY),
        Target("twice", "two builds of one source, compared byte for byte", *NONE),
        Target("gate", "the release gate of this commit, on a KVM host", *NONE))),
    ("Write", (
        Target("usb", "an image to a USB stick, once you confirm the disk", "needs no key", "Writing needs no key. It asks for "
               "the password of an administrator, since it writes to a disk."),
        Target("seal", "a build into a release image", "needs the release keys", "This one needs the release keys, which only the maintainers "
               "hold. make image and make dev-image need none. The menu does not start it."))),
)
ALL = tuple(t for _, group in GROUPS for t in group)
BY_NAME = {t.name: t for t in ALL}


def command(target, choice=None, extra=()):
    """The words of the command that starts a target. The machine of a boot is
    read from .nonos-config by make itself, so it is not said twice."""
    return ["make", target.name, *extra]
