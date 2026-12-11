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
"""The patch series of userland/nonos_java, read without the OpenJDK
source: each patch says what it changes and why before its first diff,
changes only files under make/ and src/, and no file is changed by two
patches, so build.sh can apply the series onto the pristine tree with no
fuzz. The files the series adds apply onto an empty tree. No added line
traps into the kernel itself or calls the vsyscall page."""

import os
import re
import subprocess
import tempfile
import unittest

from nonos_java.series import added_lines, changed, parts, series

TRAP = re.compile(r'"\s*(syscall|svc\b|int\s+\$0x80)|VSYSCALL_ADDR|__asm__.*\bsyscall\b')


class Series(unittest.TestCase):
    def test_there_is_a_series(self):
        self.assertGreaterEqual(len(series()), 4)

    def test_each_patch_says_what_and_why(self):
        for name, text in series():
            head = re.split(r"(?m)^--- ", text)[0].strip().splitlines()
            self.assertRegex(head[0], r"^[a-z_.+-]+: \S", name)
            self.assertEqual(head[1], "", name)
            self.assertGreaterEqual(len(head), 4, name)

    def test_only_build_and_source_files(self):
        for name, text in series():
            files = parts(text)
            self.assertTrue(files, name)
            for path, _, _ in files:
                self.assertRegex(path, r"^(make|src)/", name)

    def test_no_file_in_two_patches(self):
        seen = {}
        for name, text in series():
            for path, _, _ in parts(text):
                self.assertNotIn(path, seen, f"{path}: {name} and {seen.get(path)}")
                seen[path] = name

    def test_changed_leaves_out_added_files(self):
        added = {path for _, text in series() for path, _, new in parts(text) if new}
        self.assertTrue(added)
        self.assertTrue(changed())
        self.assertFalse(added & set(changed()))

    def test_added_files_apply_on_an_empty_tree(self):
        with tempfile.TemporaryDirectory() as tree:
            for name, text in series():
                for path, diff, added in parts(text):
                    if not added:
                        continue
                    r = subprocess.run(["patch", "-p1", "-s", "-f", "-F", "0"], input=diff, text=True,
                                       cwd=tree, capture_output=True, check=False)
                    self.assertEqual(r.returncode, 0, f"{name}: {path}: {r.stdout}{r.stderr}")
                    with open(os.path.join(tree, path), encoding="utf-8") as f:
                        self.assertEqual(f.read().splitlines(), added_lines(diff))

    def test_no_added_line_traps(self):
        for name, text in series():
            for path, diff, _ in parts(text):
                for line in added_lines(diff):
                    self.assertIsNone(TRAP.search(line), f"{name}: {path}: {line}")

    def test_the_trap_rule_sees_a_trap(self):
        self.assertTrue(TRAP.search('__asm__ volatile ("syscall" : "=a"(ret));'))
        self.assertTrue(TRAP.search("vgetcpu_t vgetcpu = (vgetcpu_t)VSYSCALL_ADDR(__NR_vgetcpu);"))
        self.assertIsNone(TRAP.search("retval = syscall(SYS_getcpu, &cpu, nullptr, nullptr);"))


if __name__ == "__main__":
    unittest.main()
