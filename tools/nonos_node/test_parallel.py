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
"""parallel.py: a test is kept only when one node can run it in a Worker
with no child process, no network beyond loopback IPv4, no inspector, no
compiler, no Intl and only flags a Worker takes; only test files directly
under test/parallel count; the list in the tree names the pinned release
and the count of its tests."""

import io
import os
import tarfile
import tempfile
import unittest

from nonos_node import parallel, pins

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
LIST = os.path.join(ROOT, "userland", "nonos_node", "test", "node-parallel.txt")
PLAIN = "'use strict';\nconst common = require('../common');\nconst assert = require('assert');\n"


class Kept(unittest.TestCase):
    def test_plain_test_is_kept(self):
        self.assertEqual(parallel.kept(PLAIN + "assert.ok(true);\n"), [])

    def test_flags_a_worker_takes_are_kept(self):
        text = "// Flags: --expose-internals --no-warnings\n" + PLAIN
        self.assertEqual(parallel.kept(text), ["--expose-internals", "--no-warnings"])
        text = "// Flags: --unhandled-rejections=strict\n" + PLAIN
        self.assertEqual(parallel.kept(text), ["--unhandled-rejections=strict"])

    def test_flags_of_v8_or_the_process_are_refused(self):
        for flag in ("--expose-gc", "--max-old-space-size=32", "--permission", "--abort-on-uncaught-exception"):
            self.assertIsNone(parallel.kept(f"// Flags: --no-warnings {flag}\n" + PLAIN), flag)

    def test_each_refusal(self):
        cases = {
            "child process": ("require('child_process')", "spawnSync(x)", "fork(f)", "execFile(f)",
                              "process.execPath", "require('cluster')"),
            "network": ("require('dns')", "import 'node:dns'", "common.hasIPv6", "'::1'", "dgram 'udp6'",
                        "s.addMembership(a)", "os.networkInterfaces()", "common.PIPE"),
            "inspector": ("require('inspector')", "// Flags: --inspect"),
            "compiler": ("%OptimizeFunctionOnNextCall(f)", "new WebAssembly.Module(b)", "fixtures/x.wasm",
                         "--jitless", "maglev"),
            "intl": ("new Intl.DateTimeFormat()", "common.hasIntl", "n.toLocaleString()", "process.versions.icu"),
            "worker": ("common.skipIfWorker()", "process.chdir(d)", "process.umask(0o22)", "process.setuid(1)",
                       "process.on('SIGINT', f)", "process.kill(pid)", "process.abort()"),
        }
        self.assertEqual(set(cases), set(parallel.REFUSED))
        for why, texts in cases.items():
            for text in texts:
                self.assertIsNone(parallel.kept(PLAIN + text + "\n"), f"{why}: {text}")

    def test_reading_umask_is_kept(self):
        self.assertEqual(parallel.kept(PLAIN + "const m = process.umask();\n"), [])


class Tests(unittest.TestCase):
    def tarball(self, d, files):
        path = os.path.join(d, "node.tar.xz")
        with tarfile.open(path, "w:xz") as t:
            for name, text in files:
                data = text.encode()
                info = tarfile.TarInfo(f"node-v1/{name}")
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))
        return path

    def test_only_test_files_directly_under_parallel(self):
        files = [("test/parallel/test-b.mjs", PLAIN), ("test/parallel/test-a.js", "// Flags: --no-warnings\n"),
                 ("test/parallel/test-c.cjs", PLAIN), ("test/parallel/sub/test-d.js", PLAIN),
                 ("test/parallel/helper.js", PLAIN), ("test/parallel/test-e.py", PLAIN),
                 ("test/sequential/test-f.js", PLAIN), ("test/parallel/test-g.js", "require('child_process')")]
        with tempfile.TemporaryDirectory() as d:
            got = parallel.tests(self.tarball(d, files), "node-v1")
        self.assertEqual(got, ["test/parallel/test-a.js --no-warnings", "test/parallel/test-b.mjs",
                               "test/parallel/test-c.cjs"])


class List(unittest.TestCase):
    def test_list_names_the_pinned_release(self):
        with open(LIST) as f:
            lines = f.read().splitlines()
        self.assertIn(pins.NODE.name, lines[0])
        tests = [line for line in lines if not line.startswith("#")]
        self.assertEqual(lines[1].split()[1], str(len(tests)))
        paths = [line.split()[0] for line in tests]
        self.assertEqual(paths, sorted(paths))
        self.assertEqual(len(paths), len(set(paths)))
        for line in tests:
            path, *flags = line.split()
            self.assertTrue(path.startswith(parallel.DIR) and path.endswith(parallel.SUFFIXES), line)
            self.assertTrue(all(f.split("=")[0] in parallel.WORKER_FLAGS for f in flags), line)


if __name__ == "__main__":
    unittest.main()
