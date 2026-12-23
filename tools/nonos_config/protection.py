# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What protects an image, one row for each thing: its state, read from the
choice, what that means, and where it is less than the standard profile has."""

from dataclasses import dataclass

from .capabilities import held
from .choice import of_seed


@dataclass(frozen=True)
class Protection:
    name: str
    label: str
    state: str              # a word or two
    about: str              # one sentence on the state
    more: str               # what a person may want to know before changing it
    change: str = ""        # what of the choice decides it: a field, opt:FEATURE or dev:NAME
    weaker: bool = False    # less than in the standard profile


def users(choice, cat):
    """The components of a choice that may use the network, tests aside."""
    return [s for s in sorted(choice.on) if s in cat.metas and cat.metas[s].group != "test"
            and "use the network" in held(cat.metas[s].caps, cat.caps)[0]]


def _rows(c, cat):
    has = c.options.__contains__
    online = users(c, cat) if cat.gives(("nic",), c.on) else []
    remote = cat.gives(("remote-login",), c.on)
    posture, always, shared = (has(f"nonos-{n}") for n in ("dma-unconfined-posture", "agentproof", "shared-group-posture"))
    serial, log = has("capsule-serial-debug"), has("nonos-log-tail")
    return (
        ("signature", "Signature", "Development key", "A release carries the release keys",
         "The loader starts only a kernel signed with a key it knows. This image is signed with the key of this checkout. The release "
         "keys are held by the maintainers, and this menu never asks for them.", ""),
        ("kernel", "Kernel proof", "Always on", "The loader checks it before the kernel starts",
         "The proof is a STARK, which a quantum computer does not forge. Every image has it, and there is no switch for it.", ""),
        ("capsules", "App proofs", "Always on", "No app or driver starts without one",
         "Each app and driver carries a proof that it belongs to this image. The kernel checks it at every start.", ""),
        ("loader", "Loader", "Production" if c.loader == "production" else "Standard",
         "Starts only with Secure Boot and a TPM" if c.loader == "production" else "Checks every signature and proof",
         "The standard loader checks every signature and proof. The production loader also refuses a machine without Secure Boot and a "
         "TPM, so it does not start in a window on this computer.", "loader"),
        ("iommu", "Device memory", "Can be opened" if posture and not always else "Protected",
         "You can switch the protection off in the boot menu" if posture and not always else "Each device reaches only its own memory",
         "The IOMMU keeps disks, network and graphics cards out of memory that is not theirs. On a machine without one, NØNOS does not "
         "start, unless the boot menu may switch the protection off. Then one disk and one screen reach all memory.",
         "opt:nonos-dma-unconfined-posture"),
        ("agentproof", "Never start unprotected", "On" if always else "Off",
         "No boot menu setting can open device memory" if always else "The setting above decides",
         "With this on, a machine without an IOMMU never starts this image, whatever the boot menu says.", "opt:nonos-agentproof"),
        ("group", "Devices on one port", "Both used" if shared else "One used",
         "One of the two could reach the other" if shared else "The second stays off, so it cannot reach the first",
         "Some ports cannot keep two devices apart. NØNOS then uses only one of them, unless this is changed.",
         "opt:nonos-shared-group-posture"),
        ("rollback", "Older versions", "Refused", f"Nothing below version {c.rollback} starts",
         "The TPM remembers this number and refuses any image with a lower one. Raising it retires every older image for good, on each "
         "machine that starts the new one.", "rollback"),
        ("wipe", "Memory at power off", "Wiped", "Before the machine turns off or restarts",
         "Power Off and Restart overwrite memory first. Pulling the plug does not.", ""),
        ("network", "Network", f"{len(online)} app{'s' * (len(online) != 1)}" if online else "None",
         "The others have no way to reach it" if online else "Nothing in this image reaches a network",
         "Only the apps with the network right reach it. The kernel refuses the others.", ""),
        ("remote", "Remote login", "Port 2222" if remote else "None",
         "Open on a direct connection, never through Tor or Nym" if remote else "No open port",
         "Remote login lets you work on this machine from another one. It serves nobody until a TPM and a known key are there.", ""),
        ("serial", "Serial console", "Apps write" if serial else "Silent",
         "Whoever holds the cable reads what apps write" if serial else "Apps write nothing to the serial port",
         "For finding faults. What apps write goes out on the serial port as plain text.", "opt:capsule-serial-debug"),
        ("log", "Kernel log", "Kept" if log else "Not kept",
         "The last lines stay in memory for the Terminal" if log else "Nothing to read after the start",
         "With this on, the word log in the Terminal shows the last lines of the kernel. They hold no data of an app.",
         "opt:nonos-log-tail"),
    )


# The states of a row that has more than one, the strongest first.
ORDER = {"iommu": ("Protected", "Can be opened"), "group": ("One used", "Both used"), "remote": ("None", "Port 2222"),
         "serial": ("Silent", "Apps write"), "log": ("Not kept", "Kept")}


def protections(choice, cat):
    """[Protection] of the image of `choice`. The key is always weaker than a
    release: only the maintainers hold the release keys."""
    usual = {r[0]: r[2] for r in _rows(of_seed(cat, "standard"), cat)} if "standard" in dict(cat.seeds()) else {}
    out = []
    for name, label, state, about, more, change in _rows(choice, cat):
        order = ORDER.get(name, ())
        least = usual.get(name, order[0] if order else "")
        weaker = name == "signature" or state in order and least in order and order.index(state) > order.index(least)
        out.append(Protection(name, label, state, about, more, change, weaker))
    return out


def opt_ins(choice):
    """The two development opt-ins, which make dev-image alone takes."""
    return [Protection(name, label, "On" if name in choice.dev else "Off", about, more, f"dev:{name}", name in choice.dev)
            for name, label, about, more in (
                ("unconfined-dma", "Devices without an IOMMU", "A device may use all memory",
                 "For work on drivers. Only the development image takes this; an image of your own is always built without it."),
                ("unremapped-interrupts", "Unchecked interrupts", "A device may interrupt any processor",
                 "For work on drivers. Only the development image takes this; an image of your own is always built without it."))]


def holders(choice, cat):
    """[(what a component may do, [slug])] of the permissions that can do harm, the rarest first."""
    who = {}
    for slug in sorted(choice.on & set(cat.metas)):
        for word in held(cat.metas[slug].caps, cat.caps)[0]:
            who.setdefault(word, []).append(slug)
    return sorted(who.items(), key=lambda kv: (len(kv[1]), kv[0]))
