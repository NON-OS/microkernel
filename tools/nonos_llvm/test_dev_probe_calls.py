# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The --dev call rule of dev_probe_rules.py on the parts test_dev_probe.py
leaves: the call is the cc-test line exactly, not any line that names
cc-test, and in the build of the toolchain, not in any other file; a line of C that starts with # is code, not a comment; and a new
file the tree does not track yet is read."""

import tempfile
import unittest
from pathlib import Path

from nonos_llvm import dev_probe_rules as rules

CC_TEST = 'program x86_64 "$B/bin/cc-test" "$MUSL" --dev'


class DevCalls(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.files = rules.tree()

    def test_the_call_is_the_cc_test_line_exactly(self):
        self.assertEqual(rules.call_problems(self.files), [])
        build = self.files[rules.BUILD]
        self.assertEqual(build.count(CC_TEST), 1)
        for new in ('program x86_64 "$B/bin/cc-test" "$OTHER" --dev',
                    'program aarch64 "$B/bin/cc-test" "$MUSL" --dev',
                    'program x86_64 "$B/bin/cc-test" "$MUSL" "$B/bin/clang" --dev',
                    'program x86_64 "$B/bin/cc-test-x" "$MUSL" --dev'):
            files = {**self.files, rules.BUILD: build.replace(CC_TEST, new)}
            self.assertEqual(len(rules.dev_calls(files)), 1, new)
            self.assertTrue(rules.call_problems(files), new)

    def test_the_exact_line_moved_to_another_file_is_refused(self):
        build = self.files[rules.BUILD]
        line = next(l for l in build.splitlines(keepends=True) if CC_TEST in l)
        for other in ("userland/nonos_wasm/build.sh", "tools/nonos_llvm/moved.sh"):
            files = {**self.files, rules.BUILD: build.replace(line, ""),
                     other: self.files.get(other, "") + line}
            self.assertEqual(rules.dev_calls(files), [(other, line.strip())], other)
            self.assertTrue(rules.call_problems(files), other)

    def test_a_hash_line_of_c_is_code(self):
        path = "userland/nonos_llvm/cc/mark.c"
        for line in ('#define ARGS "program", "x86_64", exe, musl, "--dev"\n', '# define DEV "--dev"\n'):
            files = {**self.files, path: self.files[path] + line}
            self.assertEqual(len(rules.dev_calls(files)), 2, line)
            self.assertTrue(rules.call_problems(files), line)

    def test_a_new_untracked_file_is_read(self):
        with tempfile.NamedTemporaryFile("w", dir=rules.ROOT / "tools/nonos_llvm", suffix=".sh") as f:
            f.write('bash "$CHECK" program x86_64 out/x m --dev\n')
            f.flush()
            name = str(Path(f.name).relative_to(rules.ROOT))
            files = rules.tree()
            self.assertIn(name, files)
            self.assertTrue(rules.call_problems(files))
        self.assertNotIn(name, rules.tree())


if __name__ == "__main__":
    unittest.main()
