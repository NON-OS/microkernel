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
"""lit expressions as the directives of the libc++ write them, and the choice of
tests: UNSUPPORTED and XFAIL as any-of lists, REQUIRES as all-of across its
lines, regular expressions in {{...}}, conditional compile flags, and the
tests left out with why, from a small tree laid out as libcxx/test is."""

import tempfile
import unittest
from pathlib import Path

from nonos_libcxx_tests import select
from nonos_libcxx_tests.lit_expr import Error, evaluate

F = select.FEATURES


class Expr(unittest.TestCase):
    def test_operators_and_regular_expressions(self):
        self.assertTrue(evaluate("c++23", F))
        self.assertFalse(evaluate("c++03 || c++11", F))
        self.assertTrue(evaluate("!c++20 && std-at-least-c++23", F))
        self.assertTrue(evaluate("clang-{{2[01]}}", F))
        self.assertFalse(evaluate("target={{.+}}-apple-{{.+}}", F))
        self.assertTrue(evaluate("(false || true) && !(c++26)", F))

    def test_a_broken_expression_is_an_error(self):
        for bad in ("c++23 &&", "(c++23", "&& c++23", "c++23 )", "c++23 *"):
            with self.assertRaises(Error, msg=bad):
                evaluate(bad, F)


class Choose(unittest.TestCase):
    def test_module_dependencies_are_kept_with_the_compile_flags(self):
        for deps, module in (("std", "std"), ("std std.compat", "std.compat")):
            with self.subTest(deps=deps):
                source = f"// MODULE_DEPENDENCIES: {deps}\n// ADDITIONAL_COMPILE_FLAGS: -DX=1\n"
                self.assertEqual(select.decide(source, "libcxx"), ("run", (module, ["-DX=1"])))
        with self.assertRaisesRegex(Error, r"unknown C\+\+ module dependencies: other"):
            select.decide("// MODULE_DEPENDENCIES: other", "libcxx")

    def test_each_test_runs_or_is_left_out_with_why(self):
        tests = {
            "plain": "int main(int, char**) { return 0; }\n",
            "old": "// UNSUPPORTED: c++03, c++23\nint main(int, char**) {}\n",
            "xfail": "// XFAIL: clang-21\nint main(int, char**) {}\n",
            "locale": "// REQUIRES: has-unix-headers\n// REQUIRES: locale.fr_FR.UTF-8\nint main(int, char**) {}\n",
            "flags": "// ADDITIONAL_COMPILE_FLAGS: -DX=1\n// ADDITIONAL_COMPILE_FLAGS(gcc): -DG\n"
                     "// ADDITIONAL_COMPILE_FLAGS(has-fconstexpr-steps): -fconstexpr-steps=9\n"
                     "#include <thread>\nint main(int, char**) { std::thread t; }\n",
            "files": "// FILE_DEPENDENCIES: input.txt\nint main(int, char**) {}\n",
            "subst": "// ADDITIONAL_COMPILE_FLAGS: %{some-dir}\nint main(int, char**) {}\n",
        }
        with tempfile.TemporaryDirectory() as d:
            std = Path(d) / "test/std/x"
            std.mkdir(parents=True)
            for name, text in tests.items():
                (std / f"{name}.pass.cpp").write_text(text)
            (std / "only.compile.pass.cpp").write_text("// compiled, never run\n")
            run, skip = select.choose(d)
        self.assertEqual([(n, t, f) for n, _, t, _, f in run],
                         [("std/x/flags", 1, ["-DX=1", "-fconstexpr-steps=9"]), ("std/x/plain", 0, [])])
        self.assertRegex(run[1][1], r"^t_std_x_plain_[a-f0-9]{64}$")
        why = dict(skip)
        self.assertEqual(why["std/x/old"], "unsupported: c++23")
        self.assertEqual(why["std/x/xfail"], "expected to fail: clang-21")
        self.assertEqual(why["std/x/locale"], "requires locale.fr_FR.UTF-8")
        self.assertEqual(why["std/x/files"], "reads files beside it")
        self.assertTrue(why["std/x/subst"].startswith("a flag substitution not served"))
        self.assertNotIn("std/x/only", why)

    def test_a_gcc_only_flag_never_reaches_clang(self):
        # The directives of list.modifiers/insert_range.pass.cpp, libc++ 21.1.8.
        source = ("// ADDITIONAL_COMPILE_FLAGS(has-fconstexpr-steps): -fconstexpr-steps=20000000\n"
                  "// ADDITIONAL_COMPILE_FLAGS(has-fconstexpr-ops-limit): -fconstexpr-ops-limit=80000000\n"
                  "// UNSUPPORTED: c++03, c++11, c++14, c++17, c++20\n")
        self.assertNotIn("has-fconstexpr-ops-limit", select.FEATURES)
        self.assertEqual(select.decide(source, "libcxx"), ("run", ("none", ["-fconstexpr-steps=20000000"])))

    def test_operator_tests_keep_distinct_link_symbols(self):
        with tempfile.TemporaryDirectory() as work:
            source = Path(work) / "test/std/time/time.duration/time.duration.arithmetic"
            source.mkdir(parents=True)
            for name in ("op_+", "op_-", "op_+=", "op_-=", "op_++", "op_--"):
                (source / f"{name}.pass.cpp").write_text("int main(int, char**) {}\n")
            selected, skipped = select.choose(work)
            self.assertEqual(select.choose(work), (selected, skipped))
            self.assertEqual(len(selected), 6)
            self.assertEqual(len({entry[1] for entry in selected}), 6)
            for _, ident, *_ in selected:
                self.assertRegex(ident, r"^t_[a-z0-9_]+$")
                self.assertLessEqual(len(ident), 115)


if __name__ == "__main__":
    unittest.main()
