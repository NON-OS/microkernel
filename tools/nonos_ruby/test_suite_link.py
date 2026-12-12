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
"""ruby-test links the extensions and encodings as ruby does: suite/build.sh
reads EXTOBJS, EXTLIBS and EXTLDFLAGS from exts.mk and hands them, with the
encodings, to the link of ruby-test.mk. The lines of build.sh are run here
against a build tree whose compiler only prints the link line."""

import os
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUITE = os.path.join(ROOT, "userland", "nonos_ruby", "suite")
TREE = {
    "GNUmakefile": "CC = echo LINK\nOBJEXT = o\nCOUTFLAG = -o\nOUTFLAG = -o\n"
                   "ENCOBJS = enc/encinit.o enc/libenc.a\nLIBRUBYARG = libruby-static.a\n"
                   "MAINLIBS = -lm\nXLDFLAGS = $(EXTLDFLAGS)\n",
    "exts.mk": "EXTOBJS = ext/extinit.o \\\n\text/json/parser.a ext/digest/digest.a\n"
               "EXTLIBS = -lz\nEXTLDFLAGS = -Wl,--as-needed\nall: ; @false\n",
}


def link_lines():
    with open(os.path.join(SUITE, "build.sh")) as f:
        lines = f.read().splitlines()
    start = next(i for i, l in enumerate(lines) if l.startswith("ext() {"))
    end = next(i for i in range(start, len(lines)) if '"$T/ruby-test"' in lines[i])
    return "\n".join(lines[start:end + 1])


def run(tree):
    with tempfile.TemporaryDirectory() as out:
        os.mkdir(os.path.join(out, "build"))
        open(os.path.join(out, "ruby-test.pack"), "w").close()
        for name, text in tree.items():
            with open(os.path.join(out, "build", name), "w") as f:
                f.write(text)
        script = 'fail() { echo "FAIL $*"; exit 1; }\nset -euo pipefail\n' + link_lines()
        env = dict(os.environ, OUT=out, HERE=SUITE, T=out)
        return subprocess.run(["bash", "-c", script], env=env, capture_output=True, text=True)


class SuiteLink(unittest.TestCase):
    def test_link_names_extensions_then_encodings(self):
        r = run(TREE)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        link = [l for l in r.stdout.splitlines() if l.startswith("LINK") and l.endswith("/ruby-test")]
        self.assertEqual(len(link), 1, r.stdout)
        words = link[0].split()
        order = ["-Wl,--as-needed", "ext/extinit.o", "ext/json/parser.a", "ext/digest/digest.a",
                 "enc/encinit.o", "enc/libenc.a", "libruby-static.a", "-lm", "-lz"]
        self.assertEqual([w for w in words if w in order], order)

    def test_no_extinit_is_refused(self):
        tree = dict(TREE, **{"exts.mk": "EXTOBJS = dmyext.o\nEXTLIBS =\nEXTLDFLAGS =\n"})
        r = run(tree)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("names no ext/extinit.o", r.stdout + r.stderr)


if __name__ == "__main__":
    unittest.main()
