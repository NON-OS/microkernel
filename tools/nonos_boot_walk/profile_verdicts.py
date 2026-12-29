# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the serial logs of a profile walk must show for the promises of its
profile (tools/nix/config.nix, docs/build/profiles.md), each verdict ok,
FAIL or not run as verdict.chain gives them. Pure: the host tests hand it
recorded and planted logs, and the walk the features of the profile."""

import hashlib
import re

from . import verdict

IMAGE = re.compile(r"\[IMAGE\] features (\d+) sha256 ([0-9a-f]{64})")
SPAWN = re.compile(r"\[SPAWN\] name=(\S+) pid=")
# The end of init's spawns (src/userspace/init), the point core starts to.
SPAWNED = "[INIT] Capsules spawned"
# The capsules a desktop brings up; core promises none of them.
DESKTOP = ("compositor", "desktop_shell", "app.setup_wizard", "wm")
# The press of the ACPI power button on an image with no desktop to ask
# (src/hardware/broker/acpi/leave.rs): core's own way to power off.
BUTTON = "[ACPI] power button pressed, no desktop to ask: powering off"
# The virtio network card QEMU gives a machine on its user network, as the
# kernel lists it on the PCI bus ([PCI] 0:5.0 Ethernet (...)), and the line it prints for a device a
# capsule drives (the boot of a qemu image: [HW] 1af4:1041 02/00 driven by).
NIC_ID = "1AF4:0x0000000000001041"
DRIVEN = "1af4:1041 02/00 driven by"
# What the network capsules are called: a network stack or a network driver.
NETWORK = re.compile(r"^(net\.|driver\.(virtio_net|e1000|e1000e|igb|igc|rtl8139|rtl8169|pcnet|vmxnet3|tulip|"
                     r"iwlwifi|rtl88|mt7921|ixgbe|cdc_|rndis|ax88179|rtl8153|netvsc|bt_usb))")
# An enforcing IOMMU with no unconfined grant (src/memory/iommu): hardened
# takes away the posture that would let a device past it.
ENFORCED = re.compile(r"\[IOMMU\] intel-vt-d present, enforcing=1, unconfined grants=0\b")
# With no unit in service, the posture line and the stop of a build without
# the unconfined posture (no_iommu.rs, no_iommu_stop.rs): built=0 is what
# hardened compiles, and the line no other boot gives.
REFUSED = re.compile(r"\[IOMMU\] posture=refused .*\bbuilt=0\b")
STOPPED = "No IOMMU is confining device DMA. Enable it in firmware to boot this image."
USERSPACE = "[INIT] Starting"
# nsh.front, after the setup that chose Direct, turning a client away for
# a machine that holds no enrolment (capsule_nsh_front unready.rs).
TURNED_AWAY = "[NSH-FRONT] turned away: not enrolled"
BLUETOOTH = "driver.bt_usb"


def digest(names):
    """The digest the kernel prints for these enabled features."""
    return hashlib.sha256("".join(n + "\n" for n in sorted(names)).encode()).hexdigest()


def this_profile(log, features):
    """Whether the last [IMAGE] line of `log` names exactly `features`, the
    enabled set of the profile's development twin (tools/nix/profiles.json):
    the image that started is this profile and no other. None with no line."""
    found = IMAGE.findall(log)
    if not found:
        return None
    count, seen = found[-1]
    return (int(count), seen) == (len(features), digest(features))


def spawned(log):
    """The spawn names in `log`, each without the number an instance carries."""
    return {re.sub(r"\d+$", "", n) for n in SPAWN.findall(log)}


def desktop(log):
    """The first-boot walk of a desktop profile (first.steps, off.steps): to
    the desktop, then the Power key and the leave phase, in order."""
    review = verdict.walked(log)
    open_ = verdict.at(log, verdict.UNLOCKED, review)
    asked = verdict.at(log, verdict.ASKED, open_)
    return review, open_, asked, verdict.at(log, verdict.LEFT, asked)


def core(log, features, off):
    """core: the microkernel and its base capsules, no desktop, started to
    the end of init's spawns, and off by the power button."""
    names = spawned(log)
    done = verdict.at(log, SPAWNED)
    pressed = verdict.at(log, BUTTON, done)
    return verdict.chain(log, [
        ("the image that started is core", this_profile(log, features)),
        ("init spawned the base capsules, the RAM file system and the keyring",
         done >= 0 and {"ramfs", "keyring"} <= names),
        ("no desktop capsule started", done >= 0 and not names & set(DESKTOP)),
        ("the power button powered it off with no desktop to ask", pressed >= 0),
        ("the machine powered itself off", bool(off)),
    ])


def airgapped(log, features, off):
    """airgapped: no network path at all, on a machine QEMU gave a network
    card: nothing drives it and no network capsule starts, to the desktop
    and off."""
    review, open_, asked, left = desktop(log)
    names = spawned(log)
    card = NIC_ID in log
    return verdict.chain(log, [
        ("the image that started is airgapped", this_profile(log, features)),
        ("QEMU gave the machine a network card", card),
        ("setup walked by keys through every screen to its review", review >= 0),
        ("the desktop opened from its lock screen after setup", open_ >= 0),
        ("nothing drove the network card", DRIVEN not in log),
        ("no network stack, network driver or Bluetooth capsule started",
         not any(NETWORK.match(n) for n in names)),
        ("the Power key asked to power off on the desktop", asked >= 0),
        ("power off went through the leave phase after it", left >= 0),
        ("the machine powered itself off", bool(off)),
    ])


def hardened(log, features, off, bare):
    """hardened: the IOMMU enforced with no unconfined grant and no Bluetooth,
    to the desktop and off; and on a machine with no IOMMU (`bare`), the
    boot stopped before any process with the line only a build without the
    unconfined posture gives."""
    review, open_, asked, left = desktop(log)
    return verdict.chain(log, [
        ("the image that started is hardened", this_profile(log, features)),
        ("the IOMMU enforced, with no unconfined grant", bool(ENFORCED.search(log))),
        ("setup walked by keys through every screen to its review", review >= 0),
        ("the desktop opened from its lock screen after setup", open_ >= 0),
        ("no Bluetooth driver started", BLUETOOTH not in spawned(log)),
        ("the Power key asked to power off on the desktop", asked >= 0),
        ("power off went through the leave phase after it", left >= 0),
        ("the machine powered itself off", bool(off)),
    ]) + verdict.chain(bare, [
        ("with no IOMMU the image that started is hardened", this_profile(bare, features)),
        ("with no IOMMU it took no unconfined posture: built=0", bool(REFUSED.search(bare))),
        ("with no IOMMU it stopped and said to enable it in firmware", STOPPED in bare),
        ("with no IOMMU no process started", USERSPACE not in bare),
    ])


def server(log, features, off, answer):
    """server: setup chose Direct, nsh.front answered on its port from the
    host and turned the client away for a machine with no enrolment, and
    off. `answer` is what the host read from the port, None when the walk
    never asked."""
    review, open_, _, _ = desktop(log)
    away = verdict.at(log, TURNED_AWAY, open_)
    asked = verdict.at(log, verdict.ASKED, away)
    return verdict.chain(log, [
        ("the image that started is server", this_profile(log, features)),
        ("setup walked by keys through every screen to its review, Direct chosen", review >= 0),
        ("the desktop opened from its lock screen after setup", open_ >= 0),
        ("nsh.front answered on TCP 2222 from the host", None if answer is None else bool(answer)),
        ("nsh.front turned the client away: the machine is not enrolled", away >= 0),
        ("the Power key asked to power off on the desktop", asked >= 0),
        ("power off went through the leave phase after it", verdict.at(log, verdict.LEFT, asked) >= 0),
        ("the machine powered itself off", bool(off)),
    ])


# The apps of make full (tools/nonos_config/full.py APPS) by the name each
# spawns as: those init starts at boot (src/userspace/init/spawn_plan apps.rs,
# desktop_services.rs, engine.rs), and the tools, which start on demand
# (src/userspace/tool_capsules) and which no step of this walk starts.
FULL_AT_BOOT = {"city": "app.city", "clock": "app.clock", "drives": "drives",
                "image-viewer": "app.image_viewer", "payment": "payment", "tide": "engine.tide"}
FULL_ON_DEMAND = {"agent": "tool.agent", "linux_box": "app.linux.box", "wasm": "tool.wasm"}
RAN = "[LOG] [NONOS] Handoff OK"


def full(log, features, off, carried, catalogue, apps):
    """make full: the development twin of standard with every app and service
    a person can use. To the desktop, each app init starts at boot started,
    no capsule the image does not carry, the Terminal, and off by the Power
    key. `carried` and `catalogue` are the spawn names of the capsules of the
    image and of the tree (nonos_own_image.started.handles), `apps` the words
    of each app (full.APPS). A tool started on demand is not run here."""
    review, open_, _, _ = desktop(log)
    ran = verdict.at(log, RAN, open_)
    asked = verdict.at(log, verdict.ASKED, ran)
    names = spawned(log)
    checks = [
        ("the image that started is the full image", this_profile(log, features)),
        ("setup walked by keys through every screen to its review", review >= 0),
        ("the desktop opened from its lock screen after setup", open_ >= 0),
    ]
    checks += [(f"{label(apps, slug)} started at boot, as {name}", name in names)
               for slug, name in sorted(FULL_AT_BOOT.items())]
    checks += [
        ("no capsule started that the full image does not carry", not names & (catalogue - carried)),
        ("the Terminal ran the command on the desktop", ran >= 0),
    ]
    checks += agent_live(log, ran)
    checks += [
        ("the Power key asked to power off on the desktop", asked >= 0),
        ("power off went through the leave phase after it", verdict.at(log, verdict.LEFT, asked) >= 0),
        ("the machine powered itself off", bool(off)),
    ]
    checks += [(f"{label(apps, slug)} started on demand, as {name}", None)
               for slug, name in sorted(FULL_ON_DEMAND.items()) if slug != "agent"]
    return verdict.chain(log, checks)


# What agent prints of its run (userland/tool_agent print.rs, drive.rs).
AGENT_MODEL = "engine: coder-1.5b: held in memory"
AGENT_ASKS = "run: type yes to have the coder write"
AGENT_RED = re.compile(r"tester(?: \d+)?: (test_\w+\.py): 0 passed, [1-9]\d* failed, \d+ ms, before any code")
AGENT_SHIPPED = re.compile(r"run: (\w+\.py): shipped, sha256 [0-9a-f]{64}")


def agent_live(log, start):
    """The agent run of agent-live.steps, after `start`, as [(what, held)]:
    coder-1.5b held in memory, the sealed tests shown and the yes asked for,
    a sealed test that failed in the box before any code, the same test
    passing in the box after the coder wrote its file, and the file
    shipped with its digest. Only a run the box saw go red, then green,
    passes; the walk types the goal and yes and nothing else."""
    model = verdict.at(log, AGENT_MODEL, start)
    asked = verdict.at(log, AGENT_ASKS, model)
    red = AGENT_RED.search(log, asked) if asked >= 0 else None
    green = None
    if red:
        test = re.escape(red.group(1))
        green = re.compile(rf"tester(?: \d+)?: {test}: [1-9]\d* passed, 0 failed, \d+ ms(?!, before)").search(log, red.end())
    shipped = AGENT_SHIPPED.search(log, green.end()) if green else None
    return [
        ("the agent opened coder-1.5b held in memory", model >= 0),
        ("the planner showed its sealed tests and asked for a yes", asked >= 0),
        ("a sealed test failed in the box before any code", red is not None),
        ("the same test passed in the box after the coder wrote its file", green is not None),
        ("the file shipped with its digest", shipped is not None),
    ]


def label(apps, slug):
    """The words of an app, up to its first comma: what it is, not the rest."""
    words = apps.get(slug, slug).split(",")[0]
    return words[:1].upper() + words[1:]
