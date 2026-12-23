# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What of a choice starts but cannot do its job, and what to turn on so that
it can. The needs are those each Capsule.mk declares; the kernel builds such a
choice all the same, so nobody else says it."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Broken:
    slug: str           # the component, or "" for the image as a whole
    text: str
    whole: bool         # it does nothing at all, not only less
    fix: tuple = ()     # the components that put it right
    values: tuple = ()  # and the settings, as (field, value)


# What is lost without a class of driver, where the need itself does not say it.
LOST = {"disk": "your files are gone when the machine turns off"}


# The driver each display and each data disk of a boot is for, and that of its
# network card and of the blank disk (tools/nonos_qemu/machine.py).
SCREENS = {"virtio-gpu": "driver.virtio_gpu0", "bga": "driver.bga0", "gop": "driver.bootfb0"}
DISKS = {"virtio": "driver.virtio_blk0", "nvme": "driver.nvme0", "ahci": "driver.ahci0"}
CARD, BLANK = "driver.virtio_net0", "driver.nvme0"


def components(on, cat):
    """[Broken] of the components `on`, those that do nothing first."""
    out = []
    for s in sorted(set(on) & set(cat.metas)):
        lacks = cat.lacks(s, on)
        if lacks:
            words = " and ".join(cat.call(n) for n in lacks)
            out.append(Broken(s, f"{s} does not work: it needs {words}", True, tuple(cat.wanted(s, on))))
    less = []
    for s in sorted(set(on) & set(cat.metas)):
        for need in cat.metas[s].wants if not cat.lacks(s, on) else ():
            if not cat.gives(need, on):
                lost = f": {LOST[need[0]]}" if need[0] in LOST else ""
                less.append(Broken(s, f"{s} does less without {cat.call(need)}{lost}", False, tuple(cat.first(need))))
    # Power Off is in the menu bar of the desktop; the button of the machine goes through acpi.
    off = [(name,) for name in ("power", "acpi")]
    if "power" in cat.givers and not cat.gives(("desktop_shell",), on) and not all(cat.gives(n, on) for n in off):
        less.append(Broken("", "nothing in this image turns the machine off: no desktop, and no power button without power and acpi",
                           False, tuple(s for n in off for s in cat.first(n) if s not in on)))
    if not any(cat.metas[s].reach for s in set(on) & set(cat.metas)):
        out.insert(0, Broken("", "nobody can use this image: it has no program with a window and no remote login", True))
    return out + less


def parts(choice, cat):
    """[Broken] of the disks and the card of a boot no component drives, where
    another of the kind is there: without any, the components say it."""
    out = []
    for asked, kind, handle, what, lost in (
            (True, "disk", DISKS.get(choice.data, ""), f"its disk is on {choice.data}", "your files are gone when it turns off"),
            (choice.net != "off", "nic", CARD, "its network card is virtio", "it has no network"),
            (choice.blank, "disk", BLANK, "the blank disk is on nvme", "the installer does not see it")):
        if asked and cat.gives((kind,), choice.on) and not cat.gives((handle,), choice.on) and cat.meets((handle,)):
            out.append(Broken("", f"a start in QEMU finds no driver, {what}: {lost}", False, tuple(cat.first((handle,)))))
    return out


def starts(choice, cat):
    """[Broken] of a start of the image in QEMU, on the machine of the choice."""
    out = []
    if choice.loader == "production":
        out.append(Broken("", "it starts nowhere as it is built: the production loader wants Secure Boot, and nothing here signs "
                          "it with a key the firmware trusts", True, values=(("loader", "standard"),)))
    elif choice.iommu == "off" and "nonos-dma-unconfined-posture" in choice.options and "nonos-agentproof" not in choice.options:
        out.append(Broken("", "a start in QEMU stops until you turn DMA protection off in the boot menu: the IOMMU is off",
                          False, values=(("iommu", "intel"),)))
    elif choice.iommu == "off":
        out.append(Broken("", "it does not start in QEMU: the IOMMU is off, and this image never starts without one", True,
                          values=(("iommu", "intel"),)))
    screen = SCREENS.get(choice.gpu)
    if any(m.handle == "compositor" for m in (cat.metas[s] for s in choice.on if s in cat.metas)) and not cat.gives((screen,), choice.on):
        some = cat.meets((screen,))
        other = [gpu for on in (choice.on, cat.metas) for gpu, handle in SCREENS.items() if cat.gives((handle,), on)]
        out.append(Broken("", f"a start in QEMU shows no desktop: no component drives the display {choice.gpu}", True,
                          tuple(some[:1]), () if some or not other else (("gpu", other[0]),)))
    return out + parts(choice, cat)


def gathered(some):
    """`some` with the components that lack the same as one entry."""
    mark = " does not work: it needs "
    same = {}
    for b in some:
        same.setdefault(b.text.split(mark, 1)[1] if mark in b.text else b, []).append(b)
    out = []
    for why, those in same.items():
        if len(those) == 1:
            out += those
            continue
        names = ", ".join(b.slug for b in those)
        fix = tuple(dict.fromkeys(s for b in those for s in b.fix))
        out.append(Broken(those[0].slug, f"{len(those)} components do not work, they need {why}: {names}", True, fix))
    return out


def broken(choice, cat):
    """[Broken] of a choice, what does nothing at all first."""
    return sorted(gathered(components(choice.on, cat)) + starts(choice, cat), key=lambda b: not b.whole)


def mended(choice, cat):
    """`choice` with all that puts right what is broken."""
    before = None
    while choice != before:
        before = choice
        for b in broken(choice, cat):
            on = choice.on | set(b.fix)
            for s in b.fix:
                on |= set(cat.wanted(s, on))
            choice = choice.but(on=frozenset(on), **dict(b.values))
    return choice
