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
"""The Nym side of CMP-NET without the network: the exit choice and the
set-up against stand-in programs, the SOCKS5 connect without
authentication the Nym client takes, and the facts a run heads its table
with.

    python3 -m unittest benchmarks/anon-network/test_nym.py"""

import os
import socket
import stat
import sys
import tempfile
import threading
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import facts  # noqa: E402
import nym  # noqa: E402
import socks  # noqa: E402

NODES = [{"node_id": 9, "description": {"declared_role": {"exit_nr": True}, "network_requester": {"address": "b"}}},
         {"node_id": 2, "description": {"declared_role": {"exit_nr": True}, "network_requester": {"address": "a"}}},
         {"node_id": 3, "description": {"declared_role": {"exit_nr": False}, "network_requester": {"address": "c"}}},
         {"node_id": 4, "description": {"declared_role": {"exit_nr": True}}}, {"node_id": 5}]


def script(d, name, body):
    """A stand-in program `name` in `d` that runs the shell `body`."""
    path = os.path.join(d, name)
    with open(path, "w") as f:
        f.write("#!/bin/sh\n" + body + "\n")
    os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)
    return path


def noauth_proxy(method):
    """A fake proxy that answers the greeting with `method` and, for no
    authentication, takes the CONNECT; its port and the greeting it got."""
    srv, got = socket.socket(), []
    srv.bind(("127.0.0.1", 0))
    srv.listen(1)

    def serve():
        c, _ = srv.accept()
        with c:
            got.append(socks.recv_exact(c, 3))
            c.sendall(b"\x05" + bytes([method]))
            if method == 0:
                socks.recv_exact(c, 4)
                socks.recv_exact(c, socks.recv_exact(c, 1)[0] + 2)
                c.sendall(b"\x05\x00\x00\x01" + b"\x00" * 6)
        srv.close()

    threading.Thread(target=serve, daemon=True).start()
    return srv.getsockname()[1], got


class Nym(unittest.TestCase):
    def test_exits_keep_declared_requesters_in_node_order(self):
        self.assertEqual(nym.exits(NODES), ["a", "b"])

    def test_the_seed_repeats_the_pick(self):
        found = [str(i) for i in range(50)]
        self.assertEqual([nym.pick(found, "7", r) for r in range(5)], [nym.pick(found, "7", r) for r in range(5)])
        self.assertNotEqual([nym.pick(found, "7", r) for r in range(5)], [nym.pick(found, "8", r) for r in range(5)])

    def test_init_is_timed_and_logged_and_a_failure_raises(self):
        with tempfile.TemporaryDirectory() as d:
            ok = script(d, "nym-socks5-client", 'echo "home=$HOME args=$*"')
            took = nym.init(ok, d, "addr", os.path.join(d, "init.log"), 10)
            with open(os.path.join(d, "init.log")) as f:
                self.assertEqual(f.read(), f"home={d} args=init --id bench --provider addr\n")
            self.assertGreaterEqual(took, 0)
            bad = script(d, "bad", "echo first; echo no gateway answered >&2; exit 3")
            with self.assertRaisesRegex(RuntimeError, "exited 3: no gateway answered"):
                nym.init(bad, d, "addr", os.path.join(d, "bad.log"), 10)

    def test_a_failed_set_up_is_a_failed_bootstrap(self):
        notes = []
        with tempfile.TemporaryDirectory() as d:
            script(d, "nym-socks5-client", "exit 1")
            self.assertIsNone(nym.fresh(d, d, "addr", os.path.join(d, "n"), 10, notes.append))
        self.assertEqual(notes[0], "NET nym provider=addr")
        self.assertTrue(notes[1].startswith("NET nym bootstrap FAIL nym init exited 1"))

    def test_connect_without_authentication(self):
        port, got = noauth_proxy(0)
        socks.connect(port, "example.test", 80, None, 5).close()
        self.assertEqual(got, [b"\x05\x01\x00"])
        port, _ = noauth_proxy(0xFF)
        with self.assertRaises(socks.Refused):
            socks.connect(port, "example.test", 80, None, 5)

    def test_facts_name_the_nym_build_and_drop_the_seed_without_nym(self):
        with tempfile.TemporaryDirectory() as d:
            script(d, "nym-socks5-client", 'echo "Build Version:      1.1.91"; echo "Commit SHA:         abc"')
            with_nym = facts.head(d, d, None, ["a", "b"], seed="4")
            without = facts.head(d, d, None, [], seed="4")
        self.assertIn("- nym: 1.1.91 abc\n- nym exits listed: 2\n- seed: 4\n", with_nym)
        self.assertNotIn("seed", without)
        self.assertNotIn("- tor:", without)



if __name__ == "__main__":
    unittest.main()
