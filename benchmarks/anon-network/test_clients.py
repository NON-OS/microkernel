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
"""The clients CMP-NET starts, without the network: the command each gets
and the bootstrap watch, against stand-in programs.

    python3 -m unittest benchmarks/anon-network/test_clients.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import arti  # noqa: E402
import clients  # noqa: E402


class Clients(unittest.TestCase):
    def test_bootstrap_is_timed_to_its_marker_and_logged(self):
        with tempfile.TemporaryDirectory() as d:
            log = os.path.join(d, "c.log")
            p, took = clients.start([sys.executable, "-c", "print('a'); print('Bootstrapped 100% (done)')"],
                                    dict(os.environ), "Bootstrapped 100%", log, 10)
            p.wait()
            self.assertIsNotNone(took)
            p2, never = clients.start([sys.executable, "-c", "print('stuck')"], dict(os.environ), "Bootstrapped", log, 1)
            p2.wait()
            self.assertIsNone(never)

    def test_tor_gets_its_own_port_and_state(self):
        with tempfile.TemporaryDirectory() as d:
            argv, env = clients.command("tor", "/pins", None, d)
            with open(os.path.join(d, "torrc")) as f:
                torrc = f.read()
        self.assertIn(f"SocksPort {clients.PORTS['tor']}", torrc)
        self.assertIn(f"DataDirectory {d}/data", torrc)
        self.assertEqual(env["LD_LIBRARY_PATH"], "/pins/tor")

    def test_arti_runs_as_root_only_when_root(self):
        with tempfile.TemporaryDirectory() as d:
            argv, _ = clients.command("arti", "/pins", "/bin/arti", d)
        self.assertEqual(argv[:4], ["/bin/arti", "proxy", "-p", str(clients.PORTS["arti"])])
        self.assertEqual("application.allow_running_as_root=true" in argv, os.geteuid() == 0)


    def test_nym_runs_on_its_own_port_with_its_state_in_work(self):
        argv, env = clients.command("nym", "/pins", None, "/w")
        self.assertEqual(argv, ["/pins/nym-socks5-client", "run", "--id", "bench", "-p", str(clients.PORTS["nym"])])
        self.assertEqual(env["HOME"], "/w")
        self.assertEqual(len(set(clients.PORTS.values())), len(clients.PORTS))

    def test_a_failed_arti_build_names_its_cause(self):
        log = ("   Compiling arti v2.9.0\n  = note: rust-lld: error: unable to find library -lsqlite3\n"
               "          rust-lld: error: unable to find library -lsqlite3\n"
               "error: could not compile `arti` (bin \"arti\") due to 1 previous error\n")
        self.assertEqual(arti.cause(log), "the linker found no library sqlite3")
        self.assertEqual(arti.cause("error[E0425]: x\nerror: could not compile `y`\n"), "error: could not compile `y`")
        self.assertIsNone(arti.cause("   Finished release\n"))
        self.assertIn("static-sqlite", arti.FEATURES)


if __name__ == "__main__":
    unittest.main()
