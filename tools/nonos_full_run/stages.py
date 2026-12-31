# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The stages of a full run, in order, each with its time limit and the
stages it needs, and what each boot of the full image is: its machine, its
steps and what is judged after them. Nothing here starts anything."""

import tomllib
from dataclasses import dataclass
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
# The image make full seals (tools/nonos_need/facts.py, FULL_IMAGE).
FULL_IMAGE = "target/dev/tree/target/release/standard-dev/nonos.img"
# The name, the host and the passphrase setup is given; the boots of the
# installed disk log in with it (setup.steps, console.steps).
WORD = "fullrun1"
MINUTE = 60


@dataclass(frozen=True)
class Stage:
    name: str
    limit: int                      # seconds before the stage is ended
    what: str                       # one line: what passing it shows
    needs: tuple = ()               # stages that must pass, or be kept, first


STAGES = (
    Stage("doctor", 60 * MINUTE, "make doctor FOR=full, and the language images of the stick made where "
          "missing: this machine can build and boot the full image"),
    Stage("build", 6 * 60 * MINUTE, "make full: the full image of this commit, built once", ("doctor",)),
    Stage("boot", 30 * MINUTE, "the first boot: the handoff, every capsule, the measured loader and Tide", ("build",)),
    # The languages install their images from the stick, and cargo builds
    # ripgrep 15 in the guest: hours on a machine of 8 cores.
    Stage("terminal", 240 * MINUTE, "the programs of the Terminal, each with its line and a picture, "
          "and each language built and run in its image", ("boot",)),
    Stage("apps", 90 * MINUTE, "each app opened from the Terminal, with a picture, and closed", ("boot",)),
    Stage("install", 90 * MINUTE, "setup and the installer write the image to an empty NVMe disk", ("boot",)),
    Stage("installed", 45 * MINUTE, "the installed disk alone: log in, write a file, Power Off holds it off",
          ("install",)),
    Stage("again", 45 * MINUTE, "the installed disk again: log in, the file is there, Power Off ends it",
          ("installed",)),
)
NAMES = tuple(s.name for s in STAGES)
SHELL = ("doctor", "build")


def stage(name):
    return next(s for s in STAGES if s.name == name)


@dataclass(frozen=True)
class Item:
    stage: str
    name: str
    program: str = ""
    steps: tuple = ()
    absent: str = ""
    own: tuple = ()
    upstream: tuple = ()


def items(text=None):
    """The Terminal programs and the apps of items.toml, in order."""
    data = tomllib.loads(text if text is not None else (HERE / "items.toml").read_text())
    return [Item(i["stage"], i["name"], i.get("program", ""), tuple(i.get("steps", ())), i.get("absent", ""),
                 tuple(i.get("own", ())), tuple(i.get("upstream", ()))) for i in data["item"]]


def steps_file(name):
    """The steps of one steps file of this folder, as nonos-drive reads a --steps file."""
    lines = (l.strip() for l in (HERE / name).read_text().splitlines())
    return [l for l in lines if l and not l.startswith("#")]


@dataclass(frozen=True)
class Block:
    """Steps taken in a row: `label` names an item, whose failure is said and
    passed over; a block with no label is the way there, whose failure ends
    the boot."""
    steps: tuple
    label: str = ""
    files: tuple = ()               # the steps files it is made of
    own: tuple = ()                 # the lines its own commands print


@dataclass(frozen=True)
class Boot:
    machine: tuple                  # nonos-qemu arguments beside --image, --tpm, --headless, --serial
    blocks: tuple
    state: str                      # the folder under the run's folder that holds the machine's disks
    fresh: bool                     # the state folder is made anew before the boot
    held: bool = False              # the guest must power itself off, and QEMU hold it there
    absent: tuple = ()              # (name, why) of the items the image cannot take
    never: tuple = ()               # lines the serial log must not hold


def own_lines(name):
    """The lines a steps file says its own commands print (`# own: LINE`),
    which no file of the tree holds."""
    lines = (HERE / name).read_text().splitlines()
    return tuple(l[len("# own: "):] for l in lines if l.startswith("# own: "))


def made_of(*names):
    return Block(tuple(s for n in names for s in steps_file(n)), files=names,
                 own=tuple(l for n in names for l in own_lines(n)))


def item_blocks(stage_name, all_items=None):
    mine = [i for i in (all_items if all_items is not None else items()) if i.stage == stage_name]
    return (tuple(Block(i.steps, i.name, own=(*i.own, *i.upstream)) for i in mine if not i.absent),
            tuple((i.name, i.absent) for i in mine if i.absent))


def boot_of(name, cores, all_items=None):
    """The boot of a boot stage."""
    # With an IOMMU, as the walks of the profiles boot: with none the kernel
    # refuses DMA to all but one storage and one display controller, so USB,
    # sound and the random source would not start.
    net = ("--net", "off", "--smp", str(cores), "--lane", "iommu=intel")
    # A full image carries its toolchains in NONOS-TOOLS, which only a stick
    # boots (nonos_qemu/x86.py), so the image is booted as a stick.
    live = ("--stick", *net)
    # The written disk is booted alone on virtio-blk (the target=virtio-blk
    # lane), as tools/nonos_records/boot.py boots it: these stages are about
    # the installed system, not NVMe, and the emulated NVMe of QEMU stalls
    # its firmware start on a slow host. The install stage still writes to
    # the NVMe disk --install-target gives.
    off = ("--installed", "--lane", "target=virtio-blk", *net, "--lane", "hold-at-off")
    if name == "boot":
        return Boot(live, (made_of("setup.steps", "boot.steps"),), "boot/state", True,
                    never=("[INIT] capsule spawn incomplete",))
    if name in ("terminal", "apps"):
        blocks, absent = item_blocks(name, all_items)
        return Boot(live, (made_of("setup.steps", "console.steps"), *blocks), f"{name}/state", True, absent=absent)
    if name == "install":
        return Boot(("--stick", "--install-target", *net), (made_of("install-setup.steps", "installer.steps"),),
                    "disk", True)
    if name == "installed":
        return Boot(off, (made_of("first-start.steps", "write.steps"), made_of("off.steps")), "disk", False, True,
                    never=("[SETUP] screen 1 of 14",))
    if name == "again":
        return Boot(off, (made_of("console.steps", "read.steps"), made_of("off.steps")), "disk", False, True,
                    never=("[SETUP] screen 1 of 14",))
    raise KeyError(name)


@dataclass
class Limits:
    cores: int = 8
    ports: tuple = (4400, 4409)
    start_gb: int = 150
    stop_gb: int = 100


def build_env(cores):
    """The environment make full is run in so it takes at most `cores` CPUs:
    the make jobs, and the Nix builds side by side and the cores of each
    (tools/nonos_dev_image/paths.py, nix_config)."""
    jobs = max(1, int(cores ** 0.5))
    return {"NONOS_JOBS": str(cores), "NONOS_BUILD_JOBS": str(jobs), "NONOS_BUILD_CORES": str(max(1, cores // jobs))}


def ports(text):
    """(low, high) of LOW-HIGH, a range of unprivileged TCP ports, or ValueError."""
    lo, sep, hi = text.partition("-")
    if not (sep and lo.isdigit() and hi.isdigit()):
        raise ValueError(f"{text}: a range such as 4400-4409")
    lo, hi = int(lo), int(hi)
    if not 1024 <= lo <= hi <= 65535:
        raise ValueError(f"{text}: ports from 1024 to 65535, the low one first")
    return lo, hi


def opened(machine):
    """The host TCP ports a nonos-qemu command line opens: each --forward
    HOST:GUEST and a VNC server's 5900+N."""
    out, args = [], list(machine)
    for k, a in enumerate(args):
        nxt = args[k + 1] if k + 1 < len(args) else ""
        if a == "--forward":
            out.append(int(nxt.split(":")[0]))
        elif a.startswith("--forward="):
            out.append(int(a.split("=", 1)[1].split(":")[0]))
        elif a == "--vnc":
            out.append(5900 + int(nxt))
    return out
