# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What `make full` builds and the Everything goal of `make menu` chooses:
the standard profile, and on top every app and service a person can use.

The one list of them is APPS. Every other component of the tree is in
LEFT_OUT with the reason it stays out, or is a test runner, probe, proof or
records capsule, which stays out by its kind. unlisted() names a component
that is in none of them, and the suite (test_full.py) fails on one, so a new
app is put in the list or left out with a reason, never forgotten."""

BASE = "standard"

# Component: what a person does with it.
APPS = {
    "tide": "Tide, the engine agents run their models in",
    "city": "the City, the agents' work drawn as a city, with the Agora where cities visit each other over Nym",
    "linux_box": "the Linux box, tool.linux.box: one Linux program run in the box it is given, as the agent "
                 "runner runs its sealed tests",
    "image-viewer": "the image viewer, opened with a picture",
    "clock": "the clock, with its stopwatch, timer and time of day, from its Launchpad tile",
    "drives": "the drives service, which shows a plugged-in USB stick in Files and ejects it",
    "wasm": "the WebAssembly runtime, wasm3 with WASI preview 1",
    "payment": "the meter of the Marketplace, with settle beside it",
}

INVENTORY = "docs/build/feature-inventory-off.md"

# Component: why it stays out. The drivers are those held back, for the
# reasons INVENTORY gives.
LEFT_OUT = {
    "driver-intel-display": "held until it boots on real Intel hardware: shipped unproven, it takes over "
                            "the panel of every Intel laptop",
    "driver-spi": "it leaves at once where a listed LPSS function proves not to be SPI, a driver that "
                  "left so has hung a booted standard-dev image, and it has no boot on SPI hardware",
    "driver-spi-hid": "it leaves at once where the firmware names no HID device on the SPI bus, a driver "
                      "that left so has hung a booted standard-dev image, and it has no boot on SPI hardware",
    "driver-cdc-acm": "no lane can show it working: the USB serial of QEMU is FTDI, not ACM",
    "driver-usb-mic": "no lane can show it working: the USB audio of QEMU has no input",
    "driver-ax88179": "its register programming was read from Linux, and the project has yet to decide "
                      "whether that may ship",
    "driver-rtl8153": "its register programming was read from Linux, and the project has yet to decide "
                      "whether that may ship",
    "driver-ccid": "no client in this release can use it",
    "driver-fido": "no client in this release can use it",
    "driver-uvc": "no client in this release can use it",
    "driver-netvsc": "it has never been booted on Hyper-V",
    "driver-storvsc": "it has never been booted on Hyper-V",
    "net-ntp": "its request carries the raw local clock, which fingerprints the machine",
    "net-l2": "net.core serves its handle itself",
    "net-ip": "net.core serves its handle itself",
    "net-udp": "net.core serves its handle itself",
    "net-tcp": "net.core serves its handle itself",
    "net-dhcp": "net.core serves its handle itself",
    "net-dns": "net.core serves its handle itself",
    "net-raw": "raw sockets on a lab card, for the lab image alone",
    "nonos-install": "the installers that ship are Install and install-cli",
}

TEST = "a test runner, probe, proof or records capsule"

# A directory of userland with a Capsule.mk that is no component a person can
# choose, and why. A proof or test program is not named here: it says what it
# is itself, with CAPSULE_KIND := test in its Capsule.mk, and only its test lane
# builds it. outside() names any other that is in neither, and the suite fails
# on one, so a new program is chosen or explained, never forgotten.
REGISTRY = ("the Command-line tools option ships every tool of userland/apps.list "
            "together, in the tool registry of the Terminal")
OUTSIDE = {
    "capsule_cpython": f"Python: {REGISTRY}",
    "capsule_csview": f"csview: {REGISTRY}",
    "capsule_dotenv-linter": f"dotenv-linter: {REGISTRY}",
    "capsule_grex": f"grex: {REGISTRY}",
    "capsule_huniq": f"huniq: {REGISTRY}",
    "capsule_jsonxf": f"jsonxf: {REGISTRY}",
    "capsule_pastel": f"pastel: {REGISTRY}",
    "capsule_tokei": f"tokei: {REGISTRY}",
    "capsule_ripgrep": "make builds it, and no image embeds it: its kernel feature runs it once at boot, "
                       "which no profile asks for",
    "capsule_sd": "make builds it, and no image embeds it: its kernel feature runs it once at boot, "
                  "which no profile asks for",
    "capsule_js": "JavaScript: declared only; make does not build it until its publisher signs it "
                  "(userland/nonos_js/README.md)",
    "capsule_mdview": "make builds and signs it, and no image carries it: no kernel feature and no store "
                      "group names it",
    "capsule_qrgen": "make builds and signs it, and no image carries it: no kernel feature and no store "
                     "group names it",
    "capsule_game_2048": "it ships in the demo group of the package store (tools/nix/store.json), which the "
                         "store settings of nonos.toml choose, not a component",
    "capsule_driver_apple_hid": "the keyboard of an Apple silicon Mac: the images chosen here are for x86_64",
    "capsule_driver_bootfb": "the kernel it needs, the boot framebuffer record and its hand-off to a "
                             "screen driver, is not on main",
    "capsule_driver_gpio": "its wire was never checked against its client, and it has no catalogue entry "
                           "or seal",
    "capsule_driver_rtsx": "half done: no owner certificate, no kernel embed and no spawn",
}


def components(cat):
    """The components of the full set: the base profile's, and APPS."""
    return frozenset(cat.seed(BASE) | (set(APPS) & set(cat.metas)))


def features(cat):
    """The kernel features the full set adds to its base, in order."""
    return sorted(cat.metas[s].feature for s in APPS if s in cat.metas and s not in cat.seed(BASE))


def is_test(cat, slug):
    return cat.metas[slug].kind == "test"


def held_back(cat):
    """[(driver, why)] of the drivers the full set leaves out."""
    return [(s, LEFT_OUT[s]) for s in sorted(LEFT_OUT) if s in cat.metas and cat.metas[s].group == "driver"]


def unlisted(cat):
    """What is wrong with the list for the tree of `cat`, one line each: a
    component in none of the base, APPS, LEFT_OUT and the tests; a name of
    APPS or LEFT_OUT the tree has not; one in both; a test in APPS."""
    base = cat.seed(BASE)
    out = [f"{s}: in neither APPS nor LEFT_OUT of tools/nonos_config/full.py" for s in sorted(cat.metas)
           if s not in base and s not in APPS and s not in LEFT_OUT and not is_test(cat, s)]
    out += [f"{s}: named in tools/nonos_config/full.py, and the tree has no such component"
            for s in sorted(set(APPS) | set(LEFT_OUT)) if s not in cat.metas]
    out += [f"{s}: both in APPS and in LEFT_OUT" for s in sorted(set(APPS) & set(LEFT_OUT))]
    out += [f"{s}: {TEST}, in APPS" for s in sorted(APPS) if s in cat.metas and is_test(cat, s)]
    out += [f"{s}: in the {BASE} profile, so LEFT_OUT cannot leave it out" for s in sorted(LEFT_OUT) if s in base]
    return out


def outside(root, cat):
    """What is wrong with OUTSIDE for the tree at `root`, one line each: a
    directory with a Capsule.mk that is no component, no test and not in
    OUTSIDE; a name of OUTSIDE that is a component, a test, or no directory."""
    from . import capsules
    there = capsules.declared(root)
    chosen = {m.dir.removeprefix("userland/") for m in cat.metas.values()}
    test = {d for d, f in there.items() if f.get("CAPSULE_KIND") == "test"}
    out = [f"userland/{d}: no component, no test, and not in OUTSIDE of tools/nonos_config/full.py"
           for d in sorted(set(there) - chosen - test - set(OUTSIDE))]
    out += [f"userland/{d}: in OUTSIDE of tools/nonos_config/full.py, and "
            + ("a component a person chooses" if d in chosen else TEST if d in test else "no Capsule.mk is there")
            for d in sorted(OUTSIDE) if d in chosen or d in test or d not in there]
    return out
