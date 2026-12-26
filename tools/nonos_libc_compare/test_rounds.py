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
"""libc-test, libcxx-test and CPython regrtest in bounded boots: the steps of one boot,
and where the next one starts (rounds.py, suites.py)."""

import unittest

from nonos_libc_compare import rounds
from nonos_libc_compare.suites import SUITES

LIBC = SUITES["libc-test"]
PY = SUITES["regrtest"]
CXX = SUITES["libcxx-test"]
ZIG = SUITES["zig-std"]
LUA = SUITES["lua"]
RUBY = SUITES["ruby"]
PERL = SUITES["perl"]
PHP = SUITES["php"]
OCAML = SUITES["ocaml"]
ERLANG = SUITES["erlang"]


class Rounds(unittest.TestCase):
    def test_each_whole_run_is_its_committed_steps(self):
        for suite, rounds_in_file in ((LIBC, 1), (CXX, 12), (ZIG, 8), (LUA, 4), (RUBY, 1), (PERL, 6),
                                      (PHP, 6), (OCAML, 4), (ERLANG, 1), (PY, 60)):
            lines = rounds.lines_of(suite)
            setup, one = rounds.split(lines, suite.resume)
            self.assertEqual(lines.count(suite.resume), rounds_in_file)
            self.assertEqual(rounds.steps(suite, 0, rounds_in_file), lines)
            self.assertEqual(one[0], "type:libctest1" if rounds_in_file > 1 else "key:ctrl+c",
                             "a round unlocks first, but for one a rounds: step runs with auto-lock off")
            self.assertEqual(one[-1], f"shot:{suite.shot}-01")

    def test_a_later_boot_starts_libc_test_at_its_test(self):
        out = rounds.steps(LIBC, 147, 3)
        setup, one = rounds.split(rounds.lines_of(LIBC), LIBC.resume)
        self.assertEqual(out[:len(setup)], setup)
        end = rounds.tail(rounds.lines_of(LIBC))
        self.assertEqual(end, ["ends:SUMMARY total|BATCH:900"])
        self.assertEqual(len(out), len(setup) + 3 * len(one) + len(end))
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900", "a later boot waits for the verdict")
        commands = [l for l in out if l.startswith("type:libc-test")]
        self.assertEqual(commands, ["type:libc-test 147", LIBC.resume, LIBC.resume])
        self.assertEqual([l for l in out if l.startswith("shot:run-")],
                         ["shot:run-01", "shot:run-02", "shot:run-03"])

    def test_a_later_boot_starts_libcxx_test_at_its_test(self):
        out = rounds.steps(CXX, 700, 2)
        commands = [l for l in out if l.startswith("type:libcxx-test")]
        self.assertEqual(commands, ["type:libcxx-test 700", CXX.resume])

    def test_a_later_boot_starts_zig_std_at_its_test(self):
        out = rounds.steps(ZIG, 2048, 2)
        commands = [l for l in out if l.startswith("type:zig-std")]
        self.assertEqual(commands, ["type:zig-std 2048", ZIG.resume])

    def test_a_later_boot_starts_lua_test_at_its_case(self):
        out = rounds.steps(LUA, 17, 2)
        commands = [l for l in out if l.startswith("type:lua-test")]
        self.assertEqual(commands, ["type:lua-test 17", LUA.resume])

    def test_a_later_boot_starts_ruby_test_at_its_case(self):
        out = rounds.steps(RUBY, 1700, 2)
        commands = [l for l in out if l.startswith("type:ruby-test")]
        self.assertEqual(commands, ["type:ruby-test 1700", RUBY.resume])

    def test_a_later_boot_starts_perl_test_at_its_case(self):
        out = rounds.steps(PERL, 120, 2)
        commands = [l for l in out if l.startswith("type:perl-test")]
        self.assertEqual(commands, ["type:perl-test 120", PERL.resume])

    def test_a_later_boot_writes_the_regrtest_place_then_resumes(self):
        out = rounds.steps(PY, 412, 2)
        at = out.index("type:echo 412 n 0 0 0 0 0 > /tmp/regrtest.at")
        self.assertEqual(out[at + 1:at + 4], ["key:ret", "wait:3", PY.resume])
        self.assertEqual(out.count(PY.resume), 2, "the first round resumes from the place written")
        self.assertEqual([l for l in out if l.startswith("shot:")][-2:], ["shot:round-01", "shot:round-02"])

    def test_the_place_written_reads_as_the_runner_reads_it(self):
        line = PY.start(412)[0].split("type:echo ", 1)[1].split(" > ")[0]
        at, state, *counts = line.split()
        self.assertEqual((int(at), state, [int(c) for c in counts]), (412, "n", [0] * 5))
        runner = (PY.steps.parents[1] / "nonos_regrtest.py").read_text()
        self.assertIn('WORK = os.environ.get("NONOS_REGRTEST_DIR", "/tmp")', runner)
        self.assertIn('AT = WORK + "/regrtest.at"', runner)
        self.assertIn('COUNTED = ("pass", "fail", "skip", "crash", "other")', runner)

    def test_a_boot_needs_a_round_and_a_real_index(self):
        with self.assertRaises(ValueError):
            rounds.steps(LIBC, 0, 0)
        with self.assertRaises(ValueError):
            rounds.steps(PY, -1, 2)

    def test_the_next_boot_starts_past_the_last_test_begun(self):
        first = "[serial] RUN 0 a\nPASS a\nRUN 1 b\nPASS b\nBATCH stops before 2 c\n"
        second = "\x1b[0mRUN 2 c\nPASS c\nRUN 3 d\n"
        self.assertEqual(rounds.next_start([]), 0)
        self.assertEqual(rounds.next_start([first]), 2)
        self.assertEqual(rounds.next_start([first, second]), 4, "d began and hung: it is left")
        py = "[cpython] RUN 7 test_os\nRESULT test_os PASS (code 0)\n"
        self.assertEqual(rounds.next_start([py]), 8)

    def test_a_summary_of_either_suite_ends_the_run(self):
        libc = "RUN 9 z\nPASS z\nSUMMARY total 10 pass 10 fail 0 crash 0 timeout 0 skip 0\n"
        py = "RUN 9 z\nSUMMARY modules 10 pass 9 fail 1 skip 0 crash 0 other 0\n"
        self.assertIsNone(rounds.next_start(["RUN 0 a\n", libc]))
        self.assertIsNone(rounds.next_start([py]))


if __name__ == "__main__":
    unittest.main()
