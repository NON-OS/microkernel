# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The licence column of tools/nix/sources.txt (source_licences.py, spdx.py):
each SPDX id is read in the fetched source, "-or-later" from the notice
that says so and "-only" from the full text alone; a blank column, a wrong
id, a missing evidence file and a NOASSERTION over a licence file fail.
Given the fetched sources in NONOS_SOURCE_CACHE (and the git pins in
NONOS_SOURCE_GIT), every line of the tree is checked; given the store paths of
tools/nix/toolchain-sources.nix in NONOS_TOOLCHAIN, so is toolchain.txt."""

import io
import json
import os
import tarfile
import tempfile
import unittest

from nonos_sbom import source_licences as sl
from nonos_sbom import spdx

MIT = ("Permission is hereby granted, free of charge, to any person obtaining a copy of this software, "
       "to deal in the Software without restriction. The above copyright notice and this permission notice "
       "shall be included in all copies or substantial portions of the Software.")
ZLIB = ("This software is provided 'as-is', without any express or implied warranty. "
        "3. Altered source versions must be plainly marked as such.")
GPL2 = ("GNU GENERAL PUBLIC LICENSE\nVersion 2, June 1991\nThe licenses for most software are designed to take "
        "away your freedom to share and change it.\nHow to apply: either version 2 of the License, or (at your "
        "option) any later version.")
LATER = (" * This program is free software; you can redistribute it and/or modify it under the terms of the\n"
         " * GNU General Public License as published by the Free Software Foundation; either version 2 of the\n"
         " * License, or (at your option) any later version.\n")


def tarball(d, name, files):
    path = os.path.join(d, name)
    with tarfile.open(path, "w:gz") as t:
        for rel, text in files.items():
            data = text.encode()
            info = tarfile.TarInfo(f"top-1.0/{rel}")
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))
    return path


class Rules(unittest.TestCase):
    def test_each_text_is_its_licence_alone(self):
        self.assertEqual(spdx.ids(MIT), {"MIT"})
        self.assertEqual(spdx.ids(ZLIB), {"Zlib"})
        self.assertEqual(spdx.ids(GPL2), {"GPL-2.0"})
        self.assertEqual(spdx.ids("Some licence of its own."), set())

    def test_the_bundled_licences_of_the_binary_toolchains(self):
        curl = ("COPYRIGHT AND PERMISSION NOTICE\nPermission to use, copy, modify, and distribute this software "
                "for any purpose with or without fee is hereby granted, provided that the above copyright notice "
                "and this permission notice appear in all copies.")
        self.assertIn("curl", spdx.ids(curl))
        self.assertIn("ZPL-2.1", spdx.ids("Zope Public License (ZPL) Version 2.1\nA copyright notice accompanies this license."))
        self.assertIn("LLVM-exception", spdx.ids("---- LLVM Exceptions to the Apache 2.0 License ----"))
        self.assertNotIn("curl", spdx.ids(MIT))
        unicode = ("UNICODE LICENSE V3\nPermission is hereby granted, free of charge, to any person obtaining a "
                   "copy of data files and any associated documentation")
        self.assertEqual(spdx.ids(unicode), {"Unicode-3.0"})

    def test_a_notice_names_or_later_and_a_full_text_does_not(self):
        self.assertEqual(spdx.ids(LATER), {"GPL-2.0-or-later"})
        self.assertNotIn("GPL-2.0-or-later", spdx.ids(GPL2))

    def test_an_spdx_tag_names_its_ids(self):
        self.assertEqual(spdx.ids("// SPDX-License-Identifier: MIT OR Apache-2.0\n"), {"MIT", "Apache-2.0"})


class Column(unittest.TestCase):
    def test_the_column_is_the_rest_of_the_line(self):
        text = "a https://x/a-1.tar.gz 00 BSD-3-Clause OR GPL-2.0-only\nb https://x/b.tar.gz 11\n# c\n"
        self.assertEqual(sl.pins(text), [("a", "https://x/a-1.tar.gz", "BSD-3-Clause OR GPL-2.0-only"),
                                         ("b", "https://x/b.tar.gz", "")])
        self.assertEqual(sl.column("MIT AND BSD-3-Clause:LICENSE,utf8/LICENSE"),
                         (["MIT", "BSD-3-Clause"], ["LICENSE", "utf8/LICENSE"]))


    def test_every_line_of_the_tree_names_a_licence(self):
        with open(sl.SOURCES) as f:
            lines = sl.pins(f.read())
        self.assertTrue(lines)
        for name, _, value in lines:
            ids, _ = sl.column(value)
            self.assertTrue(ids, f"{name} has no licence column")


class Columns(unittest.TestCase):
    TOOLS = "rust NOASSERTION:x\ncmake BSD-3-Clause\nclang Apache-2.0 WITH LLVM-exception\npython PSF-2.0\nnixpkgs MIT\n"

    def test_the_tree_has_every_column(self):
        self.assertEqual(sl.columns(), [])

    def test_a_new_source_with_no_column_fails(self):
        bad = sl.columns("a https://x/a.tar.gz 00 MIT\nb https://x/b.tar.gz 11\n", self.TOOLS, {"nixpkgs"})
        self.assertEqual(bad, ["b: no licence column"])

    def test_a_term_that_is_no_spdx_id_fails(self):
        bad = sl.columns("a https://x/a.tar.gz 00 MIT/Apache-2.0\n", self.TOOLS, {"nixpkgs"})
        self.assertEqual(bad, ["a: MIT/Apache-2.0 is no SPDX id"])

    def test_a_tool_or_input_with_no_line_fails(self):
        bad = sl.columns("", self.TOOLS.replace("python PSF-2.0\n", ""), {"nixpkgs", "starks"})
        self.assertEqual(bad, ["python: no line in toolchain.txt", "starks: no line in toolchain.txt"])


class Check(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        tarball(self.d, "mit-1.0.tar.gz", {"LICENSE": MIT, "src/a.c": "int a;"})
        tarball(self.d, "zlib-1.0.tar.gz", {"LICENSE": ZLIB})
        tarball(self.d, "gpl-1.0.tar.gz", {"COPYING": GPL2, "src/main.c": LATER})
        tarball(self.d, "none-1.0.tar.gz", {"README": "no terms here"})

    def run_check(self, lines):
        return sl.check(self.d, text="".join(f"{l}\n" for l in lines))

    def test_the_right_columns_pass(self):
        bad, none, absent = self.run_check([
            "m https://x/mit-1.0.tar.gz 0 MIT", "z https://x/zlib-1.0.tar.gz 0 Zlib",
            "g https://x/gpl-1.0.tar.gz 0 GPL-2.0-or-later:src/main.c", "o https://x/gpl-1.0.tar.gz 0 GPL-2.0-only",
            "n https://x/none-1.0.tar.gz 0 NOASSERTION", "a https://x/absent.tar.gz 0 MIT"])
        self.assertEqual((bad, none, absent), ([], ["n"], ["a"]))

    def test_a_wrong_or_blank_column_fails(self):
        bad, _, _ = self.run_check(["z https://x/zlib-1.0.tar.gz 0 MIT", "b https://x/mit-1.0.tar.gz 0"])
        self.assertEqual(len(bad), 2)
        self.assertIn("z: MIT is in no licence text", bad[0])
        self.assertIn("b: no licence column", bad[1])

    def test_or_later_needs_its_notice_and_only_needs_none(self):
        bad, _, _ = self.run_check(["g https://x/gpl-1.0.tar.gz 0 GPL-2.0-or-later",
                                    "o https://x/gpl-1.0.tar.gz 0 GPL-2.0-only:src/main.c,COPYING"])
        self.assertEqual(len(bad), 2, bad)

    def test_a_missing_evidence_file_and_a_false_noassertion_fail(self):
        bad, _, _ = self.run_check(["m https://x/mit-1.0.tar.gz 0 MIT:doc/LICENSE",
                                    "n https://x/mit-1.0.tar.gz 0 NOASSERTION"])
        self.assertIn("m: no doc/LICENSE in it", bad[0])
        self.assertIn("n: NOASSERTION, but", bad[1])


class Toolchain(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.mit = tarball(self.d, "mit-1.0.tar.gz", {"LICENSE": MIT})
        self.summary = tarball(self.d, "sum-1.0.tar.gz", {"COPYRIGHT": MIT + "\n" + ZLIB})

    def test_the_right_lines_pass_and_a_named_noassertion_is_named(self):
        bad, none = sl.check_toolchain({"a": self.mit, "r": self.summary}, "# x\na  MIT\nr  NOASSERTION:COPYRIGHT\n")
        self.assertEqual((bad, none), ([], ["r"]))

    def test_a_wrong_line_a_bare_noassertion_and_a_gap_fail(self):
        bad, _ = sl.check_toolchain({"a": self.mit, "r": self.summary, "x": self.mit},
                                    "a  Zlib\nr  NOASSERTION\nn  MIT\n")
        self.assertEqual(len(bad), 4, bad)
        self.assertIn("n: no source given", bad[0])
        self.assertIn("x: no line in toolchain.txt", bad[1])

    def test_a_source_not_in_the_store_is_named(self):
        bad, _ = sl.check_toolchain({"a": os.path.join(self.d, "gone.tar.gz")}, "a  MIT\n")
        self.assertEqual(len(bad), 1)
        self.assertIn("is not here", bad[0])

    def test_every_tool_and_input_has_a_line(self):
        with open(sl.TOOLCHAIN) as f:
            lines = dict(sl.tools(f.read()))
        with open(os.path.join(sl.ROOT, "flake.lock")) as f:
            inputs = {n for n, v in json.load(f)["nodes"].items() if "locked" in v}
        self.assertEqual(set(lines), {"rust", "cmake", "clang", "python"} | inputs)
        for name, value in lines.items():
            self.assertTrue(sl.column(value)[0], f"{name} has no licence")


@unittest.skipUnless(os.environ.get("NONOS_SOURCE_CACHE"), "NONOS_SOURCE_CACHE names no fetched sources")
class Tree(unittest.TestCase):
    def test_every_source_holds_the_licence_its_line_names(self):
        bad, _, _ = sl.check(os.environ["NONOS_SOURCE_CACHE"], os.environ.get("NONOS_SOURCE_GIT"))
        self.assertEqual(bad, [])


@unittest.skipUnless(os.environ.get("NONOS_TOOLCHAIN"), "NONOS_TOOLCHAIN names no store paths (toolchain-sources.nix)")
class ToolchainTree(unittest.TestCase):
    def test_every_tool_holds_the_licence_its_line_names(self):
        bad, _ = sl.check_toolchain(dict(w.split("=", 1) for w in os.environ["NONOS_TOOLCHAIN"].split()))
        self.assertEqual(bad, [])


if __name__ == "__main__":
    unittest.main()
