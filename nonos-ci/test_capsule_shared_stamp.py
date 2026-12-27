# NONOS Operating System (AGPL-3.0-or-later)
"""A change in a shared userland library rebuilds every capsule through one
stamp (nonos-mk/capsule.mk): make reads the tens of thousands of shared
sources once, as the prerequisites of the stamp, not once for each capsule,
which made every parse of the lanes take seconds. Asked of make itself, in
the mode of the flake's shell that reads every lane, with no file written
but the stamp under a directory of the test's own."""

import os
import re
import shutil
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SHARED = "userland/libc/src/lib.rs"
CAPSULES = ("about", "linux", "vfs")
# A capsule names its own sources, its manifests and a few stamps: far
# fewer than the shared sources, which number in the tens of thousands.
MOST = 2000


def make(*args, target_dir):
    """make in the flake's mode. -r: the built-in implicit rules, searched for
    each of the shared sources, cost seconds and play no part in the stamp."""
    env = dict(os.environ, NONOS_IN_FLAKE="1")
    return subprocess.run(["make", "-r", "--no-print-directory", f"TARGET_DIR={target_dir}", *args], cwd=ROOT,
                          env=env, capture_output=True, text=True, timeout=300)


@unittest.skipUnless(shutil.which("make"), "the rules are read by make")
class SharedStamp(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = tempfile.TemporaryDirectory()
        cls.target = cls.dir.name
        words = " ".join(f"$({c}_BIN)" for c in CAPSULES) + " $(NONOS_CAPSULE_SHARED_STAMP)"
        tell = make("-s", "--eval", f"tell: ; @echo {words}", "tell", target_dir=cls.target)
        assert tell.returncode == 0, tell.stderr
        *cls.bins, cls.stamp = tell.stdout.splitlines()[-1].split()
        db = make("-pqs", "--eval", "tell: ; @true", "tell", target_dir=cls.target).stdout
        cls.rules = {}
        for line in db.splitlines():
            m = re.match(r"^([^#\s:][^:]*):(?!=)\s*(.*)$", line)
            if m and m.group(1) in cls.bins + [cls.stamp]:
                cls.rules.setdefault(m.group(1), set()).update(m.group(2).split())

    @classmethod
    def tearDownClass(cls):
        cls.dir.cleanup()

    def test_the_stamp_reads_the_shared_sources(self):
        self.assertTrue(self.stamp.startswith(self.target + "/"), self.stamp)
        self.assertIn(SHARED, self.rules[self.stamp])
        self.assertGreater(len(self.rules[self.stamp]), MOST)

    def test_each_capsule_names_the_stamp_and_not_the_sources(self):
        for b in self.bins:
            self.assertIn(self.stamp, self.rules[b], b)
            self.assertNotIn(SHARED, self.rules[b], b)
            self.assertLess(len(self.rules[b]), MOST, b)

    def test_a_newer_shared_source_puts_the_stamp_out_of_date(self):
        made = make(self.stamp, target_dir=self.target)
        self.assertEqual(made.returncode, 0, made.stderr)
        self.assertTrue(os.path.isfile(self.stamp))
        self.assertEqual(make("-q", self.stamp, target_dir=self.target).returncode, 0, "made, it is up to date")
        self.assertEqual(make("-q", "-W", SHARED, self.stamp, target_dir=self.target).returncode, 1)


if __name__ == "__main__":
    unittest.main()
