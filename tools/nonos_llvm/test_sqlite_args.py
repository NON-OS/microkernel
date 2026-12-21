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
"""sqlite_args.py: the one line of the make log that links testfixture,
its continued lines joined; its defines and sources made paths of the
drive, gen/ first among the include directories; a source of neither the
release nor its build refused, and a log with no such line or two."""

import tempfile
import unittest
from pathlib import Path

from nonos_llvm import sqlite_args

REL, BLD = "/w/sqlite-src-3500400", "/w/sql"
LINK = (f"cc -DSQLITE_TEST=1 -DTCLSH_INIT_PROC=sqlite3TestInit -I. -I{REL}/src -O2 \\\n"
        f"  -o testfixture {REL}/src/test1.c {REL}/ext/fts5/fts5_tcl.c \\\n"
        f"  sqlite3.c {BLD}/tclsqlite-ex.c -L/w/lib -ltcl8.6 -lz -lm\n")


def log(d, text):
    p = Path(d) / "make.log"
    p.write_text(text)
    return str(p)


class SqliteArgs(unittest.TestCase):
    def test_the_link_line_becomes_paths_of_the_drive(self):
        with tempfile.TemporaryDirectory() as d:
            got = sqlite_args.text(log(d, f"rm -f testfixture\ncc -c -o x.o x.c\n{LINK}"), REL, BLD)
        self.assertEqual(got.splitlines(), [
            "-DSQLITE_TEST=1", "-DTCLSH_INIT_PROC=sqlite3TestInit",
            "-I@D/gen", "-I@D/src", "-I@D/ext/fts5",
            "@D/src/test1.c", "@D/ext/fts5/fts5_tcl.c", "@D/gen/sqlite3.c", "@D/gen/tclsqlite-ex.c"])

    def test_a_source_from_elsewhere_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(SystemExit):
                sqlite_args.text(log(d, LINK.replace("sqlite3.c", "/usr/src/other.c")), REL, BLD)

    def test_one_link_line_and_no_more(self):
        with tempfile.TemporaryDirectory() as d:
            for text in ("cc -o sqlite3 shell.c\n", LINK + LINK):
                with self.assertRaises(SystemExit):
                    sqlite_args.text(log(d, text), REL, BLD)


if __name__ == "__main__":
    unittest.main()
