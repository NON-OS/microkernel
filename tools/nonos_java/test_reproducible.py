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
"""The jars java-test packs come out the same from every build. jar stamps
each entry with the time its class file was written unless it is given a
time, so two builds of one tree once gave two packs, and the kernel
refused the one it had not taken its records from. Every jar the suite
makes is dated, and, given a JDK in NONOS_TEST_JDK, classes.sh run twice
seconds apart makes the same bytes."""

import filecmp
import os
import re
import subprocess
import tempfile
import time
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUITE = os.path.join(ROOT, "userland", "nonos_java", "suite")
CLASSES = os.path.join(SUITE, "classes.sh")


class Dated(unittest.TestCase):
    def test_every_jar_the_suite_makes_is_given_a_time(self):
        made = 0
        for name in sorted(os.listdir(SUITE)):
            if not name.endswith(".sh"):
                continue
            for line in open(os.path.join(SUITE, name)):
                if re.search(r'bin/jar"? --create', line):
                    made += 1
                    self.assertIn('--date="$JAR_DATE"', line, f"{name}: {line.strip()}")
        self.assertEqual(made, 2, "classes.sh makes java-test.jar and hello.jar")

    def test_the_time_is_one_jar_takes(self):
        date = re.search(r"^JAR_DATE=(\S+)$", open(CLASSES).read(), re.M).group(1)
        # jar refuses a time before 1980-01-01T00:00:02Z, the earliest a zip holds.
        self.assertGreaterEqual(date, "1980-01-01T00:00:02Z")
        self.assertRegex(date, r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$")


@unittest.skipUnless(os.environ.get("NONOS_TEST_JDK"), "NONOS_TEST_JDK names no JDK")
class TwoBuilds(unittest.TestCase):
    def test_classes_twice_makes_the_same_jars(self):
        jdk = os.environ["NONOS_TEST_JDK"]
        with tempfile.TemporaryDirectory() as d:
            tree = os.path.join(d, "tree")
            os.makedirs(os.path.join(tree, "test"))
            open(os.path.join(tree, "cases.txt"), "w").close()
            for i in (1, 2):
                subprocess.run(["bash", CLASSES, jdk, tree, os.path.join(d, f"out{i}")], check=True,
                               capture_output=True)
                time.sleep(2.1)
            for jar in ("java-test.jar", "hello.jar"):
                self.assertTrue(filecmp.cmp(os.path.join(d, "out1", jar), os.path.join(d, "out2", jar),
                                            shallow=False), f"{jar} differs between two builds")


if __name__ == "__main__":
    unittest.main()
