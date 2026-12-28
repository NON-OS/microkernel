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
"""--smp-host: the forward sits at an address nothing else of QEMU's user
network answers, and each connection's bytes reach the rig's server and
come back, both ways, whole, until either side ends."""

import os
import socket
import subprocess
import sys
import threading
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import dev_chain, fetch_host, smp_host  # noqa: E402


def echo_server():
    """A listener on 127.0.0.1 that sends each connection back what it
    sends, upper-cased, and its port."""
    srv = socket.socket()
    srv.bind(("127.0.0.1", 0))
    srv.listen(4)

    def serve():
        conn, _ = srv.accept()
        with conn:
            while data := conn.recv(65536):
                conn.sendall(data.upper())
        srv.close()

    threading.Thread(target=serve, daemon=True).start()
    return srv.getsockname()[1]


class Lane(unittest.TestCase):
    def test_the_address_is_one_nothing_else_on_the_network_answers(self):
        self.assertNotIn(smp_host.GUEST, ("10.0.2.2", "10.0.2.3", "10.0.2.15", dev_chain.GUEST, fetch_host.GUEST))
        self.assertEqual(smp_host.GUEST_PORT, 5223)

    def test_the_option_forwards_the_smp_port_to_a_run_of_this_file(self):
        opt = smp_host.netdev_option(16000, python="/bin/python3")
        self.assertTrue(opt.startswith(",guestfwd=tcp:10.0.2.102:5223-cmd:/bin/python3 -I "), opt)
        self.assertTrue(opt.endswith("smp_host.py relay 16000"), opt)

    def test_a_port_outside_one_to_65535_is_refused(self):
        for bad in ("0", "65536", "-1"):
            with self.assertRaises(ValueError):
                smp_host.port(bad)
        self.assertEqual(smp_host.port("65535"), 65535)

    def test_bytes_go_to_the_server_and_back_whole(self):
        port = echo_server()
        guest, lane = socket.socketpair()
        proc = subprocess.Popen([sys.executable, "-I", smp_host.__file__, "relay", str(port)],
                                stdin=lane, stdout=lane)
        lane.close()
        sent = bytes(range(256)) * 1024
        got = bytearray()
        guest.settimeout(20)
        with guest:
            guest.sendall(b"hello ")
            got += guest.recv(6)
            guest.sendall(sent)
            while len(got) < 6 + len(sent):
                got += guest.recv(65536)
            guest.shutdown(socket.SHUT_WR)
        self.assertEqual(bytes(got), b"HELLO " + sent.upper())
        self.assertEqual(proc.wait(timeout=20), 0)

    def test_a_server_that_does_not_answer_is_said(self):
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            port = s.getsockname()[1]
        out = subprocess.run([sys.executable, "-I", smp_host.__file__, "relay", str(port)],
                             capture_output=True, text=True, stdin=subprocess.DEVNULL, timeout=30)
        self.assertNotEqual(out.returncode, 0)
        self.assertIn(f"does not answer on 127.0.0.1:{port}", out.stderr)


if __name__ == "__main__":
    unittest.main()
