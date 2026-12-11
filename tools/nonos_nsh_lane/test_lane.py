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
"""The lane plan, isolation rules and verdicts; nothing here runs a command."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from nonos_nsh_lane import check, plan  # noqa: E402

L = plan.Lane()


class Plan(unittest.TestCase):
    def test_no_command_adds_a_route_an_address_on_the_bridge_or_a_user_network(self):
        words = [w for c in plan.up(L) for w in c]
        self.assertNotIn("route", words)
        self.assertNotIn("default", words)
        bridge_addr = [c for c in plan.up(L) if c[:3] == ["ip", "addr", "add"] and L.bridge in c]
        self.assertEqual(bridge_addr, [])
        extra = plan.vault_extra(L)
        self.assertIn("-netdev tap,", extra)
        self.assertNotIn("user", extra)
        cmd, env = plan.vault("img", "out", "s.steps", L)
        self.assertEqual(cmd[-2:], ["--qemu-arg=--net", "--qemu-arg=off"])
        self.assertEqual(env, {"NONOS_QEMU_EXTRA": extra})

    def test_the_namespace_holds_its_one_link_and_down_undoes_up(self):
        moved = [c for c in plan.up(L) if c[-2:] == ["netns", L.netns]]
        self.assertEqual(moved, [["ip", "link", "set", L.veth_ns, "netns", L.netns]])
        made = {L.bridge, L.tap, L.veth_br, L.netns}
        gone = {c[3] for c in plan.down(L)}
        self.assertEqual(made, gone)

    def test_dhcp_serves_vault_alone_with_no_router_and_no_dns(self):
        d = plan.dhcp(L)
        self.assertEqual(d[:4], ["ip", "netns", "exec", L.netns])
        for w in ("--port=0", "--dhcp-option=3", "--dhcp-option=6", "--no-resolv",
                  f"--dhcp-host={L.vault_mac},{L.vault_ip}", f"--dhcp-range={L.vault_ip},static"):
            self.assertIn(w, d)
        self.assertEqual(plan.hosts(L).splitlines()[1], f"{L.vault_ip} {L.vault_name}")


SEALED = {"routes4": "10.77.0.0/24 dev nshcli0 proto kernel scope link src 10.77.0.3\n",
          "routes6": "fe80::/64 dev nshcli0 proto kernel metric 256\n",
          "addrs": "lo UNKNOWN 127.0.0.1/8 ::1/128\nnshcli0@if5 UP 10.77.0.3/24 fe80::1/64\n",
          "bridge": "nshlane0 UP\n", "outside": 1}


class Isolation(unittest.TestCase):
    def test_a_sealed_lane_breaks_no_rule(self):
        self.assertEqual(check.judge(SEALED, L), [])

    def test_each_way_out_is_named(self):
        for key, value, word in [
            ("routes4", SEALED["routes4"] + "default via 10.77.0.1 dev nshcli0\n", "routes4"),
            ("routes6", "default via fe80::1 dev nshcli0\n", "routes6"),
            ("routes4", "192.0.2.0/24 via 10.77.0.9 dev nshcli0\n", "routes4"),
            ("addrs", SEALED["addrs"] + "eth9 UP 192.168.1.5/24\n", "addrs"),
            ("bridge", "nshlane0 UP 10.77.0.1/24\n", "bridge"),
            ("outside", 0, "outside"),
        ]:
            bad = check.judge({**SEALED, key: value}, L)
            self.assertEqual(len(bad), 1, (key, bad))
            self.assertTrue(bad[0].startswith(word), bad)

    def test_the_client_dials_vault_by_name_inside_the_namespace(self):
        c = check.client("nsh", ["--fleet", "f1"], L)
        self.assertEqual(c[:4], ["ip", "netns", "exec", L.netns])
        self.assertEqual(c[5:9], ["--connect", "vault.lane:2222", "--host", "vault.lane"])
        self.assertIn("python3", check.probes(L)["outside"])

    def test_with_a_signed_policy_the_client_names_no_address(self):
        flags = ["--policy", "p", "--anchor", "a" * 64, "--state", "s", "--key", "k"]
        c = check.client("nsh", flags, L)
        self.assertNotIn("--connect", c)
        self.assertEqual(c[5:7], ["--host", "vault.lane"])
        self.assertEqual(c[-len(flags):], flags)

    def test_the_lane_policy_names_vault_at_its_lane_address(self):
        c = plan.client_policy("nsh-enrol", "k", "f1", 3, "a", "r", "out", L)
        self.assertEqual(c[:2], ["nsh-enrol", "client-policy"])
        self.assertEqual(c[c.index("--host") + 1], "vault.lane=10.77.0.2@2222")
        self.assertEqual(c[c.index("--serial") + 1], "3")


class Verdicts(unittest.TestCase):
    def test_an_honest_vault_is_refused_at_pcr14_or_turned_away_unenrolled(self):
        self.assertIsNone(check.verdict("honest", 255, "... [Host(Attest(PathOnly))]"))
        self.assertIsNone(check.verdict("honest", 255, "... [Aborted(Unenrolled)]"))
        self.assertIsNotNone(check.verdict("honest", 0, "logged in"))
        self.assertIsNotNone(check.verdict("honest", 255, "[Host(Attest(Loader))]"))

    def test_a_tampered_vault_is_refused_before_pcr14(self):
        self.assertIsNone(check.verdict("tampered", 255, "... [Host(Attest(Loader))]"))
        self.assertIsNone(check.verdict("tampered", 255, "... [Host(Attest(ReleasePcrs))]"))
        self.assertIsNotNone(check.verdict("tampered", 255, "[Host(Attest(PathOnly))]"))
        self.assertIsNotNone(check.verdict("tampered", 255, "[Aborted(Unenrolled)]"))
        self.assertIsNotNone(check.verdict("tampered", 1, "[Host(Attest(Loader))]"))


if __name__ == "__main__":
    unittest.main()
