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
"""Damaged captures, minimums, and the entry of the self-test."""

from contextlib import redirect_stdout
from io import StringIO
import json
import random
import struct
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from .allow import BadAllowList, load, parse
from .judge import judge
from .pcap import Unreadable
from .scrape import scrape
from .selftest import ALLOW, CLEAN, INGRESS, clean, run
from .selftest_frames import GUEST, NIC, arp, dhcp, pcap, tcp
from .selftest_dhcp import dhcp_rules
from .selftest_modes import committed, lookups, off_mode, routes
from .selftest_lines import line_rules
from .selftest_reach import reach_rules
from .selftest_rules import evasions, identity, rules


def unreadable(b, why):
    try:
        judge(b, b"", ALLOW)
    except Unreadable:
        return
    raise AssertionError(f"{why}: read as a capture")


def damage():
    for bad in (b"", b"\x00" * 10, b"not a pcap at all, not even close!!"):
        unreadable(bad, repr(bad))
    whole = pcap(CLEAN)
    unreadable(whole + b"\x00" * 7, "bytes left over after the last record")
    lie = bytearray(pcap(CLEAN[:1]))
    struct.pack_into("<I", lie, 24 + 12, 10)  # orig_len below incl_len
    unreadable(bytes(lie), "a record longer than its own original length")
    rng = random.Random(0x5EED)
    ends, off = [], 24
    while off < len(whole):
        n = struct.unpack_from("<I", whole, off + 8)[0]
        ends.append((off, off + 16 + n))
        off += 16 + n
    for _ in range(2000):
        start, end = ends[rng.randrange(len(ends))]
        unreadable(whole[: rng.randrange(start + 1, end)], "a capture cut inside a record")
    for _ in range(2000):
        b = bytearray(whole)
        for _ in range(rng.randint(1, 12)):
            b[rng.randrange(24, len(b))] = rng.randrange(256)
        try:
            r = judge(bytes(b), pcap(INGRESS), ALLOW)
        except Unreadable:
            continue
        assert r["status"] in ("pass", "fail", "empty", "incomplete")


def minimums():
    assert run([])["status"] == "empty", "a capture the guest sent nothing in"
    only_dhcp = [dhcp([(53, b"\x01"), (61, b"\x01" + GUEST)])]
    assert run(only_dhcp)["status"] == "incomplete", "DHCP and nothing pinned reached"
    assert run(CLEAN[2:])["status"] == "incomplete", "a pinned peer and no DHCP"
    # After a return of the link: DHCP again, and the relay already held.
    back = [CLEAN[0], CLEAN[5]]
    resumed = lambda f: judge(pcap(f), pcap(INGRESS), ALLOW, resumed=True)["status"]
    assert run(back)["status"] == "incomplete", "a relay alone does not complete a boot"
    assert resumed(back) == "pass", "a relay resumed after a return completes it"
    assert resumed([CLEAN[5]]) == "incomplete", "resumed with no DHCP"
    assert resumed(back + [tcp((203, 0, 113, 9), 443, b"\x00" * 40)]) == "fail", "resumed, a peer not chosen"


def allowlist():
    here = Path(__file__).resolve().parent
    assert scrape(here.parent.parent) == json.loads((here / "allowlist.json").read_text()), \
        "allowlist.json differs from what the sources pin"
    load(here / "allowlist.json")
    for bad in ({}, {"format": "nonos-egress-allow/0", "names": [], "peers": []},
                {"format": "nonos-egress-allow/1", "names": [], "peers": [{"ip": "1.2.3.4"}]}):
        try:
            parse(bad)
        except BadAllowList:
            continue
        raise AssertionError(f"{bad} was taken as an allow-list")


def silence():
    from .__main__ import main

    with TemporaryDirectory() as work, patch("nonos_egress.__main__.load", return_value=ALLOW):
        egress, ingress, report = (Path(work) / name for name in ("out.pcap", "in.pcap", "report.json"))
        ingress.write_bytes(pcap(INGRESS))
        argv = [str(egress), "--ingress", str(ingress), "--json", str(report), "--expect-silence"]
        for traffic in ([], [arp(NIC)], CLEAN):
            egress.write_bytes(pcap(traffic))
            with redirect_stdout(StringIO()):
                assert main(argv) == bool(traffic), "silence accepts exactly zero frames"
            assert json.loads(report.read_text())["status"] == ("fail" if traffic else "empty")


def self_test():
    clean()
    rules()
    evasions()
    identity()
    dhcp_rules()
    damage()
    minimums()
    silence()
    routes()
    lookups()
    off_mode()
    committed()
    allowlist()
    reach_rules()
    line_rules()
    print("nonos-pcap-egress: self-test passed")
    return 0
