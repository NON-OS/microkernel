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
"""select.py: a call that starts a program, reaches another node, uses the
network, loads a shared object or ends the emulator leaves out the test
whose body holds it, or the whole file when it is outside every test; a
test is found inside a describe and by a macro whose name ends in test;
the first reason in order names the call; the listing walks the tree in
the order of the paths; and the committed files.txt is a list of that
form."""

import os
import tempfile
import unittest
from pathlib import Path

from nonos_elixir import select

FILES = Path(__file__).resolve().parents[2] / "userland/nonos_elixir/suite/files.txt"

TEXT = """Code.require_file("test_helper.exs", __DIR__)

defmodule ATest do
  use ExUnit.Case

  describe "cmd" do
    test "runs a program" do
      assert {_, 0} = System.cmd("true", [])
    end

    test "is plain" do
      assert 1 + 1 == 2
    end
  end

  stderr_test "uses a socket", %{} do
    :gen_tcp.listen(0, [])
  end
end
"""


class Select(unittest.TestCase):
    def test_a_call_inside_a_test_leaves_out_that_test(self):
        kind, parts = select.judge(TEXT)
        self.assertEqual(kind, "run")
        self.assertEqual([line for line, _ in parts], [7, 16])
        self.assertEqual(parts[0][1], "starts a program or a port: NONOS starts no process from here "
                                      "(System.cmd, line 8)")
        self.assertEqual(parts[1][1], "uses the network (:gen_tcp, line 17)")

    def test_a_call_outside_every_test_leaves_out_the_file(self):
        text = TEXT.replace("  use ExUnit.Case\n", "  use ExUnit.Case\n  defp run(c), do: elixir(c)\n")
        self.assertEqual(select.judge(text), ("skip", "starts a program or a port: NONOS starts no process "
                                                      "from here (elixir, line 5)"))

    def test_each_reason_and_its_order(self):
        for line, why in (("System.halt(1)", "ends or restarts"), (":peer.start(%{})", "another node"),
                          ("Node.connect(n)", "another node"), (":os.cmd(~c\"ls\")", "starts a program"),
                          ("Port.open({:spawn, ~c\"x\"}, [])", "starts a program"),
                          (":gen_udp.open(0)", "uses the network"), (":erl_ddll.load(~c\".\", ~c\"x\")", "shared"),
                          (":os.cmd(System.halt())", "ends or restarts")):
            with self.subTest(line=line):
                self.assertTrue(select.reason(line)[0].startswith(why) or why in select.reason(line)[0])
        for line in ("Process.alive?(self())", "PathHelpers.elixir_executable()", ":erpc.call(node(), M, :f, [])",
                     "Model.Node.new()", "[:peer, :election]", ":global.register_name(:a, self())"):
            self.assertIsNone(select.reason(line), line)

    def test_the_listing_walks_the_tree_in_order(self):
        with tempfile.TemporaryDirectory() as d:
            for name, text in (("b_test.exs", TEXT), ("a/z_test.exs", "test \"x\" do\nend\n"),
                               ("fixtures/data.exs", "System.halt()"), ("c_test.exs", "System.cmd(\"x\", [])\n")):
                os.makedirs(os.path.dirname(os.path.join(d, name)), exist_ok=True)
                Path(d, name).write_text(text)
            lines = select.listing(d)
        self.assertEqual([l.split(":")[0] for l in lines[1:]],
                         ["run a/z_test.exs", "run b_test.exs", "part b_test.exs 7", "part b_test.exs 16",
                          "skip c_test.exs"])

    def test_the_committed_list_has_that_form(self):
        lines = FILES.read_text().splitlines()
        self.assertTrue(lines[0].startswith("# Made by python3 -m nonos_elixir.select"))
        names, run = [], None
        for line in lines[1:]:
            kind, rest = line.split(" ", 1)
            if kind == "part":
                self.assertEqual(rest.split(" ")[0], run, line)
                continue
            name = rest.split(":")[0]
            self.assertTrue(name.endswith("_test.exs"), line)
            names.append(name)
            run = name if kind == "run" else None
        self.assertEqual(names, sorted(names))
        self.assertEqual(len(names), 117)


if __name__ == "__main__":
    unittest.main()
