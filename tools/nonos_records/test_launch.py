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
"""The Linux start read from planted [LAUNCH] lines, the line of the installer,
and the walks and QEMU flags as written. Nothing here boots or listens."""

import unittest

from nonos_drive.test_steps_files import problem
from nonos_records import boot, drive, installed, launch

LINE = ("[LAUNCH] {name} pid=41 cert=400 manifest=- attest=- create=- elf=- install=- "
        "queue=- syscall=600 surface=- frame=- total=1000 end={end}{tail}\n")


def exit_line(ms, status="0", name=launch.NAME, spawn=5_000_000):
    tail = f" status={status} spawn_ns={spawn} exit_ns={spawn + int(ms * 1e6)}"
    return LINE.format(name=name, end="exit", tail=tail)


class Launch(unittest.TestCase):
    def test_only_the_terminals_linux_runs_that_ended_zero_count(self):
        text = ("noise " + exit_line(12.5) + exit_line(7, status="1") + exit_line(3, status="-")
                + exit_line(9, name="app.clock") + LINE.format(name=launch.NAME, end="frame", tail="")
                + exit_line(20))
        self.assertEqual(launch.ended(text), [("0", 12.5), ("1", 7.0), ("-", 3.0), ("0", 20.0)])
        fig = launch.figure(text)
        self.assertEqual((fig["n"], fig["p50"], fig["p99"], fig["max"]), (2, 12.5, 20.0, 20.0))
        self.assertIsNone(launch.figure(exit_line(4, status="2")))

    def test_each_first_frame_is_a_start_by_its_name(self):
        frame = lambda name, us: LINE.format(name=name, end="frame", tail="").replace(
            "total=1000", f"total={us}")
        text = (frame("app.terminal", 41_500) + exit_line(9) + frame("app.clock", 8_000)
                + frame("app.terminal", 38_000) + "[LAUNCH] app.files total=9 end=displaced\n")
        self.assertEqual(launch.framed(text),
                         [("app.terminal", 41.5), ("app.clock", 8.0), ("app.terminal", 38.0)])
        got = launch.starts(text)
        self.assertEqual(sorted(got), ["first_frame.app.clock", "first_frame.app.terminal"])
        term = got["first_frame.app.terminal"]
        self.assertEqual((term["n"], term["p50"], term["max"], term["unit"]), (2, 38.0, 41.5, "ms"))
        self.assertEqual(launch.starts(exit_line(4)), {})

    def test_the_rank_is_the_probes(self):
        ms = list(range(1, 201))
        self.assertEqual([launch.percentile(ms, p) for p in (50, 99, 100)], [100, 198, 200])
        self.assertEqual(launch.percentile([7], 99), 7)


class Install(unittest.TestCase):
    def test_done_failed_and_silent(self):
        done = installed.said("x [INSTALL] done: wrote 900 B in 12 ms, verified 900 B in 8 ms\n")
        self.assertEqual((done["done"], done["write_ms"], done["verify_ms"], done["wrote_bytes"]),
                         (True, 12, 8, 900))
        failed = installed.said("[INSTALL] failed after 40 ms: the disk went away\n")
        self.assertEqual(failed, {"line": "[INSTALL] failed after 40 ms: the disk went away",
                                  "done": False})
        self.assertEqual(installed.said("[INIT] up\n"), {"line": None, "done": False})


class Walks(unittest.TestCase):
    def test_every_step_is_one_nonos_drive_takes(self):
        for s in drive.DESKTOP + drive.INSTALL:
            self.assertIsNone(problem(s), s)

    def test_setup_has_its_fourteen_steps_and_the_installer_its_word(self):
        keyed = [s for s in drive.setup(["key:ret"], 1) if s == "key:ret" or s.startswith("type:")]
        # An Enter a step, and one more: the lock asks for its passphrase twice.
        self.assertEqual(len([s for s in keyed if s == "key:ret"]), 14 + 1)
        self.assertEqual(len([s for s in keyed if s.startswith("type:")]), 4)
        self.assertEqual(drive.INSTALL[-3:], [f"type:{drive.CONFIRM}", "key:ret", "until:[INSTALL] :3600"])
        self.assertGreaterEqual(len(drive.WORD), 8)

    def test_the_installed_disk_boots_alone_on_virtio_blk_with_the_install_tpm(self):
        self.assertIn("--tpm", boot.install("/i.img"))
        self.assertIn("--install-target", boot.install("/i.img"))
        self.assertNotIn("--fresh", boot.INSTALLED)
        self.assertNotIn("--image", boot.INSTALLED)
        lane = boot.INSTALLED.index("--lane")
        self.assertEqual(boot.INSTALLED[lane + 1], "target=virtio-blk")
        self.assertEqual(boot.live("/i.img")[:5], boot.INSTALLED[:5])


if __name__ == "__main__":
    unittest.main()
