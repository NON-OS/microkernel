# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The shakedown without a boot: each script is whole and in the order, and
a run keeps what its boots showed, a failure as plainly as a pass."""

import json
import tempfile
import unittest
from pathlib import Path

from nonos_drive.test_steps_files import problem, steps

from nonos_shakedown import record, run, scripts

WAITS = ("then", "until", "logged")
ABOUT = {"date": "2027-01-01", "commit": "c" * 40, "image_sha256": "a" * 64, "accelerator": "kvm", "cpu": "a cpu"}


def boots(ok, seen):
    """A boot that leaves a log and a picture, and stops early unless `ok`."""
    def boot(image, state, folder, path, machine):
        seen.append((path, machine, state.exists()))
        (folder / "serial.log").write_text("[NONOS] Handoff OK\n")
        (folder / "desktop.png").write_bytes(b"png")
        if not ok:
            (folder / "stuck.txt").write_text("stopped at: then:a line:60\nscreen: none\n")
        return ok, False, ""
    return boot


class ScriptsTest(unittest.TestCase):
    def test_every_script_is_in_the_order_and_says_what_it_shows(self):
        files = {p.stem for p in scripts.HERE.glob("*.steps")} - {"prelude"}
        self.assertEqual(files, set(scripts.ORDER))
        for s in scripts.every():
            self.assertTrue(s.shows.endswith("."), s.name)

    def test_every_step_is_one_the_drive_takes_and_every_script_waits_on_the_system(self):
        for path in scripts.HERE.glob("*.steps"):
            taken = steps(path)
            self.assertEqual([p for p in map(problem, taken) if p], [], path.name)
            self.assertTrue(any(s.partition(":")[0] in WAITS for s in taken), path.name)


class RunTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.out = Path(tmp.name) / "record"

    def test_a_pass_keeps_its_log_and_pictures_and_drops_the_machine(self):
        seen = []
        rows = run.every([scripts.read("terminal")], Path("i.img"), None, self.out, boot=boots(True, seen))
        self.assertEqual((rows[0]["state"], rows[0]["pictures"]), ("pass", ["desktop.png"]))
        self.assertTrue((self.out / "terminal/serial.txt").exists())
        self.assertFalse((self.out / "terminal/state").exists())
        path, machine, state = seen[0]
        self.assertEqual([p.stem for p, _ in path], ["prelude", "terminal"])
        self.assertNotIn("--package-drive", machine)
        self.assertTrue(state)

    def test_a_failure_says_the_step_it_stopped_at(self):
        rows = run.every([scripts.read("terminal")], Path("i.img"), None, self.out, boot=boots(False, []))
        self.assertEqual((rows[0]["state"], rows[0]["why"]), ("FAIL", "stopped at: then:a line:60"))
        self.assertFalse(record.passed(rows))
        self.assertIn("FAIL: stopped at: then:a line:60", record.page(ABOUT, rows))

    def test_a_test_with_no_packages_drive_is_skipped_and_proves_nothing(self):
        seen = []
        rows = run.every([scripts.read("linux-rust")], Path("i.img"), None, self.out, boot=boots(True, seen))
        self.assertEqual((rows[0]["state"], seen), ("skipped", []))
        self.assertFalse(record.passed(rows))

    def test_the_packages_drive_reaches_the_machine(self):
        seen = []
        run.every([scripts.read("linux-rust")], Path("i.img"), Path("p.img"), self.out, boot=boots(True, seen))
        self.assertEqual(seen[0][1][-2:], ("--package-drive", "p.img"))

    def test_the_record_holds_the_same_in_both_files(self):
        rows = run.every([scripts.read("terminal")], Path("i.img"), None, self.out, boot=boots(True, []))
        record.write(self.out, ABOUT, rows)
        kept = json.loads((self.out / "results.json").read_text())
        self.assertEqual((kept["image_sha256"], kept["tests"]), ("a" * 64, rows))
        page = (self.out / "README.md").read_text()
        self.assertIn("1 passed, 0 failed, 0 skipped.", page)
        self.assertIn("(terminal/desktop.png)", page)


if __name__ == "__main__":
    unittest.main()
