# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""SC-4 passes only when a second machine's manifest of this commit names
the same configuration and the same files with the same sha256 as the tree
the image was built from; the store paths of each host may differ."""

import copy
import json
import os
import random
import string
import sys
import tempfile
import unittest
from types import SimpleNamespace

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "nonos-ci"))
sys.path.insert(0, os.path.join(ROOT, "tools"))

from release_procedure import checks_rebuilt, plan  # noqa: E402
from release_procedure.checks_rebuilt import RebuiltError, differences, manifest_of, of_commit  # noqa: E402
from release_procedure.shell import Ctx  # noqa: E402
from release_procedure.step import BLOCKED, CHECK, FAILED, PASSED  # noqa: E402
from nonos_sbom.test_image import lay  # noqa: E402

COMMIT = "abcdef1" + "0" * 33


def cfg(**over):
    c = {"name": "city", "profile": "city", "commit": COMMIT[:7], "enabled": ["nonos-smp"]}
    c.update(over)
    return c


class Step(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.tree = os.path.join(self.tmp.name, "tree")
        os.mkdir(self.tree)
        self.m = lay(self.tree, {"kernel/nonos-kernel": b"elf", "capsules/vfs/vfs": b"cap"}, cfg=cfg())
        self.out = os.path.join(self.tmp.name, "run")
        os.mkdir(self.out)

    def tearDown(self):
        self.tmp.cleanup()

    def rebuild(self, m):
        path = os.path.join(self.tmp.name, "rebuilt.json")
        with open(path, "w") as f:
            json.dump(m, f)
        return path

    def result(self, rebuilt, artifacts=True, commit=COMMIT, rebuilder="second-host", live=False):
        opts = SimpleNamespace(rebuilt=rebuilt, artifacts=self.tree if artifacts else None, rebuilder=rebuilder,
                               live=live)
        return checks_rebuilt.rebuilt(Ctx(ROOT, self.out, opts, commit))

    def test_the_same_tree_from_a_second_machine_passes(self):
        other = dict(copy.deepcopy(self.m), host={"toolchain_paths": {"rust": "/nix/store/other"}})
        r = self.result(self.rebuild(other))
        self.assertEqual(r.verdict, PASSED, r.lines)
        self.assertIn("the rebuild by second-host names the same", r.lines[0])
        self.assertIn("taken as given: that second-host built it", r.lines[1])

    def test_this_builds_own_manifest_is_no_rebuild(self):
        mine = os.path.join(self.tree, "nonos-build.json")
        r = self.result(mine)
        self.assertEqual(r.verdict, FAILED)
        self.assertIn("this build's own manifest", r.lines[0])
        link = os.path.join(self.tmp.name, "link.json")
        os.symlink(mine, link)
        self.assertEqual(self.result(link).verdict, FAILED)

    def test_without_the_name_of_the_rebuilder_or_a_commit_the_row_is_blocked(self):
        self.assertEqual(self.result(self.rebuild(self.m), rebuilder=None).verdict, BLOCKED)
        self.assertEqual(self.result(self.rebuild(self.m), rebuilder="").verdict, BLOCKED)
        self.assertEqual(self.result(self.rebuild(self.m), commit="").verdict, BLOCKED)

    def test_a_live_run_needs_a_release_tree_with_kernel_and_loader_built(self):
        r = self.result(self.rebuild(self.m), live=True)
        self.assertEqual(r.verdict, FAILED)
        self.assertIn("config.kernel is not built", r.lines[0])
        built = cfg(kernel="built", bootloader="built", release=True)
        m = lay(self.tree, {"kernel/nonos-kernel": b"elf", "capsules/vfs/vfs": b"cap"}, cfg=built)
        self.assertEqual(self.result(self.rebuild(m), live=True).verdict, PASSED)
        m = lay(self.tree, {"kernel/nonos-kernel": b"elf", "capsules/vfs/vfs": b"cap"}, cfg=dict(built, release=False))
        self.assertEqual(self.result(self.rebuild(m), live=True).verdict, FAILED)

    def test_empty_failed_and_dead_rebuilds_pass_nothing(self):
        for text in ("", "{}", json.dumps({"format": "nonos-build/1", "config": {}, "artifacts": {}})):
            path = os.path.join(self.tmp.name, "r.json")
            with open(path, "w") as f:
                f.write(text)
            self.assertEqual(self.result(path).verdict, FAILED, text)
        failed = copy.deepcopy(self.m)
        failed["artifacts"] = {k: "0" * 64 for k in failed["artifacts"]}
        self.assertEqual(self.result(self.rebuild(failed)).verdict, FAILED)
        self.assertEqual(self.result(os.path.join(self.tmp.name, "no-such.json")).verdict, FAILED)

    def test_a_file_of_other_bytes_fails_and_is_named(self):
        other = copy.deepcopy(self.m)
        other["artifacts"]["kernel/nonos-kernel"] = "0" * 64
        r = self.result(self.rebuild(other))
        self.assertEqual(r.verdict, FAILED)
        self.assertEqual(r.lines, ["kernel/nonos-kernel: sha256 differs"])

    def test_another_configuration_fails(self):
        other = copy.deepcopy(self.m)
        other["config"]["enabled"] = []
        r = self.result(self.rebuild(other))
        self.assertEqual((r.verdict, r.lines), (FAILED, ["config differs at enabled"]))

    def test_without_a_rebuild_or_a_tree_the_row_is_blocked(self):
        self.assertEqual(self.result(None).verdict, BLOCKED)
        self.assertEqual(self.result(self.rebuild(self.m), artifacts=False).verdict, BLOCKED)

    def test_a_tree_that_differs_from_its_own_manifest_fails(self):
        with open(os.path.join(self.tree, "capsules/vfs/vfs"), "ab") as f:
            f.write(b"x")
        r = self.result(self.rebuild(self.m))
        self.assertEqual(r.verdict, FAILED)
        self.assertIn("capsules/vfs/vfs", r.lines[0])

    def test_a_rebuild_of_another_commit_fails(self):
        r = self.result(self.rebuild(self.m), commit="1234567" + "0" * 33)
        self.assertEqual(r.verdict, FAILED)
        self.assertIn("this build is of commit", r.lines[0])

    def test_a_missing_or_broken_rebuild_fails(self):
        self.assertEqual(self.result(os.path.join(self.tmp.name, "gone.json")).verdict, FAILED)
        path = os.path.join(self.tmp.name, "broken.json")
        with open(path, "w") as f:
            f.write("{")
        r = self.result(path)
        self.assertEqual(r.verdict, FAILED)
        self.assertIn("the rebuild: not JSON", r.lines[0])

    def test_the_step_serves_sc4_after_the_seal(self):
        ids = plan.ids()
        step = plan.STEPS[ids.index("rebuilt")]
        self.assertEqual((step.rows, step.kind), ("SC-4", CHECK))
        self.assertLess(ids.index("seal"), ids.index("rebuilt"))


def manifest(arts, **over):
    return {"format": "nonos-build/1", "config": cfg(**over), "artifacts": arts}


class Rules(unittest.TestCase):
    def test_a_commit_is_a_clean_short_form_of_head(self):
        self.assertTrue(of_commit(manifest({"a": "b"}), COMMIT))
        self.assertTrue(of_commit(manifest({"a": "b"}, commit=COMMIT), COMMIT))
        self.assertFalse(of_commit(manifest({"a": "b"}, commit=COMMIT[:7] + "-dirty"), COMMIT))
        self.assertFalse(of_commit(manifest({"a": "b"}, commit=COMMIT[:6]), COMMIT))
        self.assertFalse(of_commit(manifest({"a": "b"}, commit="unknown"), COMMIT))
        self.assertFalse(of_commit(manifest({"a": "b"}, commit=None), COMMIT))

    def test_files_on_one_side_only_are_named(self):
        a, b = manifest({"x": "1", "y": "2"}), manifest({"x": "1", "z": "3"})
        self.assertEqual(differences(a, b), ["y: only in this build", "z: only in the rebuild"])

    def test_many_differing_files_are_counted(self):
        a = manifest({str(i): "a" for i in range(9)})
        b = manifest({str(i): "b" for i in range(9)})
        lines = differences(a, b)
        self.assertEqual(len(lines), checks_rebuilt.SHOWN + 1)
        self.assertEqual(lines[-1], f"and {9 - checks_rebuilt.SHOWN} more files differ")

    def test_manifests_it_refuses(self):
        for text, said in (("[]", "not a nonos-build/1"), ('{"format": "x"}', "not a nonos-build/1"),
                           ('{"format": "nonos-build/1", "artifacts": {"a": "b"}}', "no config"),
                           ('{"format": "nonos-build/1", "config": {}, "artifacts": {}}', "no artifacts"),
                           ('{"format": "nonos-build/1", "config": {}, "artifacts": {"a": 1}}', "no artifacts")):
            with self.assertRaisesRegex(RebuiltError, said):
                manifest_of(text, "m")

    def test_random_pairs_agree_exactly_when_equal(self):
        rnd = random.Random(44)
        for _ in range(500):
            names = ["".join(rnd.choice(string.ascii_lowercase) for _ in range(3)) for _ in range(rnd.randrange(1, 8))]
            a = manifest({n: rnd.choice("01") * 64 for n in names})
            b = copy.deepcopy(a)
            if rnd.random() < .5:
                k = rnd.choice(list(b["artifacts"]))
                if rnd.random() < .5:
                    del b["artifacts"][k]
                else:
                    b["artifacts"][k] = "f" * 64
            if rnd.random() < .2:
                b["config"]["profile"] = "server"
            agree = a["config"] == b["config"] and a["artifacts"] == b["artifacts"]
            self.assertEqual(differences(a, b) == [], agree)
            self.assertEqual(differences(b, a) == [], agree)

    def test_fuzzed_text_reads_or_is_refused(self):
        rnd = random.Random(7)
        good = json.dumps(manifest({"kernel/k": "a" * 64}))
        for _ in range(3000):
            t = list(good)
            for _ in range(rnd.randrange(1, 6)):
                i = rnd.randrange(len(t))
                t[i] = rnd.choice('{}[]":,0a\\ ')
            try:
                m = manifest_of("".join(t), "m")
            except RebuiltError:
                continue
            differences(m, m)


if __name__ == "__main__":
    unittest.main()
