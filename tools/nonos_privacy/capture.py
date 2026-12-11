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

PV1, idle: the image boots on a network it could use and is left alone for
`--hours` (24 for the release row); not one frame may leave it
(tools/nonos-pcap-egress --expect-silence). PV2, active: every frame it
sends goes to an anonymity network relay or gateway the sources pin, and
no direct connection is made (the same judge, without --expect-silence).
The capture is QEMU filter-dump on the NIC of the guest, so nothing the guest
does can hide a frame from it."""

import os
import subprocess

from . import evidence


def boot_cmd(image, out, seconds):
    return ["nix", "run", ".#qemu", "--", "--image", image, "--fresh", "--headless", "--net", "nat",
            "--capture", os.path.join(out, "egress.pcap"), "--serial", os.path.join(out, "serial.log"),
            "--timeout", str(seconds)]


def judge_cmd(out, idle):
    egress = os.path.join(out, "egress.pcap")
    cmd = ["python3", str(evidence.ROOT / "tools/nonos-pcap-egress"), egress,
           "--ingress", os.path.join(out, "egress-in.pcap"), "--json", os.path.join(out, "judge.json")]
    return cmd + (["--expect-silence"] if idle else [])


def add(sub):
    for name, idle, hours, what in (("pv1", True, 24.0, "an idle boot sends nothing"),
                                    ("pv2", False, 1.0, "every frame goes to a pinned relay")):
        p = sub.add_parser(name, help=what)
        p.add_argument("--image", required=True, help="the sealed USB image to boot")
        p.add_argument("--out", required=True, help="where the capture, serial log and verdict go")
        p.add_argument("--hours", type=float, default=hours)
        p.add_argument("--dry-run", action="store_true", help="print the two commands, run nothing")
        p.set_defaults(func=run, row=name.upper(), idle=idle)


def run(a):
    """Record a capture verdict only after the timed boot succeeds."""
    if not os.path.isfile(a.image):
        print(f"[{a.row.lower()}] no image at {a.image}")
        return 2
    seconds = max(1, int(a.hours * 3600))
    boot, judge = boot_cmd(a.image, a.out, seconds), judge_cmd(a.out, a.idle)
    if a.dry_run:
        print(" ".join(boot))
        print(" ".join(judge))
        return 0
    os.makedirs(a.out, exist_ok=True)
    image_sha = evidence.sha256(a.image)
    egress = os.path.join(a.out, "egress.pcap")
    serial = os.path.join(a.out, "serial.log")
    boot_exit = subprocess.run(boot, cwd=evidence.ROOT, check=False).returncode
    if boot_exit:
        evidence.record(a.out, a.row, "FAIL", image_sha256=image_sha, boot_exit=boot_exit, serial=serial)
        return 1
    if not os.path.isfile(egress):
        print(f"[{a.row.lower()}] the boot left no capture in {a.out}")
        return 2
    rc = subprocess.run(judge, cwd=evidence.ROOT, check=False).returncode
    verdict = "PASS" if rc == 0 else "FAIL"
    evidence.record(a.out, a.row, verdict, image_sha256=image_sha, seconds=seconds, judge_exit=rc,
                    capture=egress, serial=serial, boot_exit=boot_exit)
    return 0 if rc == 0 else 1
