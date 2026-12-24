# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""SC-3 passes only with the bill of the image in the bundle: written from
the artifact tree the image was built from, naming the image and the media
beside it, and refused for a tree that differs from its manifest."""

import json
import os
import sys
import tempfile
import unittest
from types import SimpleNamespace

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(ROOT, "nonos-ci"))
sys.path.insert(0, os.path.join(ROOT, "tools"))

from release_procedure import checks_image, plan  # noqa: E402
from release_procedure.shell import Ctx  # noqa: E402
from release_procedure.step import BLOCKED, CHECK, FAILED, PASSED  # noqa: E402
from nonos_sbom.test_image import COMMIT, PIN, lay, sha  # noqa: E402


class ImageBill(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        d = self.tmp.name
        self.tree = os.path.join(d, "tree")
        os.mkdir(self.tree)
        lay(self.tree, {"kernel/nonos-kernel": b"elf"})
        self.media = os.path.join(d, "media")
        os.mkdir(self.media)
        for n in checks_image.SUMMED:
            with open(os.path.join(self.media, n), "wb") as f:
                f.write(n.encode())
        self.out = os.path.join(d, "run")
        os.mkdir(self.out)
        # A checkout whose firmware.json is the one the tree was laid from.
        self.root = os.path.join(d, "checkout")
        os.makedirs(os.path.join(self.root, "tools", "nix"))
        os.symlink(os.path.join(ROOT, "tools", "nonos_sbom"), os.path.join(self.root, "tools", "nonos_sbom"))
        with open(os.path.join(self.root, "tools", "nix", "firmware.json"), "w") as f:
            json.dump(PIN, f)

    def tearDown(self):
        self.tmp.cleanup()

    def result(self, artifacts, commit=COMMIT, live=False):
        opts = SimpleNamespace(image=os.path.join(self.media, "nonos.img"), artifacts=artifacts, live=live)
        return checks_image.sbom(Ctx(self.root, self.out, opts, commit))

    def bill(self):
        with open(os.path.join(self.out, "bundle", checks_image.IMAGE_BOM)) as f:
            return json.load(f)

    def test_the_bill_of_the_image_goes_into_the_bundle(self):
        self.assertEqual(self.result(self.tree).verdict, PASSED)
        bom = self.bill()
        self.assertEqual(bom["metadata"]["component"]["hashes"][0]["content"], sha(b"nonos.img"))
        files = {c["name"]: c["hashes"][0]["content"] for c in bom["components"] if c["type"] == "file"}
        self.assertEqual(files["nonos.iso"], sha(b"nonos.iso"))
        self.assertEqual(files["kernel/nonos-kernel"], sha(b"elf"))

    def test_without_the_tree_the_row_is_blocked(self):
        self.assertEqual(self.result(None).verdict, BLOCKED)
        self.assertFalse(os.path.exists(os.path.join(self.out, "bundle", checks_image.IMAGE_BOM)))

    def test_the_bill_of_an_earlier_run_is_removed_before_the_step(self):
        self.assertEqual(self.result(self.tree).verdict, PASSED)
        bill = os.path.join(self.out, "bundle", checks_image.IMAGE_BOM)
        self.assertTrue(os.path.isfile(bill))
        self.assertEqual(self.result(None).verdict, BLOCKED)
        self.assertFalse(os.path.exists(bill), "a blocked step leaves no bill behind")
        self.assertEqual(self.result(self.tree).verdict, PASSED)
        self.assertEqual(self.result(self.tree, commit="d" * 40).verdict, FAILED)
        self.assertFalse(os.path.exists(bill), "a failed step leaves no bill behind")

    def test_the_tree_is_tied_to_the_commit_of_the_run(self):
        r = self.result(self.tree, commit="d" * 40)
        self.assertEqual(r.verdict, FAILED)
        self.assertTrue(any("of commit" in l for l in r.lines), r.lines)
        self.assertEqual(self.result(self.tree, commit="").verdict, BLOCKED)

    def test_a_live_run_needs_a_release_tree_with_kernel_and_loader_built(self):
        r = self.result(self.tree, live=True)
        self.assertEqual(r.verdict, FAILED)
        self.assertTrue(any("config.bootloader is not built" in l for l in r.lines), r.lines)
        lay(self.tree, {"kernel/nonos-kernel": b"elf"},
            cfg={"name": "city", "profile": "city", "commit": COMMIT, "release": True, "kernel": "built",
                 "bootloader": "built", "enabled": []})
        self.assertEqual(self.result(self.tree, live=True).verdict, PASSED)

    def test_a_dry_run_writes_no_bill_for_a_tree_without_its_kernel(self):
        lay(self.tree, {"kernel/nonos-kernel": None, "kernel/README": b"not built"},
            cfg={"name": "city", "profile": "city", "commit": COMMIT, "release": False,
                 "kernel": "not built: the kernel embeds every capsule", "enabled": []})
        r = self.result(self.tree)
        self.assertEqual(r.verdict, FAILED)
        self.assertTrue(any("the tree holds no kernel" in l for l in r.lines), r.lines)
        self.assertFalse(os.path.exists(os.path.join(self.out, "bundle", checks_image.IMAGE_BOM)))

    def test_empty_failed_and_dead_trees_pass_no_bill(self):
        empty = os.path.join(self.tmp.name, "empty")
        os.mkdir(empty)
        self.assertEqual(self.result(empty).verdict, FAILED)
        self.assertEqual(self.result(os.path.join(self.tmp.name, "gone")).verdict, FAILED)
        with open(os.path.join(self.tree, "kernel/nonos-kernel"), "wb") as f:
            f.write(b"")
        self.assertEqual(self.result(self.tree).verdict, FAILED)

    def test_a_tree_that_differs_from_its_manifest_fails(self):
        with open(os.path.join(self.tree, "kernel/nonos-kernel"), "ab") as f:
            f.write(b"x")
        r = self.result(self.tree)
        self.assertEqual(r.verdict, FAILED)
        self.assertTrue(any("kernel/nonos-kernel" in l for l in r.lines))

    def test_the_step_follows_the_sums_and_serves_sc3(self):
        ids = plan.ids()
        step = plan.STEPS[ids.index("sbom")]
        self.assertEqual((step.rows, step.kind), ("SC-3", CHECK))
        self.assertLess(ids.index("seal"), ids.index("sbom"))
        self.assertLess(ids.index("sbom"), ids.index("bundle"))


if __name__ == "__main__":
    unittest.main()
