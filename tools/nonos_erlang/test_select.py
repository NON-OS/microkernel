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
"""A case runs unless a call it reaches meets a rule, in the order of the
rules, or lies outside what erlang-test carries or gives; a broken suite
or a line that is not of the listing refuses the listing."""

import io
import os
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

from nonos_erlang import select

CARRIED = {"lists", "erlang", "file", "maps", "os", "init", "gen_tcp", "erl_ddll", "peer"}
RUNS = "case a_SUITE/runs lists:map/2\n"


def one(line, modules=CARRIED):
    first, out = select.cases([RUNS, line], modules)
    assert first == "run a_SUITE/runs"
    return out


class Reason(unittest.TestCase):
    def test_a_case_of_carried_calls_runs(self):
        self.assertEqual(select.cases(["case a_SUITE/x lists:map/2 maps:get/2\n"], CARRIED),
                         ["run a_SUITE/x"])

    def test_each_rule_names_the_call(self):
        for call, why in (("erlang:halt/1", "ends or restarts"), ("init:stop/0", "ends or restarts"),
                          ("peer:start/1", "no distribution"), ("erlang:spawn/4", "no distribution"),
                          ("os:cmd/1", "starts a program"), ("erlang:open_port/2", "starts a program"),
                          ("inet_gethost_native:gethostbyname/1", "starts a program"),
                          ("gen_tcp:listen/2", "uses the network"),
                          ("erl_ddll:load/2", "no dynamic loader"),
                          ("erlang:load_nif/2", "no dynamic loader")):
            with self.subTest(call=call):
                line = one(f"case s_SUITE/g/c lists:map/2 {call}\n", CARRIED | {"inet_gethost_native"})
                self.assertTrue(line.startswith("skip s_SUITE/g/c: "), line)
                self.assertIn(why, line)
                self.assertIn(f"({call})", line)

    def test_a_local_spawn_runs(self):
        self.assertEqual(select.cases(["case s_SUITE/c erlang:spawn/1 erlang:spawn/3\n"], CARRIED),
                         ["run s_SUITE/c"])

    def test_the_first_rule_wins_and_a_rule_comes_before_a_module(self):
        self.assertIn("ends or restarts", one("case s_SUITE/c gen_tcp:connect/3 erlang:halt/0\n"))
        self.assertIn("starts a program", one("case s_SUITE/c ssl:start/0 os:cmd/1\n"))

    def test_a_shim_function_not_given_is_left_out(self):
        line = one("case s_SUITE/c ct:get_config/1\n")
        self.assertEqual(line, "skip s_SUITE/c: calls ct:get_config/1, which the runner does not give")
        self.assertEqual(select.cases(["case s_SUITE/c ct:fail/1\n"], CARRIED), ["run s_SUITE/c"])

    def test_a_module_not_carried_is_left_out(self):
        line = one("case s_SUITE/c mnesia:start/0\n")
        self.assertEqual(line, "skip s_SUITE/c: calls mnesia:start/0, of a module erlang-test does not carry")


class Refused(unittest.TestCase):
    def test_a_broken_suite(self):
        with self.assertRaisesRegex(select.Malformed, "b_SUITE does not list its cases: badarg"):
            select.cases(["case a_SUITE/x\n", "broken b_SUITE badarg\n"], CARRIED)

    def test_a_name_with_no_case_or_a_colon(self):
        for line in ("case a_SUITE\n", "case a:SUITE/x\n", "cases a_SUITE/x\n", "case\n"):
            with self.subTest(line=line), self.assertRaises(select.Malformed):
                select.cases([line], CARRIED)

    def test_a_listing_with_nothing_to_run(self):
        with self.assertRaisesRegex(select.Malformed, "no case to run"):
            select.cases(["case a_SUITE/x os:cmd/1\n", "\n"], CARRIED)

    def test_blank_lines_are_passed_over(self):
        self.assertEqual(select.cases(["\n", RUNS, "  \n"], CARRIED), ["run a_SUITE/runs"])


class Command(unittest.TestCase):
    def run_main(self, listing):
        with tempfile.TemporaryDirectory() as d:
            lp, mp = os.path.join(d, "listing"), os.path.join(d, "modules")
            with open(lp, "w") as f:
                f.write(listing)
            with open(mp, "w") as f:
                f.write("\n".join(sorted(CARRIED)) + "\n")
            out = io.StringIO()
            with redirect_stdout(out):
                rc = select.main([lp, mp])
            return rc, out.getvalue()

    def test_prints_a_header_then_the_lines(self):
        rc, out = self.run_main("case a_SUITE/x lists:map/2\ncase a_SUITE/y os:cmd/1\n")
        self.assertEqual(rc, 0)
        lines = out.splitlines()
        self.assertTrue(lines[0].startswith("# Made by python3 -m nonos_erlang.select"))
        self.assertEqual(lines[1:], ["run a_SUITE/x",
                                     "skip a_SUITE/y: starts a program or a port: NONOS starts no "
                                     "process from here (os:cmd/1)"])

    def test_a_malformed_listing_fails_and_prints_nothing(self):
        with redirect_stderr(io.StringIO()):
            rc, out = self.run_main("broken a_SUITE nofile\n")
        self.assertEqual((rc, out), (1, ""))


if __name__ == "__main__":
    unittest.main()
