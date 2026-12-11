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
"""The llama.cpp guest of R4: the job it runs, the disks and machine it boots
with, and its results read off the serial console as compare.md reads them."""

import json
import os
import stat
import tempfile
import unittest

from . import guest, r4

BENCH = json.dumps([
    {"n_prompt": 512, "n_gen": 0, "avg_ns": 90e9, "avg_ts": 5.69,
     "build_commit": "00af6356", "cpu_info": "Intel Xeon"},
    {"n_prompt": 0, "n_gen": 128, "avg_ns": 1280e9, "avg_ts": 0.1,
     "build_commit": "00af6356", "cpu_info": "Intel Xeon"}])
BATCHED = ('{"pl": 1, "tg": 8, "t": 80.0}\r\n{"pl": 32, "tg": 8, "t": 160.0}\r\n')
SERIAL = ("llama-guest: 8 CPUs, 16314000 kB\r\n" + guest.BEGIN.format("bench") + "\r\n"
          + BENCH + "\r\n" + guest.END.format("bench") + "\r\nbench rc=0\r\n"
          + guest.BEGIN.format("batched") + "\r\n" + BATCHED + guest.END.format("batched")
          + "\r\nbatched rc=0\r\n")
QEMU = """#!/bin/sh
for a; do case "$a" in file:*) serial=${a#file:} ;; esac; done
printf '%s' "$SERIAL" > "$serial"
"""


class Guest(unittest.TestCase):
    def test_the_job_links_each_part_by_name_and_marks_each_command(self):
        text = guest.job(["m-00001-of-00002.gguf", "m-00002-of-00002.gguf"],
                         ["llama-bench", "-m", "/m/m-00001-of-00002.gguf"], ["llama-batched-bench"])
        self.assertIn("ln -s /dev/vdb /m/m-00001-of-00002.gguf\n", text)
        self.assertIn("ln -s /dev/vdc /m/m-00002-of-00002.gguf\n", text)
        bench = text.index(guest.BEGIN.format("bench"))
        self.assertLess(bench, text.index("llama-bench -m /m/m-00001-of-00002.gguf 2>/tmp/bench.err"))
        self.assertLess(text.index(guest.END.format("bench")), text.index("bench rc="))

    def test_the_job_disk_is_whole_sectors_ending_in_nul(self):
        with tempfile.TemporaryDirectory() as d:
            for text in ("echo hi\n", "x" * 512):
                guest.image(text, os.path.join(d, "j"))
                data = open(os.path.join(d, "j"), "rb").read()
                self.assertEqual(len(data) % 512, 0)
                self.assertEqual(data.rstrip(b"\0").decode(), text)

    def test_the_machine_has_the_class_memory_and_read_only_virtio_parts(self):
        args = guest.argv("/g", "16384M", 8, "job.img", ["/d/a.gguf", "/d/b.gguf"], "s.log")
        self.assertEqual(args[0], "/g/bin/qemu-system-x86_64")
        self.assertEqual((args[args.index("-m") + 1], args[args.index("-smp") + 1]), ("16384M", "8"))
        drives = [args[i + 1] for i, x in enumerate(args) if x == "-drive"]
        self.assertEqual([d.split(",")[0] for d in drives],
                         ["file=job.img", "file=/d/a.gguf", "file=/d/b.gguf"])
        self.assertTrue(all("readonly=on" in d and "format=raw" in d and "cache=none" in d
                            for d in drives))
        self.assertEqual(args.count("-device"), 3)
        self.assertIn("file:s.log", args)

    def test_a_boot_gives_both_rows_as_the_host_runs_give_them(self):
        with tempfile.TemporaryDirectory() as d:
            qemu = os.path.join(d, "g", "bin", "qemu-system-x86_64")
            os.makedirs(os.path.dirname(qemu))
            with open(qemu, "w") as f:
                f.write(QEMU)
            os.chmod(qemu, stat.S_IRWXU)
            os.environ["SERIAL"] = SERIAL
            try:
                bench, many = guest.run(r4.CLASS, "16384M", [os.path.join(d, "a.gguf")],
                                        os.path.join(d, "g"), 8, 3, d, 60)
            finally:
                del os.environ["SERIAL"]
            job = open(os.path.join(d, "16g-r4", "llama-guest-job.img"), "rb").read()
        cap = "KVM guest, 16384M RAM, 8 vCPUs, model disks cache=none (O_DIRECT)"
        self.assertEqual(bench, [("16g-r4", "r1-llama-70b",
                                  ("00af6356", "Intel Xeon", 5.69, 0.1, 100000), cap, None)])
        self.assertEqual(many, [("16g-r4", "r1-llama-70b", {1: 0.1, 32: 1.6}, cap)])
        self.assertIn(b"-npl 1,32", job)

    def test_a_guest_that_printed_nothing_is_named_as_such(self):
        self.assertIsNone(guest.section("llama-guest: done\r\n", "bench"))


if __name__ == "__main__":
    unittest.main()
