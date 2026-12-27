# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a person may want to build, and the choice each makes: a profile of
the flake or a feature of Cargo.toml, less what the goal does not ask for, and
with all that its parts need."""

from dataclasses import dataclass

from . import full
from .choice import of_seed
from .jobs import mended


@dataclass(frozen=True)
class Goal:
    name: str
    about: str
    seeds: tuple        # the first of these the tree has
    less: tuple = ()    # the components the goal leaves out
    more: tuple = ()    # and those it adds
    alone: bool = False # nothing is added to it, whatever its parts would do more with
    said: tuple = ()    # what it gives less than its seed promises, in words


GOALS = (
    Goal("Desktop", "Browser, files, music, wallet.", ("standard", "qemu"), ("nsh-front", "nsh-attest")),
    Goal("Private laptop", "The desktop, for a real machine.", ("hardened",),
         said=("Unlike hardened, it starts without Secure Boot or a TPM.",)),
    Goal("Server", "The desktop, and remote login.", ("server",)),
    Goal("Air-gapped", "Keys and papers. It has no network.", ("airgapped",), alone=True),
    Goal("Small system", "A screen, a keyboard and a Terminal.", ("microkernel-terminal-only", "minimal"), (),
         ("driver-usb-hid", "power", "acpi")),
    # The list make full builds (full.py): every app and service a person can
    # use, on the standard profile; no test, and no driver held back.
    Goal("Everything", "Every app and service, on the standard system.", ("everything",)),
)


def choice_of(goal, cat):
    """The choice of a goal, or None where the tree has none of its seeds."""
    for name in goal.seeds:
        try:
            c = of_seed(cat, name)
        except KeyError:
            continue
        on = c.on - set(goal.less) | set(goal.more) & set(cat.metas)
        # The production loader starts nowhere until somebody signs it for the
        # firmware of a machine, and no target here does. standard-qemu is the
        # standard loader by another name (nonos-bootloader/Cargo.toml), and a
        # goal is built for a real machine, so every goal names standard.
        c = c.but(on=on, options=c.options - {"capsule-serial-debug"},
                  loader="standard" if c.loader in ("production", "standard-qemu") else c.loader)
        if goal.alone:
            return c
        # The loader stays what the goal says: a laptop is not a virtual machine.
        return mended(c.but(loader="standard"), cat).but(loader=c.loader)
    return None


def has(choice, cat):
    """What a person asks first about a system: a line on what it has, one on what it has not,
    and one when it may start with its devices reaching all memory."""
    on = lambda handle: cat.gives((handle,), choice.on)
    facts = (("Wi-Fi", on("wifi")), ("remote login", on("remote-login")), ("Tide", on("tide")), ("an installer", on("app.install")))
    unconfined = ["It can start with no IOMMU, a disk and a screen then reaching all memory."] * (
        "nonos-dma-unconfined-posture" in choice.options)
    yes = [name for name, there in facts if there]
    no = [name.replace("an ", "") for name, there in facts if not there]
    listed = lambda some, word: " and ".join([", ".join(some[:-1])] * (len(some) > 1) + some[-1:]) if word else ""
    has_ = "With " + listed(yes, True) + "." if yes else ""
    return [line for line in (has_, "No " + ", no ".join(no) + "." if no else "") if line] + unconfined


def left_out(cat):
    """What Everything leaves out: (tests, [(component, why)] of the rest), as
    full.py says."""
    rest = set(cat.metas) - full.components(cat)
    tests = {s for s in rest if full.is_test(cat, s)}
    return sorted(tests), [(s, full.LEFT_OUT.get(s, "")) for s in sorted(rest - tests)]
