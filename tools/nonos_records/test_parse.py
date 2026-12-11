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
"""Serial text as a records boot prints it, planted here, read by parse and
reduced to medians. Nothing here boots or listens."""

import socket
import unittest

from nonos_records import host, parse

BOOT = """[INIT] Starting
[RECORDS] capsule spawned
[DATA] live boot: this session's volume is in memory, up to 3000 MiB, gone at power off
[RECORD] loopback_tcp_throughput 812.4 MiB/s n=67108864
noise [RECORD] loopback_tcp_rtt 41.250 us n=10000 p50=41.250 p99=88.000 max=902.125
[RECORD] virtio_net_tcp_throughput skipped connect to 10.0.2.2:5201 refused, net.sockets status 19
[RECORD] storage_seq_write 600.0 MiB/s n=268435456
[RECORD] linux_start_true skipped the probe holds neither
[RECORD] done
[RECORD] storage_seq_read 1.0 MiB/s n=1
"""


def boot(rate, p50, p99, peak):
    return parse.parse(f"[RECORD] loopback_tcp_throughput {rate} MiB/s n=1\n"
                       f"[RECORD] loopback_tcp_rtt {p50} us n=3 p50={p50} p99={p99} max={peak}\n"
                       "[RECORD] done\n")


class Parse(unittest.TestCase):
    def test_figures_skips_and_done(self):
        got = parse.parse(BOOT)
        self.assertTrue(got["done"])
        self.assertTrue(got["volume_in_memory"])
        self.assertEqual(got["figures"]["loopback_tcp_throughput"],
                         {"value": 812.4, "unit": "MiB/s", "n": 67108864})
        rtt = got["figures"]["loopback_tcp_rtt"]
        self.assertEqual((rtt["p50"], rtt["p99"], rtt["max"], rtt["n"]), (41.25, 88.0, 902.125, 10000))
        self.assertIn("status 19", got["skipped"]["virtio_net_tcp_throughput"])
        self.assertIn("linux_start_true", got["skipped"])

    def test_nothing_after_done(self):
        got = parse.parse(BOOT)
        self.assertNotIn("storage_seq_read", got["figures"])
        self.assertEqual(got["lines"][-1], parse.DONE)
        self.assertTrue(got["lines"][1].startswith("[RECORD] loopback_tcp_rtt"))

    def test_cut_short(self):
        got = parse.parse("[RECORD] loopback_tcp_throughput 9.0 MiB/s n=1\n[RECORD] loopb")
        self.assertFalse(got["done"])
        self.assertFalse(got["volume_in_memory"])
        self.assertEqual(list(got["figures"]), ["loopback_tcp_throughput"])

    def test_the_kernels_exit_lines_stand_in_for_the_probes_skip(self):
        ran = "".join(f"[LAUNCH] app.linux.term pid={9 + i} cert=1 total=2 end=exit status=0 "
                      f"spawn_ns={i * 10**9} exit_ns={i * 10**9 + (2 + i) * 10**6}\n" for i in range(1, 4))
        got = parse.parse(BOOT + ran)
        self.assertNotIn("linux_start_true", got["skipped"])
        fig = got["figures"]["linux_start_true"]
        self.assertEqual((fig["value"], fig["n"], fig["p99"], fig["unit"]), (4.0, 3, 5.0, "ms"))
        self.assertEqual(got["launches"], [("0", 3.0), ("0", 4.0), ("0", 5.0)])

    def test_malformed_line_is_no_figure(self):
        got = parse.parse("[RECORD] loopback_tcp_rtt fast us n=3\n[RECORD] done\n")
        self.assertEqual(got["figures"], {})


class Median(unittest.TestCase):
    def test_median_of_each_part(self):
        boots = [boot(100, 40, 80, 900), boot(300, 10, 70, 100), boot(200, 30, 90, 500)]
        records, skipped = parse.summarize(boots)
        self.assertEqual(records["loopback_tcp_throughput"],
                         {"unit": "MiB/s", "runs": 3, "value": 200.0})
        rtt = records["loopback_tcp_rtt"]
        self.assertEqual((rtt["value"], rtt["p50"], rtt["p99"], rtt["max"]), (30.0, 30.0, 80.0, 500.0))
        self.assertEqual(skipped, {})

    def test_even_runs_average_the_middle_two(self):
        records, _ = parse.summarize([boot(100, 1, 1, 1), boot(200, 3, 3, 3)])
        self.assertEqual(records["loopback_tcp_throughput"]["value"], 150.0)

    def test_skipped_only_where_no_boot_took_it(self):
        took = parse.parse("[RECORD] storage_seq_write 5.0 MiB/s n=1\n[RECORD] done\n")
        missed = parse.parse("[RECORD] storage_seq_write skipped no volume\n"
                             "[RECORD] linux_start_true skipped no right\n[RECORD] done\n")
        records, skipped = parse.summarize([took, missed, missed])
        self.assertEqual(records["storage_seq_write"]["runs"], 1)
        self.assertEqual(skipped, {"linux_start_true": ["no right"]})


class Sink(unittest.TestCase):
    def test_answers_once_per_total(self):
        srv = host.sink(port=0)
        try:
            with socket.create_connection(srv.getsockname()) as c:
                c.sendall(bytes(host.TOTAL - 1))
                c.settimeout(0.3)
                with self.assertRaises(socket.timeout):
                    c.recv(1)
                c.settimeout(10)
                c.sendall(b"x")
                self.assertEqual(c.recv(1), b"k")
        finally:
            srv.close()


if __name__ == "__main__":
    unittest.main()
