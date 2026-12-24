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
"""Who could put a packet on the wire, read from the tree, not a boot.

A frame leaves only through a network card's driver. The kernel holds each
card to its stack (src/services/registry/nics.rs), a Wi-Fi driver takes
frames from net.core alone (nonos_wifi_core link_admits), and net.core lets
only the chosen route's own client connect off Direct and no datagram leave
there at all (userland/capsule_net_core/src/listeners/gate.rs, held in
net_core_proofs). What is left to hold is the tree around them:

  reviewed   every capsule whose signed peer list names a service that sends
             (the stack's, net.raw, or a card) is one REVIEWED says why
  held       every driver that provides a network card is a card nics.rs
             lists, so the kernel holds it to its stack
  wifi       every Wi-Fi driver's frame path asks link_admits
  offline    the profile with no network (airgapped) carries no capsule that
             sends, no network-card driver, and no Bluetooth; a capsule
             there that names a sending service names one nothing serves"""

import json
import re
from pathlib import Path

SENDERS = {"net.core", "net.tcp", "net.udp", "net.ip", "net.l2", "net.raw"}
REVIEWED = {
    "capsule_net_core": "the stack: every frame leaves through it, held to the route",
    "capsule_net_l2": "the split stack, which no profile builds",
    "capsule_net_ip": "the split stack, which no profile builds",
    "capsule_net_tcp": "the split stack, which no profile builds",
    "capsule_net_udp": "the split stack, which no profile builds",
    "capsule_net_dhcp": "the lease, the one thing a link says in the clear",
    "capsule_net_dns": "the resolver: it asks only on Direct",
    "capsule_net_ntp": "time sync: it asks only on Direct",
    "capsule_net_sockets": "every app connection, held to the route of its caller",
    "capsule_net_anon": "Tor's client: net.core lets it connect on Tor alone",
    "capsule_net_nym": "Nym's client: net.core lets it connect on Nym alone",
    "capsule_net_raw": "lab raw sockets, on the lab card alone",
    "capsule_lab_probe": "the lab's raw-socket probe, through net.raw",
    "capsule_attack": "the attack capsule: it tries each and is refused",
    "capsule_terminal": "ping and nox, refused off Direct by net.core like any app",
    "capsule_nsh_front": "the echo nsh answers, refused off Direct by net.core",
    "capsule_settings": "the sent-frames ledger, and Wi-Fi scan and join",
    "capsule_setup_wizard": "whether a card is there, and Wi-Fi scan and join",
    "capsule_process_manager": "watches net.core as a critical service",
    "capsule_vfs": "owns net.core's store",
    "capsule_driver_iwlwifi": "a Wi-Fi card, handing frames to the stack",
    "capsule_driver_mt7921": "a Wi-Fi card, handing frames to the stack",
    "capsule_driver_rtl8821ce": "a Wi-Fi card, handing frames to the stack",
    "capsule_driver_rtl8822ce": "a Wi-Fi card, handing frames to the stack",
    "capsule_driver_rtl8852be": "a Wi-Fi card, handing frames to the stack",
}
OFFLINE = "airgapped"
WIFI_SERVE = {"capsule_driver_rtl8822ce": "capsule_driver_rtl8821ce"}


def fields(mk):
    """The `NAME := value` lines of a Capsule.mk."""
    out = {}
    for line in mk.splitlines():
        m = re.match(r"^(CAPSULE_[A-Z_]+)\s*:=\s*(.*)$", line)
        if m:
            out[m.group(1)] = m.group(2).split()
    return out


def capsules(root):
    """{dir name: fields} for every userland capsule."""
    out = {}
    for mk in sorted((Path(root) / "userland").glob("*/Capsule.mk")):
        out[mk.parent.name] = fields(mk.read_text())
    return out


def cards(root):
    """The card names nics.rs lists."""
    text = (Path(root) / "src/services/registry/nics.rs").read_text()
    return set(re.findall(r'\("(driver\.[a-z0-9_]+)", Link::', text))


def problems(root):
    """Each way the tree lets a packet out unreviewed, in words."""
    caps = capsules(root)
    nics = cards(root)
    card_of = {c["CAPSULE_HANDLE"][0]: d for d, c in caps.items()
               if {"nic", "wifi"} & set(c.get("CAPSULE_PROVIDES", [])) and c.get("CAPSULE_HANDLE")}
    out = []
    for d, c in caps.items():
        peers = set(c.get("CAPSULE_IPC_PEERS", []))
        sends = peers & (SENDERS | set(card_of) | nics) or {p for p in peers if p in ("*", "net.*", "driver.*")}
        if sends and d not in REVIEWED:
            out.append(f"reviewed: {d} reaches {', '.join(sorted(sends))} and no one has said why")
    for handle, d in sorted(card_of.items()):
        if handle not in nics:
            out.append(f"held: {d} drives a card, {handle}, that nics.rs does not hold to a stack")
    for d, c in caps.items():
        if "wifi" not in c.get("CAPSULE_PROVIDES", []):
            continue
        src = Path(root) / "userland" / WIFI_SERVE.get(d, d) / "src"
        if not any("link_admits(" in p.read_text() for p in src.rglob("*.rs")):
            out.append(f"wifi: {d} hands its card frames without asking link_admits")
    out += offline(root, caps, card_of)
    return out


def offline(root, caps, card_of):
    """What the profile with no network carries that could send."""
    profiles = json.loads((Path(root) / "tools/nix/profiles.json").read_text())
    on = set(re.findall(r'"nonos-capsule-([a-z0-9-]+)"', json.dumps(profiles[OFFLINE])))
    by_feature = {c["CAPSULE_FEATURE"][0]: d for d, c in caps.items() if c.get("CAPSULE_FEATURE")}
    out = []
    for slug in sorted(on):
        d = by_feature.get(f"nonos-capsule-{slug}")
        if d is None:
            continue
        handle = set(caps[d].get("CAPSULE_HANDLE", []))
        if slug.startswith("net-") or d in card_of.values() or slug == "driver-bt-usb" or handle & SENDERS:
            out.append(f"offline: {OFFLINE} carries {slug}, which could send")
    return out


def main(root):
    found = problems(root)
    for line in found:
        print(line)
    return 1 if found else 0
