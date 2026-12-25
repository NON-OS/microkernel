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
"""--fetch-host: the forward sits at an address of QEMU's user network that
nothing else answers, and gives any request the one fixed page. Nothing here
starts QEMU; the forwarder runs as QEMU runs it, one process with the
connection on its standard input, output and error."""

import os
import socket
import struct
import subprocess
import sys
import unittest
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import dev_chain, fetch_host, machine  # noqa: E402


def run(ask):
    """What one connection that sends `ask` is answered, and the exit code."""
    guest, lane = socket.socketpair()
    proc = subprocess.Popen([sys.executable, "-I", fetch_host.__file__, "serve"],
                            stdin=lane, stdout=lane, stderr=lane)
    lane.close()
    guest.settimeout(20)
    got = b""
    with guest:
        guest.sendall(ask)
        guest.shutdown(socket.SHUT_WR)
        while data := guest.recv(4096):
            got += data
    return got, proc.wait(timeout=20)


class Lane(unittest.TestCase):
    def test_the_address_is_one_nothing_else_on_the_network_answers(self):
        self.assertNotIn(fetch_host.GUEST, ("10.0.2.2", "10.0.2.3", "10.0.2.15", dev_chain.GUEST))
        self.assertEqual(fetch_host.GUEST_PORT, 80)

    def test_the_option_forwards_port_80_to_a_run_of_this_file(self):
        opt = fetch_host.netdev_option(python="/bin/python3")
        self.assertTrue(opt.startswith(",guestfwd=tcp:10.0.2.101:80-cmd:/bin/python3 -I "), opt)
        self.assertTrue(opt.endswith("fetch_host.py serve"), opt)

    def test_a_comma_in_a_path_is_written_twice(self):
        opt = fetch_host.netdev_option(python="/a,b/python3")
        self.assertIn("/a,,b/python3", opt)
        self.assertEqual(opt.replace(",,", "").count(","), 1, "one option, not two")

    def test_the_uplink_carries_it_with_the_dev_chain(self):
        extra = dev_chain.netdev_option(8545, "/x/p.pem") + fetch_host.netdev_option()
        for net in ("nat", "isolated"):
            argv = machine.devices(net, None, None, net_extra=extra)
            dev = argv[argv.index("-netdev") + 1]
            self.assertIn("guestfwd=tcp:10.0.2.100:443-cmd:", dev)
            self.assertIn(",guestfwd=tcp:10.0.2.101:80-cmd:", dev)
        self.assertNotIn("-netdev", machine.devices("off", None, None, net_extra=extra))


class Large(unittest.TestCase):
    def test_the_large_page_is_near_the_most_the_browser_reads(self):
        got, code = run(b"GET /large.html HTTP/1.1\r\nHost: 10.0.2.101\r\n\r\n")
        head, _, body = got.partition(b"\r\n\r\n")
        self.assertEqual(code, 0)
        self.assertIn(b"Content-Type: text/html", head)
        self.assertEqual(len(body), fetch_host.LARGE_PAGE_BYTES)
        self.assertLess(len(body), 4 << 20, "under the 4 MiB the Browser reads")
        self.assertTrue(body.startswith(b"<!doctype html>"))

    def test_the_dense_page_is_the_large_pages_lines_cut_short(self):
        got, code = run(b"GET /dense.html HTTP/1.1\r\nHost: 10.0.2.101\r\n\r\n")
        head, _, body = got.partition(b"\r\n\r\n")
        self.assertEqual(code, 0)
        self.assertIn(b"Content-Type: text/html", head)
        self.assertEqual(len(body), fetch_host.DENSE_PAGE_BYTES)
        self.assertTrue(fetch_host.large_page().startswith(body.rstrip(b" ")))

    def test_the_large_image_names_its_size_in_a_whole_png_header(self):
        got, _ = run(b"GET /large.png HTTP/1.1\r\nHost: 10.0.2.101\r\n\r\n")
        head, _, png = got.partition(b"\r\n\r\n")
        self.assertIn(b"Content-Type: image/png", head)
        self.assertEqual(png[:8], b"\x89PNG\r\n\x1a\n")
        side = fetch_host.LARGE_IMAGE_SIDE
        self.assertEqual(struct.unpack(">II", png[16:24]), (side, side))
        self.assertEqual(struct.unpack(">I", png[29:33])[0], zlib.crc32(png[12:29]) & 0xFFFFFFFF)
        self.assertGreater(side * side * 4, 256 << 20, "more than the machine holds")

    def test_the_image_page_holds_the_image(self):
        got, _ = run(b"GET /large-image.html HTTP/1.1\r\nHost: 10.0.2.101\r\n\r\n")
        self.assertIn(b'<img src="/large.png">', got)

    def test_any_other_path_is_the_one_page(self):
        for path in (b"/", b"/large", b"/x/large.html"):
            got, _ = run(b"GET " + path + b" HTTP/1.1\r\n\r\n")
            self.assertTrue(got.endswith(fetch_host.PAGE), path)


class Serve(unittest.TestCase):
    def test_a_request_is_answered_with_the_page(self):
        got, code = run(b"GET / HTTP/1.1\r\nHost: 10.0.2.101\r\nUser-Agent: t\r\n\r\n")
        self.assertEqual(code, 0)
        head, _, body = got.partition(b"\r\n\r\n")
        self.assertTrue(head.startswith(b"HTTP/1.1 200 OK\r\n"), head)
        self.assertIn(b"Content-Length: " + str(len(fetch_host.PAGE)).encode(), head)
        self.assertEqual(body, fetch_host.PAGE)

    def test_a_request_cut_short_or_too_long_is_not_answered(self):
        self.assertEqual(run(b"GET / HTTP/1.1\r\nHost: x\r\n"), (b"", 1))
        self.assertEqual(run(b"GET /" + b"a" * fetch_host.MAX_ASK + b" HTTP/1.1\r\n\r\n"), (b"", 1))


if __name__ == "__main__":
    unittest.main()
