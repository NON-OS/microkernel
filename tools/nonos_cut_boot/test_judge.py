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
"""The judge of a boot after a cut, over serial text shaped as the kernel
and capsule_records print it. Nothing here boots."""

import unittest

from nonos_cut_boot import judge

WHOLE = """[INIT] Starting
[DATA] volume open: 4194304 sectors at LBA 262144
[RECORD] virtio_net_tcp_throughput skipped connect to 10.0.2.2:5201 refused
[RECORD] storage_seq_write 512.0 MiB/s n=268435456
noise [RECORD] storage_seq_read 640.0 MiB/s n=268435456
[RECORD] storage_rand_read_4k 90.000 us n=2000 p50=90.000 p99=200.000 max=900.000
[RECORD] linux_start_true skipped a capsule starts tool.linux only holding every right
[RECORD] done
"""


class Judge(unittest.TestCase):
    def test_a_whole_volume_passes(self):
        self.assertIsNone(judge.why_not_whole(WHOLE))

    def test_a_refusal_fails_with_its_line(self):
        text = WHOLE.replace("[RECORD] done", "x [DATA] refused with EIO: Corrupt\n[RECORD] done")
        self.assertEqual(judge.why_not_whole(text), "[DATA] refused with EIO: Corrupt")

    def test_a_panic_fails(self):
        self.assertEqual(judge.why_not_whole(WHOLE + "KERNEL PANIC at x\n"), "the kernel panicked")

    def test_a_volume_held_in_memory_fails(self):
        text = WHOLE.replace("[DATA] volume open: 4194304 sectors at LBA 262144", "")
        self.assertEqual(judge.why_not_whole(text), "the volume never opened on disk")

    def test_a_skipped_stream_fails_with_its_line(self):
        line = "[RECORD] storage_seq_write skipped the data volume refused the stream, -5"
        text = WHOLE.replace("[RECORD] storage_seq_write 512.0 MiB/s n=268435456", line)
        self.assertEqual(judge.why_not_whole(text), line)

    def test_a_missing_read_fails(self):
        text = WHOLE.replace("noise [RECORD] storage_seq_read 640.0 MiB/s n=268435456\n", "")
        self.assertEqual(judge.why_not_whole(text), "no storage_seq_read line")

    def test_a_boot_that_never_finished_fails(self):
        text = WHOLE.replace("[RECORD] done\n", "")
        self.assertEqual(judge.why_not_whole(text), "the probe never said done")

    def test_the_stream_time_comes_from_its_rate(self):
        self.assertAlmostEqual(judge.write_seconds(WHOLE), 0.5)
        self.assertIsNone(judge.write_seconds("[RECORD] done\n"))


if __name__ == "__main__":
    unittest.main()
