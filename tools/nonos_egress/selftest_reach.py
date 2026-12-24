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
"""reach.py over the tree as it stands, then over copies of it with one hole
planted each: a capsule that reaches a sender unreviewed, a card the kernel
does not hold, a Wi-Fi driver that takes frames from anyone, and a network
part in the profile with no network. Each must be named."""

import json
import re
import shutil
from pathlib import Path
from tempfile import TemporaryDirectory

from .reach import OFFLINE, capsules, problems

ROOT = Path(__file__).resolve().parents[2]


def copy(work):
    """The parts of the tree reach.py reads."""
    dst = Path(work)
    for d, c in capsules(ROOT).items():
        (dst / "userland" / d).mkdir(parents=True)
        shutil.copy(ROOT / "userland" / d / "Capsule.mk", dst / "userland" / d / "Capsule.mk")
        if "wifi" in c.get("CAPSULE_PROVIDES", []) or d == "capsule_driver_rtl8821ce":
            shutil.copytree(ROOT / "userland" / d / "src", dst / "userland" / d / "src")
    for rel in ("src/services/registry/nics.rs", "tools/nix/profiles.json"):
        (dst / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(ROOT / rel, dst / rel)
    return dst


def edit(path, old, new):
    text = path.read_text()
    assert old in text, f"{path}: {old!r}"
    path.write_text(text.replace(old, new, 1))


def peers(root, d, extra):
    mk = root / "userland" / d / "Capsule.mk"
    edit(mk, "CAPSULE_IPC_PEERS        := ", f"CAPSULE_IPC_PEERS        := {extra} ")


def caught(plant, kind, why):
    with TemporaryDirectory() as work:
        root = copy(work)
        assert problems(root) == [], "a clean copy is clean"
        plant(root)
        found = problems(root)
        assert any(f.startswith(kind + ":") for f in found), f"{why} not caught: {found}"


def no_wifi_gate(root):
    for f in (root / "userland/capsule_driver_iwlwifi/src").rglob("*.rs"):
        f.write_text(re.sub(r"link_admits\(", "always(", f.read_text()))


def offline_with(slug):
    def plant(root):
        p = root / "tools/nix/profiles.json"
        profiles = json.loads(p.read_text())
        profiles[OFFLINE]["image"]["enabled"].append(f"nonos-capsule-{slug}")
        p.write_text(json.dumps(profiles))
    return plant


def reach_rules():
    assert problems(ROOT) == [], problems(ROOT)
    caught(lambda r: peers(r, "capsule_calculator", "net.tcp"), "reviewed", "an app straight to net.tcp")
    caught(lambda r: peers(r, "capsule_browser", "net.udp"), "reviewed", "an app straight to net.udp")
    caught(lambda r: peers(r, "capsule_text_editor", "driver.e1000_0"), "reviewed", "an app to a card")
    caught(lambda r: peers(r, "capsule_file_manager", "net.*"), "reviewed", "an app to every net service")
    caught(lambda r: peers(r, "capsule_clock", "net.raw"), "reviewed", "an app to net.raw")
    caught(lambda r: edit(r / "src/services/registry/nics.rs", '    ("driver.rndis0", Link::Wired),\n', ""),
           "held", "a card the kernel does not hold")
    caught(no_wifi_gate, "wifi", "a Wi-Fi driver taking frames from anyone")
    for slug in ("net-core", "net-sockets", "driver-e1000", "driver-iwlwifi", "driver-bt-usb"):
        caught(offline_with(slug), "offline", f"{slug} in the profile with no network")
