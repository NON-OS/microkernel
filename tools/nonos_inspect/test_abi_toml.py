# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The reader of the two abi tables: it gives what tomllib gives for the
files of the tree, where this Python has it, and names the line it refuses."""

import unittest
from pathlib import Path

from nonos_inspect import abi_toml

try:
    import tomllib
except ImportError:
    tomllib = None

ROOT = Path(__file__).resolve().parents[2]


class AbiToml(unittest.TestCase):
    def test_the_files_of_the_tree_hold_their_tables(self):
        calls, caps = abi_toml.read(ROOT, "syscalls.toml"), abi_toml.read(ROOT, "caps.toml")
        self.assertEqual(calls["errors"]["EPERM"], -1)
        self.assertEqual(caps["bits"]["NETWORK"], 4)
        self.assertGreater(len(calls["desc"]), 200)
        self.assertTrue(all(isinstance(d["nr"], int) and isinstance(d["args"], list) for d in calls["desc"].values()))

    @unittest.skipIf(tomllib is None, "this Python has no tomllib to compare with")
    def test_it_reads_what_tomllib_reads(self):
        for name in ("syscalls.toml", "caps.toml"):
            text = (ROOT / "abi" / name).read_text(encoding="utf-8")
            self.assertEqual(abi_toml.loads(text), tomllib.loads(text), name)

    def test_each_kind_of_value_is_read(self):
        text = ('a = 1\n[t]  # a table\nh = 0x1_0\nn = -7\ns = "a#b"  # not in it\nb = true\nf = false\n'
                '[t.sub]\nl = ["x", # one\n  "y",\n]\ni = [{ name = "p", k = 2 }, {}]\ne = []\n')
        self.assertEqual(abi_toml.loads(text), {"a": 1, "t": {
            "h": 16, "n": -7, "s": "a#b", "b": True, "f": False,
            "sub": {"l": ["x", "y"], "i": [{"name": "p", "k": 2}, {}], "e": []}}})

    def test_what_it_cannot_read_is_refused_by_its_line(self):
        for bad in ("x = 1.5", "x = 1 2", "x = 1 y = 2", "x = 'one'", "x = [1 2]", "x = [1", "x = {a = 1, a = 2}", "a = 2", "[[t]]", "x",
                    'x = "a\\n"', "x = truely", "x ="):
            with self.assertRaisesRegex(abi_toml.AbiTomlError, r"^abi/f\.toml:\d: cannot read", msg=bad):
                abi_toml.loads("a = 1\n" + bad + "\n", "abi/f.toml")


if __name__ == "__main__":
    unittest.main()
