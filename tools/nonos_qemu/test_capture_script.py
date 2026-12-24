# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""scripts/no_telemetry_qemu_capture.sh with link changes, on captures built
here and put in place by a boot command of its own: each return of the link
is judged, and a return that fails, sent nothing or is missing fails the run
even when the whole capture passes."""

import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from nonos_egress.selftest_frames import GUEST, arp, consensus, dhcp, hello, offer, pcap, reply, tcp

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/no_telemetry_qemu_capture.sh"

# A pinned bootstrap gateway of the committed allow-list, read from it so
# the frames follow the port it pins.
PIN = next(p for p in json.loads((ROOT / "tools/nonos_egress/allowlist.json").read_text())["peers"]
           if p["what"] == "Nym bootstrap gateway")
GATEWAY = tcp(tuple(int(b) for b in PIN["ip"].split(".")), PIN["port"], b"\x00" * 40)
LEASE = dhcp([(53, b"\x01"), (61, b"\x01" + GUEST), (55, b"\x01\x03\x06")])
BACK = [LEASE, arp(GUEST), GATEWAY]
LEAK = [LEASE, tcp((9, 9, 9, 9), 443, b"\x16\x03\x01")]
# A Tor directory authority of the committed allow-list, and a relay its
# consensus names, which a guest resumes after the link returns.
AUTHORITY = (131, 188, 40, 189)
RELAY = tcp((5, 6, 7, 8), 9001, hello("www.abcdefghij.net"))


class LinkChanges(unittest.TestCase):
    def run_script(self, segments, link_down="10:5 30:5", **env):
        with tempfile.TemporaryDirectory() as out:
            whole = BACK + [f for s in segments.values() if s for f in s]
            Path(out, "whole.pcap").write_bytes(pcap(whole))
            Path(out, "in.pcap").write_bytes(pcap([offer(), reply(AUTHORITY, 80, consensus("5.6.7.8"))]))
            for n, frames in segments.items():
                if frames is not None:
                    Path(out, f"up{n}.pcap").write_bytes(pcap(frames))
            cap = os.path.join(out, "c", "egress.pcap")
            boot = (f"cp {out}/whole.pcap {cap} && cp {out}/in.pcap {cap[:-5]}-in.pcap"
                    + "".join(f" && cp {out}/up{n}.pcap {cap[:-5]}-up{n}.pcap"
                              for n, f in segments.items() if f is not None))
            run = subprocess.run(["bash", str(SCRIPT)], cwd=ROOT, capture_output=True, text=True,
                                 env={**os.environ, "NONOS_NO_TELEMETRY_OUT": os.path.join(out, "c"),
                                      "NONOS_NO_TELEMETRY_PCAP": cap,
                                      "NONOS_NO_TELEMETRY_BOOT_CMD": boot,
                                      "NONOS_NO_TELEMETRY_EXPECT": "ready",
                                      "NONOS_NO_TELEMETRY_LINK_DOWN": link_down, **env})
            return run.returncode, run.stdout

    def test_every_return_passes(self):
        code, out = self.run_script({1: BACK, 2: BACK})
        self.assertEqual(code, 0, out)
        self.assertIn("after link return 2 (30:5): PASS", out)

    def test_a_return_that_only_resumes_a_relay_passes(self):
        code, out = self.run_script({1: [LEASE, RELAY], 2: BACK})
        self.assertEqual(code, 0, out)
        self.assertIn("after link return 1 (10:5): PASS", out)

    def test_leak_after_a_return_fails(self):
        code, out = self.run_script({1: BACK, 2: LEAK})
        self.assertEqual(code, 1, out)
        self.assertIn("after link return 2 (30:5): FAIL", out)

    def test_silent_return_is_empty(self):
        code, out = self.run_script({1: [], 2: BACK})
        self.assertEqual(code, 3, out)

    def test_return_with_no_peer_is_incomplete(self):
        code, out = self.run_script({1: [arp(GUEST)], 2: BACK})
        self.assertEqual(code, 4, out)

    def test_missing_return_is_a_gap(self):
        code, out = self.run_script({1: BACK, 2: None})
        self.assertEqual(code, 2, out)

    def test_without_link_changes_only_the_whole(self):
        code, out = self.run_script({}, link_down="", NONOS_NO_TELEMETRY_EXPECT="")
        self.assertEqual(code, 0, out)
        self.assertNotIn("after link return", out)
        self.assertIn("no-telemetry capture: PASS", out)

    def test_needs_the_line_the_capture_starts_at(self):
        code, out = self.run_script({1: BACK}, link_down="10:5", NONOS_NO_TELEMETRY_EXPECT="")
        self.assertEqual(code, 2, out)
        self.assertIn("need NONOS_NO_TELEMETRY_EXPECT", out)


if __name__ == "__main__":
    unittest.main()
