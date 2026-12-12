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
"""spec.py: the test blocks ocaml-test runs and the flags they give, and
the ones it refuses, each with the item that refuses it."""

import unittest

from nonos_ocaml import spec


def flags(body):
    return spec.spec(f"(* TEST{body}*)\nlet () = ()\n")


def refused(body):
    try:
        flags(body)
    except spec.Refused as e:
        return str(e)
    return None


class Spec(unittest.TestCase):
    def test_an_empty_block_or_native_alone_runs_with_no_flag(self):
        self.assertEqual(flags(" "), [])
        self.assertEqual(flags("\n native;\n"), [])
        self.assertEqual(flags("\n include systhreads;\n hassysthreads;\n { bytecode; }{ native; }\n"), [])
        self.assertEqual(flags(" include testing; "), [])

    def test_flags_are_kept_and_a_setting_replaces_its_own_variable(self):
        self.assertEqual(flags(' flags = "-w +A -unsafe"; '), ["-w", "+A", "-unsafe"])
        self.assertEqual(flags(' flags = "-g"; flags += " -rectypes "; '), ["-g", "-rectypes"])
        self.assertEqual(flags(' flags = "-g"; flags = "-principal"; '), ["-principal"])
        self.assertEqual(flags(' flags = "-g"; ocamlopt_flags = "-unsafe"; '), ["-g", "-unsafe"])

    def test_flambda_flags_are_dropped(self):
        self.assertEqual(flags(' ocamlopt_flags += " -O3 "; '), [])
        self.assertEqual(flags(' flags = "-O2 -inline 100"; '), ["-inline", "100"])

    def test_comments_inside_the_block_are_left_out(self):
        self.assertEqual(flags(" (* a note (* nested *) *) native; "), [])

    def test_what_asks_for_more_than_a_run_is_refused(self):
        self.assertEqual(refused(" expect; "), "`expect`")
        self.assertEqual(refused(' modules = "stubs.c"; '), '`modules = "stubs.c"`')
        self.assertEqual(refused(" include unix; "), "`include unix`")
        self.assertEqual(refused(" bytecode; "), "bytecode alone")
        self.assertEqual(refused(' flags = "-I lib"; '), "the flag -I")
        self.assertEqual(refused(' flags = "-w"; '), "the flag -w with no value")
        self.assertEqual(refused(" multicore; "), "`multicore`")

    def test_a_file_with_no_whole_block_is_refused(self):
        with self.assertRaisesRegex(spec.Refused, "no test block"):
            spec.spec("let () = ()\n")
        with self.assertRaisesRegex(spec.Refused, "no end"):
            spec.spec("(* TEST native; \nlet () = ()\n")


if __name__ == "__main__":
    unittest.main()
