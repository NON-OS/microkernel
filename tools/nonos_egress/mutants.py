#!/usr/bin/env python3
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
"""Each rule's mutant, put to the self-test: python3 tools/nonos_egress/mutants.py
prints CAUGHT for every mutant the self-test fails on, and exits 1 if any
survives. Each mutant undoes one rule the judge holds (judge.py)."""

import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
JUDGE = "nonos-pcap-egress"
M = [
 ("report.py", "if src == self.nic_mac and not self.os_started and (kind := firmware.kind(f)):", "if src == self.nic_mac and not self.os_started and (kind := firmware.kind(f) or 'any'):", "firmware exempts anything from the NIC MAC"),
 ("report.py", "        if src == self.nic_mac and not self.os_started and (kind := firmware.kind(f)):", "        if src == bytes.fromhex('52550a000202'):\n            return\n        if src == self.nic_mac and not self.os_started and (kind := firmware.kind(f)):", "slirp MAC exempt again"),
 ("judge.py", "learned = relays(inward, allow.authorities)", "learned = relays(inward + out, allow.authorities)", "relays learned from the egress"),
 ("relays.py", "        if src not in authorities:", "        if src[0] not in {a[0] for a in authorities}:", "authority by address alone"),
 ("report.py", '            self.fail("ethertype", f"ethertype {ethertype:#06x} from {mac_text(src)}")', '            pass', "other ethertypes unjudged"),
 ("report.py", '            self.fail("ip-proto", f"{what} to {dst}")\n            return', '            return', "other IP protocols unjudged"),
 ("pcap.py", '            raise Unreadable(f"record at byte {off} runs past the end")', '            return out', "a cut record ends the walk"),
 ("pcap.py", '            raise Unreadable(f"a record header cut short at byte {off}")', '            return out', "left-over bytes ignored"),
 ("pcap.py", "(snaplen and incl > snaplen) or incl > orig", "(snaplen and incl > snaplen)", "incl above orig allowed"),
 ("report.py", "        if proto == 17 and (sport, dport) == (68, 67):", "        if proto == 17 and (sport, dport) == (68, 67) and dst != '255.255.255.255':\n            return\n        if proto == 17 and (sport, dport) == (68, 67):", "dhcp-id only on broadcast (inverted: unicast skipped)"),
 ("dhcp_rules.py", "    if chaddr != src:", "    if False:", "chaddr unchecked"),
 ("dhcp_rules.py", '    if cid is not None and cid != b"\\x01" + src:', "    if False:", "client id unchecked"),
 ("report.py", "        if len(f) < 42 or f[22:28] != src:", "        if len(f) < 42:", "ARP sender unchecked"),
 ("report.py", "        if host and host.split(\":\")[0] not in self.allow.names:", "        if host and host.split(\":\")[0] not in self.allow.names and (dst, port) not in self.allow.peers:", "any Host to a pinned address"),
 ("report.py", '        elif not (self.dhcp_seen and (reached or (self.resumed and relay))):', '        elif False:', "no minimum"),
 ("report.py", '            pinned, relay = (ip, port) in self.allow.peers, (ip, port) in self.learned', '            pinned, relay = ip in {p[0] for p in self.allow.peers}, (ip, port) in self.learned', "peers by address alone"),
 ("report.py", '        elif ethertype == 0x86DD:\n            self.fail("ipv6", f"an IPv6 frame from {mac_text(src)}")', '        elif ethertype == 0x86DD:\n            pass', "guest IPv6 unjudged"),
 ("dhcp_rules.py", "    if dst != BROADCAST and dst not in named:", "    if False:", "DHCP to any address"),
 ("judge.py", "r = Report(allow, learned, nic_mac, servers(inward), resumed)", "r = Report(allow, learned, nic_mac, servers(inward + out), resumed)", "DHCP servers learned from the egress"),
 ("dhcp_rules.py", '        if msg is None or msg[1].get(53) not in (b"\\x02", b"\\x05"):', "        if msg is None:", "any server message names a server"),
 ("report.py", '                dhcp_rules.check(self.fail, l4[8:], src, ip_text(f[30:34]), self.dhcp_servers, "firmware")', "                pass", "the firmware's DHCP unjudged"),
 ("dhcp_rules.py", "        elif code not in ALLOWED:", "        elif False:", "any option allowed"),
 ("dhcp_rules.py", "ALLOWED = {53, 50, 54, 55, 57, 61}", "ALLOWED = {53, 50, 54, 55, 57, 61, 52}", "option 52 allowed"),
 ("dhcp_rules.py", "    if any(payload[44:236]):", "    if any(payload[108:236]):", "sname unjudged"),
 ("report.py", "            if sni not in self.allow.names and not (relay and relay_link_name(sni)):", "            if sni not in self.allow.names and not relay_link_name(sni):", "a relay-shaped name to any peer"),
 ("report.py", "        elif not (self.dhcp_seen and (reached or (self.resumed and relay))):", "        elif not (self.dhcp_seen and (reached or relay)):", "a relay completes a boot"),
 ("report.py", "        elif not (self.dhcp_seen and (reached or (self.resumed and relay))):", "        elif not ((self.dhcp_seen or self.resumed) and (reached or (self.resumed and relay))):", "a resumed capture needs no DHCP"),
 ("relay_name.py", 'SHAPE = re.compile(r"www\\.[a-z2-7]{8,20}\\.net")', 'SHAPE = re.compile(r"www\\.[a-z0-9]{1,63}\\.net")', "any www name taken as a relay name"),
 ("dhcp_rules.py", '97: "machine UUID"}', "}", "the machine UUID not named"),
 ("firmware.py", '    if ethertype == 0x0806:\n        return "arp"', '    if ethertype == 0x0806:\n        return "arp"\n    if ethertype == 0x0800:\n        return "dhcp"', "firmware may send any IPv4"),
 ("allow.py", "    names = allow.names if mode == \"nym\" else frozenset()", "    names = allow.names", "Nym's names allowed on Tor"),
 ("allow.py", "    authorities = allow.authorities & peers if mode == \"tor\" else frozenset()", "    authorities = allow.authorities", "Tor's relays allowed on Nym"),
 ("report.py", "DNS, NTP = {53, 853}, {123}", "DNS, NTP = {853}, {123}", "a lookup on port 53 unjudged"),
 ("reach.py", 'or {p for p in peers if p in ("*", "net.*", "driver.*")}', "or set()", "a wildcard peer unjudged"),
 ("lines.py", "            if named:", "            if False:", "a line formatting a host unjudged"),
 ("lines.py", "        if ADDRESS.search(text) and rel not in FORMATTERS:", "        if False:", "address text unjudged"),
 ("lines.py", "            if set(words) - allowed:", "            if False:", "a line writer unjudged"),
 ("lines.py", '            allowed = EMITTERS.get((rel, name), (set(), ""))[0]', "            allowed = set(words)", "an allowed writer may handle anything"),
 ("lines.py", '|\\bfn\\s+(write_octet_quad|', '|\\bfn\\s+(nothing_at_all|', "an address writer by name unjudged"),
 ("reach.py", "sends = peers & (SENDERS | set(card_of) | nics)", "sends = peers & SENDERS", "a peer to a card unjudged"),
 ("reach.py", "        if handle not in nics:", "        if False:", "an unheld card unjudged"),
 ("reach.py", '        if not any("link_admits(" in p.read_text() for p in src.rglob("*.rs")):', "        if False:", "a Wi-Fi gate unjudged"),
 ("reach.py", ' or d in card_of.values() or slug == "driver-bt-usb"', "", "a card in the profile with no network"),
 ("reach.py", '        if slug.startswith("net-") or', "        if", "the stack in the profile with no network"),
 ("report.py", "DNS, NTP = {53, 853}, {123}", "DNS, NTP = {53}, {123}", "DoT unjudged"),
 ("report.py", "DNS, NTP = {53, 853}, {123}", "DNS, NTP = {53, 853}, set()", "a time query unjudged"),
 ("report.py", "DISCOVERY = {5353, 5355, 1900, 137, 138}", "DISCOVERY = {5355, 1900, 137, 138}", "mDNS unjudged"),
 ("allow.py", "allow.what.get(p, \"\").startswith(words)", "not allow.what.get(p, \"\").startswith(words)", "the other route's peers allowed"),
 ("allow.py", "allow.what.get(p, \"\").startswith(words)", "(p not in allow.what or allow.what[p].startswith(words))", "a peer of no route allowed on a route"),
 ("allow.py", "    if mode == \"off\":\n        return Allow()", "    if mode == \"off\":\n        return allow", "off allows the whole list"),
 ("__main__.py", "    silence = a.expect_silence or a.mode == \"off\"", "    silence = a.expect_silence", "off is not silence"),
 ("__main__.py", "        allow = for_mode(load(a.allowlist), a.mode)", "        allow = load(a.allowlist)", "--mode ignored"),
 ("allow.py", "    if mode not in MODES:", "    if mode not in MODES and mode != \"direct\":", "an unknown mode taken"),
]


def copy(root):
    """The checkout as `root` sees it: the judge a copy, the rest linked. The
    checks of a change run side by side, and one of them reads the judge."""
    (root / "tools").mkdir()
    for p in HERE.parent.parent.iterdir():
        if p.name != "tools":
            (root / p.name).symlink_to(p)
    for p in HERE.parent.iterdir():
        if p.name not in (HERE.name, JUDGE):
            (root / "tools" / p.name).symlink_to(p)
    shutil.copy(HERE.parent / JUDGE, root / "tools" / JUDGE)
    shutil.copytree(HERE, root / "tools" / HERE.name, ignore=shutil.ignore_patterns("__pycache__"))
    return root / "tools"


def passes(tools):
    # A mutant the same length as its line, written back within the same
    # second, passes Python's bytecode cache check, so each run compiles
    # into a cache of its own that nothing after it reads.
    with tempfile.TemporaryDirectory() as cache:
        env = {**os.environ, "PYTHONPYCACHEPREFIX": cache}
        return subprocess.run([sys.executable, str(tools / JUDGE), "--self-test"],
                              capture_output=True, env=env).returncode == 0


def main():
    survived = 0
    with tempfile.TemporaryDirectory() as root:
        tools = copy(Path(root))
        assert passes(tools), "the judge does not pass before any mutant"
        for name, a, b, why in M:
            p = tools / HERE.name / name
            orig = p.read_text()
            assert orig.count(a) == 1, (why, a)
            p.write_text(orig.replace(a, b))
            alive = passes(tools)
            p.write_text(orig)
            survived += alive
            print(("SURVIVED" if alive else "CAUGHT  ") + "  " + why)
    return 1 if survived else 0


if __name__ == "__main__":
    sys.exit(main())
