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
"""PV1 and PV2: the traffic of a booted image, captured on the host.

PV1, idle: nothing leaves until a person asks, and a mode the person chose
asks for what that mode needs and only that. The image boots on a network it
could use, in one mode (--mode), and is left alone for `--hours` (24 for the
release row); the capture is held to that mode (tools/nonos-pcap-egress
--mode):

  setup  a fresh boot, first-boot setup unanswered: no frame at all
  off    Air-Gapped, chosen in the boot menu (steps/pv1-off.steps): no frame
  nym    setup walked with the Nym route (steps/pv1-nym.steps): DHCP and
         Nym's pinned peers alone
  tor    the same with Tor (steps/pv1-tor.steps): DHCP, Tor's authorities
         and the relays they name alone

setup boots with no key pressed; the other modes are walked by
tools/nonos-drive, the idle wait added after their steps. PV2, active: every frame it
sends goes to an anonymity network relay or gateway the sources pin, and
no direct connection is made (the same judge, without --expect-silence).
The capture is QEMU filter-dump on the NIC of the guest, so nothing the guest
does can hide a frame from it."""

import math
import os
import subprocess
from pathlib import Path

from . import evidence


BOOT_READY = r"\[INIT\] Capsules spawned"
BOOT_TIMEOUT = 300
IDLE_SECONDS = 24 * 3600
# Each mode, and what its capture is held to (tools/nonos_egress/allow.py).
MODES = {"setup": "off", "off": "off", "nym": "nym", "tor": "tor"}
STEPS = Path(__file__).resolve().parent / "steps"


def boot_cmd(image, out, seconds, idle=False):
    """Build the timed boot command. Idle capture waits for boot readiness."""
    cmd = ["nix", "run", ".#qemu", "--", "--image", image, "--fresh", "--headless", "--net", "nat",
           "--lane", "iommu=intel", "--capture", os.path.join(out, "egress.pcap"), "--serial", os.path.join(out, "serial.log")]
    if idle:
        return cmd + ["--stick", "--timeout", str(BOOT_TIMEOUT),
                      "--expect", BOOT_READY, "--capture-seconds", str(seconds)]
    return cmd + ["--timeout", str(seconds)]

def drive_cmd(image, out, steps):
    """The walked boot of a mode: tools/nonos-drive with the mode's steps and
    the idle wait (`steps`, written to OUT), the NIC captured throughout."""
    machine = ["--fresh", "--net", "nat", "--lane", "iommu=intel", "--capture", os.path.join(out, "egress.pcap")]
    cmd = ["python3", str(evidence.ROOT / "tools/nonos-drive"), "--image", image, "--out", out, "--steps", steps]
    return cmd + [f"--qemu-arg={arg}" for arg in machine]


def walk(mode, seconds):
    """The steps of a walked mode, then the idle wait."""
    return (STEPS / f"pv1-{mode}.steps").read_text().rstrip("\n") + f"\nwait:{seconds}\n"


def judge_cmd(out, idle, mode="setup"):
    egress = os.path.join(out, "egress.pcap")
    cmd = ["python3", str(evidence.ROOT / "tools/nonos-pcap-egress"), egress,
           "--ingress", os.path.join(out, "egress-in.pcap"), "--json", os.path.join(out, "judge.json")]
    return cmd + (["--mode", MODES[mode]] if idle else [])


def add(sub):
    for name, idle, hours, what in (("pv1", True, IDLE_SECONDS / 3600, "an idle boot sends nothing"),
                                    ("pv2", False, 1.0, "every frame goes to a pinned relay")):
        p = sub.add_parser(name, help=what)
        p.add_argument("--image", required=True, help="the sealed USB image to boot")
        p.add_argument("--out", required=True, help="where the capture, serial log and verdict go")
        p.add_argument("--hours", type=float, default=hours)
        p.add_argument("--dry-run", action="store_true", help="print the two commands, run nothing")
        if idle:
            p.add_argument("--mode", choices=list(MODES), default="setup",
                           help="the mode the boot runs in, which says what may leave (default: setup unanswered)")
        p.set_defaults(func=run, row=name.upper(), idle=idle, mode="setup")


def run(a):
    """Record a capture verdict only after the timed boot succeeds."""
    image, out = os.path.abspath(a.image), os.path.abspath(a.out)
    if not os.path.isfile(image):
        print(f"[{a.row.lower()}] no image at {a.image}")
        return 2
    duration = a.hours * 3600
    if not math.isfinite(duration) or duration <= 0:
        print(f"[{a.row.lower()}] duration must be positive and finite")
        return 2
    if a.idle and duration < IDLE_SECONDS:
        print(f"[{a.row.lower()}] the idle capture requires at least 24 hours after boot")
        return 2
    seconds = math.ceil(duration)
    walked = a.idle and a.mode != "setup"
    steps = os.path.join(out, "walk.steps")
    boot = drive_cmd(image, out, steps) if walked else boot_cmd(image, out, seconds, a.idle)
    judge = judge_cmd(out, a.idle, a.mode)
    if a.dry_run:
        print(" ".join(boot))
        print(" ".join(judge))
        return 0
    try:
        os.makedirs(out)
    except FileExistsError:
        print(f"[{a.row.lower()}] choose a fresh capture directory: {a.out}")
        return 2
    if walked:
        Path(steps).write_text(walk(a.mode, seconds))
    image_sha = evidence.sha256(image)
    egress = os.path.join(out, "egress.pcap")
    serial = os.path.join(out, "serial.log")
    boot_exit = subprocess.run(boot, cwd=evidence.ROOT, check=False).returncode
    if boot_exit:
        evidence.record(out, a.row, "FAIL", image_sha256=image_sha, boot_exit=boot_exit, serial=serial)
        return 1
    if not os.path.isfile(egress):
        print(f"[{a.row.lower()}] the boot left no capture in {a.out}")
        return 2
    rc = subprocess.run(judge, cwd=evidence.ROOT, check=False).returncode
    verdict = "PASS" if rc == 0 else "FAIL"
    evidence.record(out, a.row, verdict, image_sha256=image_sha, seconds=seconds, judge_exit=rc, mode=a.mode,
                    capture=egress, serial=serial, boot_exit=boot_exit)
    return 0 if rc == 0 else 1
