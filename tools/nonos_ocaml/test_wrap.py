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
"""wrap.py: each case a sealed functor after the prelude of the runner,
the Testing module where its block includes testing, the dispatch module
in the order of the list, and the order file with the flags of each."""

import os
import tempfile
import unittest

from nonos_ocaml import select, wrap
from nonos_ocaml.fake_tree import FILES, tree


class Wrap(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.tree = tree(os.path.join(self.dir.name, "tree"))
        self.out = os.path.join(self.dir.name, "out")
        self.names = wrap.runs(select.written(self.tree))
        self.assertEqual(wrap.write(self.out, self.tree, self.names), len(self.names))

    def tearDown(self):
        self.dir.cleanup()

    def read(self, name):
        with open(os.path.join(self.out, name), encoding="utf-8") as f:
            return f.read()

    def test_module_names_come_from_the_path(self):
        self.assertEqual(wrap.module("basic-more/tbuffer.ml"), "t_basic_more_tbuffer.ml")
        self.assertEqual(wrap.module("lib-sys/Mixed.Case.ml"), "t_lib_sys_mixed_case.ml")

    def test_a_case_is_its_text_in_a_sealed_functor_after_the_prelude(self):
        text = self.read("t_basic_arrays.ml")
        self.assertEqual(text, "module F (_ : sig end) : sig end = struct\n" + wrap.PRELUDE +
                         '# 1 "basic/arrays.ml"\n' + FILES["basic/arrays.ml"] + "\nend\n")

    def test_testing_is_given_to_the_cases_that_include_it(self):
        self.assertIn("module Testing = Ocaml_test_testing.F (struct end);;\n", self.read("t_basic_more_tbuffer.ml"))
        self.assertNotIn("Testing", self.read("t_basic_arrays.ml"))
        testing = self.read("ocaml_test_testing.ml")
        self.assertTrue(testing.startswith("module F (_ : sig end) = struct\n" + wrap.PRELUDE))

    def test_the_order_compiles_testing_first_and_the_dispatch_last(self):
        order = self.read("order").splitlines()
        self.assertEqual(order[0], "ocaml_test_testing.ml")
        self.assertEqual(order[-1], "ocaml_test_cases.ml")
        self.assertIn("t_basic_flagged.ml -unsafe", order)
        self.assertEqual([l.split()[0] for l in order[1:-1]], [wrap.module(n) for n in self.names])

    def test_case_i_is_the_ith_run_line(self):
        cases = self.read("ocaml_test_cases.ml")
        calls = [l for l in cases.splitlines() if l.startswith("  (fun () ->")]
        self.assertEqual(len(calls), len(self.names))
        for call, name in zip(calls, self.names):
            self.assertIn(wrap.module(name)[:-3].capitalize() + ".F (struct end)", call)
        self.assertTrue(cases.endswith("let () = Ocaml_test.register cases\n"))

    def test_a_case_the_list_names_and_the_tree_refuses_stops_the_write(self):
        from nonos_ocaml import spec
        with self.assertRaises(spec.Refused):
            wrap.write(self.out, self.tree, ["basic/expect.ml"])


if __name__ == "__main__":
    unittest.main()
