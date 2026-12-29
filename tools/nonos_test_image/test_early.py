# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The refusals of the seal known before the build (early.py): a name with
no budget, a pack or a laid tree past its budget; and the image of each set
of the checkout judged with none."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent))

import nonos_test_image as ti  # noqa: E402
from nonos_test_image import early, sizes  # noqa: E402
from nonos_test_image.rows import load  # noqa: E402

TABLE = {"java-test": 24 << 20, "r-test": 32 << 20, "linux": 640 << 20}
PACKS = ["/toolchains/java-test/java-test.pack", "/toolchains/r-test/r-test.pack"]
PINNED = [(18376218, PACKS[0]), (28315687, PACKS[1])]


def tree(root):
    return early.budgets((Path(root) / early.BUDGET_RS).read_text()), \
        json.loads((Path(root) / sizes.STORE_JSON).read_text()), (Path(root) / early.IMAGE_NIX).read_text()


class Tree(unittest.TestCase):
    def test_the_tables_of_the_checkout_read(self):
        table, store, nix = tree(ROOT)
        for name in ("java-test", "r-test", "linux"):
            self.assertIn(name, table)
        self.assertEqual(early.test_groups(nix), ["java", "r"])
        self.assertEqual(early.region_of(store, nix, ["--with-feature", "nonos-capsule-r-test"]), [PACKS[1]])
        self.assertEqual(early.region_of(store, nix, []), [])

    def test_the_image_of_each_set_is_refused_nothing(self):
        table, store, nix = tree(ROOT)
        rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        pinned = sizes.read((ROOT / sizes.SIZES).read_text())[0]
        for which in ti.SETS:
            args = ti.build_args(ti.pick(ROOT, rows, which))
            with self.subTest(set=which):
                self.assertEqual(early.before(early.region_of(store, nix, args), pinned, args, table), [])


class Before(unittest.TestCase):
    def test_packs_beside_a_toolchain_within_their_budgets_are_refused_nothing(self):
        self.assertEqual(early.before(PACKS, PINNED, ["--toolchain", "linux=t"], TABLE), [])

    def test_a_name_with_no_budget_is_refused(self):
        said = early.before([], [], ["--toolchain", "cobol=t"], TABLE)
        self.assertEqual(said, [f"cobol has no budget in {early.BUDGET_RS}, and the seal packs no bundle without one"])
        said = early.before(["/toolchains/x-test/x.pack"], [], [], TABLE)
        self.assertIn("x-test has no budget", said[0])

    def test_a_pinned_pack_past_its_budget_is_refused(self):
        said = early.before(PACKS[:1], [((24 << 20) + 1, PACKS[0])], [], TABLE)
        self.assertEqual(said, [f"the pack of java-test is {(24 << 20) + 1} bytes, past its budget of {24 << 20} "
                                f"in {early.BUDGET_RS}"])
        self.assertEqual(early.before(PACKS[:1], [(24 << 20, PACKS[0])], [], TABLE), [])

    def test_the_toolchains_given_are_read_with_their_parts(self):
        self.assertEqual(early.given(["--tide", "--toolchain", "go=a/b,go-std", "--toolchain", "linux=c"]),
                         [("go", "a/b"), ("linux", "c")])


class Laid(unittest.TestCase):
    def test_a_laid_tree_past_its_budget_or_not_there_is_refused(self):
        root = Path(tempfile.mkdtemp())
        (root / "t").mkdir()
        (root / "t/a").write_bytes(b"x" * 10)
        self.assertEqual(early.laid(root, ["--toolchain", "linux=t"], {"linux": 10}), [])
        said = early.laid(root, ["--toolchain", "linux=t"], {"linux": 9})
        self.assertEqual(said, [f"the tree of linux, t, holds 10 bytes, past its budget of 9 in {early.BUDGET_RS}"])
        self.assertEqual(early.laid(root, ["--toolchain", "linux=u"], {"linux": 9}),
                         ["the tree of linux, u, is not there to pack"])


class Budgets(unittest.TestCase):
    def test_a_budget_table_reads_and_a_file_without_one_is_refused(self):
        self.assertEqual(early.budgets('pub const BUDGETS: [(&str, u64); 2] = [\n    ("go", 512 * MIB),\n'
                                       '    ("r-test", 32 * MIB),\n];'), {"go": 512 << 20, "r-test": 32 << 20})
        with self.assertRaises(ValueError):
            early.budgets("const X: u64 = 1;")


if __name__ == "__main__":
    unittest.main()
