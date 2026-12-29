# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The walks of the profiles 0.9.4 ships besides the desktop of the boot
smoke: core, airgapped, hardened and server, each on the development twin
of its profile (tools/nonos-dev-image --profile P), which keeps the kernel
features of the profile and lets its capsules speak on serial. Each walk
boots the twin as a person would, proves what the profile promises from
the serial log (profile_verdicts.py), and powers off the profile's own way:
the desktop's Power key, or the power button where there is no desktop."""

import json
import shutil
import socket
import time
from pathlib import Path

from . import profile_verdicts, walk

HERE = Path(__file__).resolve().parent
CORE, BARE = HERE / "core.steps", HERE / "bare.steps"
NAMES = ("core", "airgapped", "hardened", "server")
# The image make full seals (tools/nonos_dev_image/full.py), walked as these are.
FULL = "full"
# Where the host reaches nsh.front: QEMU forwards this port of the host's
# loopback to the guest's 2222 (nonos-qemu --forward), the nsh/1 port.
FORWARD = 22222
NSH_PORT = 2222
# A machine held at power off, as every walk boots (walk.MACHINE), with or
# without the IOMMU and a network card.
HELD = ("--lane", "hold-at-off")
IOMMU = ("--lane", "iommu=intel")
OFFLINE = ("--net", "off")
NAT = ("--net", "nat")


def image(root, name):
    """Where tools/nonos-dev-image leaves the twin of profile `name`, and
    make full its image, the twin of standard with the apps added."""
    if name == FULL:
        from nonos_dev_image import full as built
        return Path(root) / built.IMAGE
    return Path(root) / "target/dev/tree/target/release" / f"{name}-dev" / "nonos.img"


def features(root, name):
    """The enabled features of the twin of `name`, as the kernel names them
    on its [IMAGE] line (tools/nix/profiles.json); for make full, those of
    the twin of standard with the features of its apps, as the build turns
    them on (nonos_dev_image.full.build_args)."""
    data = json.loads((Path(root) / "tools/nix/profiles.json").read_text(encoding="utf-8"))
    if name == FULL:
        from nonos_config import catalogue, full
        from nonos_own_image import started
        twin = data[full.BASE]["dev"]["enabled"]
        return started.enabled(root, sorted(set(twin) | set(full.features(catalogue.read(root)))))
    return data[name]["dev"]["enabled"]


def build_hint(name):
    """The command that makes the image the walk of `name` boots."""
    return "make full" if name == FULL else f"tools/nonos-dev-image --profile {name} --offline"


def direct(steps):
    """The first boot's steps with Direct chosen on the route screen: down
    twice past Nym and Tor (capsule_setup_wizard render/screens/route.rs),
    then Enter as before."""
    at = next(i for i, s in enumerate(steps) if s.startswith("then:[SETUP] screen 8 of 14: route"))
    return [*steps[:at + 1], "key:down", "key:down", *steps[at + 1:]]


def desktop_stages(route_direct=False):
    """Setup to the desktop, then the Power key, as the boot smoke walks them."""
    first = walk.steps_of(walk.FIRST)
    return ((tuple(direct(first)) if route_direct else walk.FIRST, 1), (walk.OFF, 1))


def full_stages():
    """The first boot of make full: setup to the desktop, the Terminal, the
    agent run on coder-1.5b (agent-live.steps), then the Power key."""
    first, terminal, off = walk.STAGES[walk.FIRST]
    return (first, terminal, (walk.AGENT, 1), off)


def ask(port, secs=20):
    """Connect to the host's `port` and read what comes in `secs`: the bytes,
    empty when the connection opened and nothing answered, None when it
    never opened."""
    end = time.time() + secs
    while time.time() < end:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=5) as s:
                s.settimeout(max(1.0, end - time.time()))
                got = b""
                try:
                    while len(got) < 4096:
                        chunk = s.recv(4096)
                        if not chunk:
                            break
                        got += chunk
                except OSError:
                    pass
                return got
        except OSError:
            time.sleep(1)
    return None


def run(root, name, img, out):
    """Walk profile `name` from `img` into `out`: [(what, state)]."""
    feats = features(root, name)
    state = out / "state"
    k = walk.SLOW if walk.emulated() else 1
    off_secs = walk.OFF_SECS * k

    def held(q):
        return walk.held(q, off_secs)

    def fresh():
        shutil.rmtree(state, ignore_errors=True)
        state.mkdir(parents=True)

    try:
        fresh()
        if name == "core":
            _, off, log = walk.boot(img, state, out / "first", ((CORE, 1),), held, ("--stick", *OFFLINE, *IOMMU, *HELD))
            return profile_verdicts.core(log, feats, off)
        if name == "airgapped":
            _, off, log = walk.boot(img, state, out / "first", desktop_stages(), held, ("--stick", *NAT, *IOMMU, *HELD))
            return profile_verdicts.airgapped(log, feats, off)
        if name == "hardened":
            _, off, log = walk.boot(img, state, out / "first", desktop_stages(), held,
                                    ("--stick", *OFFLINE, *IOMMU, *HELD))
            fresh()
            _, _, bare = walk.boot(img, state, out / "bare", ((BARE, 1),), None,
                                   ("--stick", *OFFLINE, "--lane", "iommu=none", *HELD))
            return profile_verdicts.hardened(log, feats, off, bare)
        if name == FULL:
            from nonos_config import catalogue, full
            from nonos_own_image import started
            _, off, log = walk.boot(img, state, out / "first", full_stages(), held,
                                    ("--stick", *NAT, *IOMMU, *HELD))
            carried = started.handles(root, feats)
            return profile_verdicts.full(log, feats, off, carried, started.handles(root), full.APPS)
        if name == "server":
            heard = {}
            stages = desktop_stages(route_direct=True)
            # The port is asked on the desktop, before the Power key.
            to_desktop, power = stages[0], stages[1]

            def then(q):
                heard["answer"] = ask(FORWARD)
                return walk.walk(q, (power,), out / "first", str(out / "first" / "serial.log"), k) and held(q)
            _, off, log = walk.boot(img, state, out / "first", (to_desktop,), then,
                                    ("--stick", *NAT, "--forward", f"{FORWARD}:{NSH_PORT}", *IOMMU, *HELD))
            return profile_verdicts.server(log, feats, off, heard.get("answer"))
        raise ValueError(f"no walk for profile {name}")
    finally:
        shutil.rmtree(state, ignore_errors=True)
