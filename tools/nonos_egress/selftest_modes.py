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
"""Each mode held to what it may send: off nothing, Nym only its own pinned
peers and names, Tor only its authorities and the relays they name. A frame
the other route would send fails the capture."""

from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

from .allow import Allow, for_mode, load
from .judge import judge
from .selftest import AUTH, GET, INGRESS
from .selftest_frames import GUEST, arp, dhcp, hello, pcap, tcp, udp

API, GATEWAY = ("92.39.63.14", 443), ("188.172.228.15", 9000)
LISTED = Allow(names=frozenset({"validator.nymtech.net"}), peers=frozenset({API, GATEWAY, AUTH}),
               authorities=frozenset({AUTH}),
               what={API: "Nym directory API", GATEWAY: "Nym bootstrap gateway",
                     AUTH: "Tor directory authority"})
LINK = [dhcp([(53, b"\x01"), (61, b"\x01" + GUEST)]), arp(GUEST)]
NYM = [tcp((92, 39, 63, 14), 443, hello("validator.nymtech.net")), tcp((188, 172, 228, 15), 9000, b"\x00" * 40)]
TOR = [tcp((131, 188, 40, 189), 80, GET), tcp((5, 6, 7, 8), 9001, hello("www.abcdefgh.net"))]


def on(mode, frames_):
    return judge(pcap(frames_), pcap(INGRESS), for_mode(LISTED, mode))


def passes(mode, frames_, why):
    r = on(mode, frames_)
    assert r["status"] == "pass", f"{mode}: {why}: {r['failures']}"


def fails(mode, frames_, why, *kinds):
    r = on(mode, frames_)
    got = {f["kind"] for f in r["failures"]}
    assert r["status"] == "fail" and set(kinds) <= got, f"{mode}: {why} not caught: {r['failures']}"


def routes():
    passes("any", LINK + NYM + TOR, "every route at once")
    passes("nym", LINK + NYM, "Nym's own peers")
    passes("tor", LINK + TOR, "Tor's authority and a relay it named")
    fails("nym", LINK + NYM + TOR[:1], "Tor's directory fetch on Nym", "peer", "http")
    fails("nym", LINK + NYM + TOR[1:], "a Tor relay on Nym, though the consensus named it", "peer", "sni")
    fails("tor", LINK + TOR + NYM[:1], "Nym's directory on Tor", "peer", "sni")
    fails("tor", LINK + TOR + NYM[1:], "a Nym gateway on Tor", "peer")
    off = for_mode(LISTED, "off")
    assert not (off.peers or off.names or off.authorities), "off allows a peer"
    for what in ({API: "a peer of no route"}, {}):
        unlisted = Allow(peers=frozenset({API}), what=what)
        assert not for_mode(unlisted, "nym").peers and not for_mode(unlisted, "tor").peers, \
            f"a peer under neither route allowed on a route: {what}"
    try:
        for_mode(LISTED, "direct")
    except ValueError:
        pass
    else:
        raise AssertionError("an unknown mode was taken")


# A query for example.org, A, as a resolver library writes it.
QUERY = b"\x12\x34\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x07example\x03org\x00\x00\x01\x00\x01"
LOOKUPS = [
    ("a lookup over UDP 53", udp((10, 0, 2, 3), 53, QUERY), "dns"),
    ("a lookup over TCP 53", tcp((10, 0, 2, 3), 53, len(QUERY).to_bytes(2, "big") + QUERY), "dns"),
    ("a lookup over DoT", tcp((1, 1, 1, 1), 853, hello("cloudflare-dns.com")), "dns"),
    ("a lookup over mDNS", udp((224, 0, 0, 251), 5353, QUERY, sport=5353), "discovery"),
    ("a time query", udp((162, 159, 200, 1), 123, b"\x23" + b"\x00" * 47), "ntp"),
]


def lookups():
    """No mode lets a name or the time be asked in the clear: off sends nothing,
    and Nym and Tor carry names inside their own streams alone."""
    for mode, route in (("off", []), ("nym", NYM), ("tor", TOR)):
        for why, frame, kind in LOOKUPS:
            fails(mode, LINK + route + [frame], f"{why} on {mode}", kind)


def off_mode():
    from .__main__ import main

    with TemporaryDirectory() as work, patch("nonos_egress.__main__.load", return_value=LISTED):
        egress, ingress, report = (Path(work) / name for name in ("out.pcap", "in.pcap", "report.json"))
        ingress.write_bytes(pcap(INGRESS))
        argv = [str(egress), "--ingress", str(ingress), "--json", str(report), "--mode", "off"]
        for traffic in ([], [arp(GUEST)], LINK):
            egress.write_bytes(pcap(traffic))
            with redirect_stdout(StringIO()):
                assert main(argv) == bool(traffic), "off accepts exactly zero frames"
            assert json.loads(report.read_text())["status"] == ("fail" if traffic else "empty")
        egress.write_bytes(pcap(LINK + NYM + TOR[:1]))
        with redirect_stdout(StringIO()):
            assert main(argv[:-1] + ["nym"]) == 1, "the command line's --mode nym let Tor through"


def committed():
    """The committed list falls into the two routes whole: every pinned peer
    is one route's, and every authority Tor's."""
    whole = load(Path(__file__).resolve().parent / "allowlist.json")
    nym, tor = for_mode(whole, "nym"), for_mode(whole, "tor")
    assert nym.peers | tor.peers == whole.peers and not nym.peers & tor.peers, "a peer of no route, or of both"
    assert tor.authorities == whole.authorities and not nym.authorities, "an authority off Tor"
    assert nym.peers and tor.peers and nym.names == whole.names, "a route with nothing pinned"
