# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The bill of one image names that image by its digest and every file of
its artifact tree by sha256, and is never written for a tree that differs
from its manifest. Each test lays out a tree the way artifacts.nix does."""

import copy
import hashlib
import io
import json
import os
import random
import string
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

from nonos_sbom import image  # noqa: E402
from nonos_sbom.image import ImageBomError  # noqa: E402

TREE_BOM = {"bomFormat": "CycloneDX", "specVersion": "1.5", "version": 1,
            "metadata": {"component": {"type": "operating-system", "name": "nonos", "version": "0.9.4"}},
            "components": [{"type": "library", "name": "spin", "version": "0.9.8", "purl": "pkg:cargo/spin@0.9.8"}]}


def sha(b):
    return hashlib.sha256(b).hexdigest()


COMMIT = "c" * 40
# A firmware.json of two files, and the tree files the package makes of them.
PIN = {"commit": "f" * 40, "files": [{"path": "mediatek/a.bin", "sha256": sha(b"fw")},
                                     {"path": "LICENSES/LICENCE.x", "sha256": sha(b"lic")}]}
FIRMWARE = {"firmware/mediatek/a.bin": b"fw", "firmware/mediatek/LICENCE.x": b"lic"}
FW_ARTS = {r: sha(d) for r, d in FIRMWARE.items()}


def ours(bom):
    """{name: sha256} of the tree files and media the bill lists."""
    return {c["name"]: c["hashes"][0]["content"] for c in bom["components"]
            if c.get("bom-ref", "").startswith(("file:", "image:"))}


def lay(root, files, bom=TREE_BOM, cfg=None):
    """An artifact tree of FILES (path -> bytes) with its bill and manifest,
    and its kernel unless FILES maps it to None."""
    files = {r: d for r, d in {**FIRMWARE, image.KERNEL: b"kernel elf", **files}.items() if d is not None}
    files[image.TREE_BOM] = json.dumps(bom).encode()
    for rel, data in files.items():
        os.makedirs(os.path.dirname(os.path.join(root, rel)) or root, exist_ok=True)
        with open(os.path.join(root, rel), "wb") as f:
            f.write(data)
    cfg = cfg or {"name": "city", "profile": "city", "commit": "c" * 40, "release": True, "kernel": "built",
                  "enabled": ["nonos-capsule-vfs", "nonos-smp"]}
    m = {"format": image.FORMAT, "config": cfg, "artifacts": {r: sha(d) for r, d in files.items()}}
    with open(os.path.join(root, image.MANIFEST), "w") as f:
        json.dump(m, f)
    return m


class Tree(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = os.path.join(self.tmp.name, "tree")
        os.mkdir(self.root)
        self.img = os.path.join(self.tmp.name, "nonos.img")
        with open(self.img, "wb") as f:
            f.write(b"image bytes")
        self.iso = os.path.join(self.tmp.name, "nonos.iso")
        with open(self.iso, "wb") as f:
            f.write(b"iso bytes")
        self.m = lay(self.root, {"kernel/nonos-kernel": b"elf", "capsules/vfs/vfs": b"cap"})
        self.pin = os.path.join(self.tmp.name, "firmware.json")
        with open(self.pin, "w") as f:
            json.dump(PIN, f)

    def tearDown(self):
        self.tmp.cleanup()

    def build(self, images, commit=COMMIT, release=False):
        return image.build(self.root, images, commit, self.pin, release)

    def test_the_subject_is_the_image_by_its_digest(self):
        bom = self.build([self.img, self.iso])
        subject = bom["metadata"]["component"]
        self.assertEqual(subject["hashes"], [{"alg": "SHA-256", "content": sha(b"image bytes")}])
        self.assertEqual(subject["name"], "nonos-city")
        self.assertEqual(subject["version"], "0.9.4")
        props = {(p["name"], p["value"]) for p in subject["properties"]}
        self.assertIn(("nonos:file", "nonos.img"), props)
        self.assertIn(("nonos:profile", "city"), props)
        self.assertIn(("nonos:commit", "c" * 40), props)
        self.assertIn(("nonos:release", "true"), props)
        self.assertIn(("nonos:feature", "nonos-smp"), props)

    def test_every_file_of_the_tree_and_every_pinned_input_is_listed(self):
        bom = self.build([self.img, self.iso])
        files = ours(bom)
        self.assertEqual(files["kernel/nonos-kernel"], sha(b"elf"))
        self.assertEqual(files["capsules/vfs/vfs"], sha(b"cap"))
        self.assertEqual(files["nonos.iso"], sha(b"iso bytes"))
        self.assertIn(TREE_BOM["components"][0], bom["components"])
        self.assertEqual(bom["metadata"]["properties"][0]["value"], self.m["artifacts"][image.TREE_BOM])
        dep = bom["dependencies"][0]
        self.assertEqual(dep["ref"], image.SUBJECT)
        self.assertEqual(len(dep["dependsOn"]), len(self.m["artifacts"]) + 1)

    def test_the_firmware_is_listed_by_its_source_and_pinned_commit(self):
        fw = {c["name"]: c for c in self.build([self.img])["components"] if c.get("bom-ref", "").startswith("firmware:")}
        self.assertEqual(set(fw), {"mediatek/a.bin", "LICENSES/LICENCE.x"})
        a = fw["mediatek/a.bin"]
        self.assertEqual((a["type"], a["version"], a["hashes"][0]["content"]), ("firmware", "f" * 40, sha(b"fw")))
        self.assertEqual(a["externalReferences"][0]["url"], f"{image.UPSTREAM}/mediatek/a.bin?id={'f' * 40}")
        self.assertEqual(fw["LICENSES/LICENCE.x"]["type"], "file")

    def test_firmware_the_tree_holds_other_bytes_of_is_refused(self):
        with open(self.pin, "w") as f:
            json.dump(dict(PIN, files=[{"path": "mediatek/a.bin", "sha256": sha(b"other")}]), f)
        with self.assertRaisesRegex(ImageBomError, "firmware/mediatek/a.bin: not the firmware.json file"):
            self.build([self.img])
        for pin in ({}, {"commit": "f" * 39, "files": PIN["files"]}, {"commit": "f" * 40, "files": []},
                    {"commit": "f" * 40, "files": [{"path": "a"}]}):
            with open(self.pin, "w") as f:
                json.dump(pin, f)
            with self.assertRaises(ImageBomError, msg=pin):
                self.build([self.img])

    def test_the_source_of_the_firmware_is_where_the_flake_fetches_it(self):
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "nix", "firmware.nix")) as f:
            nix = f.read()
        self.assertIn(f'upstream = "{image.UPSTREAM}";', nix)

    def test_a_tree_of_another_commit_is_refused(self):
        for commit in ("d" * 40, "", "c" * 6):
            with self.assertRaisesRegex(ImageBomError, "of commit"):
                self.build([self.img], commit=commit)
        self.assertTrue(self.build([self.img], commit="c" * 40))
        lay(self.root, {"kernel/nonos-kernel": b"elf", "capsules/vfs/vfs": b"cap"},
            cfg=dict(self.m["config"], commit="c" * 12))
        self.assertTrue(self.build([self.img], commit="c" * 40), "a short form of HEAD is the same commit")

    def test_a_release_needs_its_kernel_and_loader_built(self):
        with self.assertRaisesRegex(ImageBomError, "config.bootloader is not built"):
            self.build([self.img], release=True)
        built = dict(self.m["config"], kernel="built", bootloader="built")
        lay(self.root, {"kernel/nonos-kernel": b"elf", "capsules/vfs/vfs": b"cap"}, cfg=built)
        self.assertTrue(self.build([self.img], release=True))
        for cfg, said in ((dict(built, bootloader="not built: no keys"), "config.bootloader"),
                          (dict(built, release=False), "config.release")):
            lay(self.root, {"kernel/nonos-kernel": b"elf", "capsules/vfs/vfs": b"cap"}, cfg=cfg)
            with self.assertRaisesRegex(ImageBomError, said):
                self.build([self.img], release=True)

    def test_a_link_in_the_tree_is_refused(self):
        os.symlink(os.path.join(self.root, "kernel"), os.path.join(self.root, "more"))
        with self.assertRaisesRegex(ImageBomError, "more: a link in the tree"):
            self.build([self.img])
        os.remove(os.path.join(self.root, "more"))
        os.remove(os.path.join(self.root, "capsules/vfs/vfs"))
        os.symlink(os.path.join(self.root, "kernel/nonos-kernel"), os.path.join(self.root, "capsules/vfs/vfs"))
        with self.assertRaisesRegex(ImageBomError, "capsules/vfs/vfs: a link in the tree"):
            self.build([self.img])

    def test_empty_failed_and_dead_trees_give_no_bill(self):
        empty = os.path.join(self.tmp.name, "empty")
        os.mkdir(empty)
        for root in (empty, os.path.join(self.tmp.name, "gone")):
            with self.assertRaises(ImageBomError):
                image.build(root, [self.img], COMMIT, self.pin)
        with open(os.path.join(self.root, "kernel/nonos-kernel"), "wb") as f:
            f.write(b"")
        with self.assertRaises(ImageBomError):
            self.build([self.img])

    def test_a_development_image_says_so(self):
        cfg = dict(self.m["config"], release=False)
        lay(self.root, {"kernel/nonos-kernel": b"elf"}, cfg=cfg)
        os.remove(os.path.join(self.root, "capsules/vfs/vfs"))
        props = self.build([self.img])["metadata"]["component"]["properties"]
        self.assertIn({"name": "nonos:release", "value": "false"}, props)

    def test_a_changed_file_is_refused(self):
        with open(os.path.join(self.root, "kernel/nonos-kernel"), "ab") as f:
            f.write(b"x")
        with self.assertRaisesRegex(ImageBomError, "kernel/nonos-kernel: differs"):
            self.build([self.img])

    def test_a_file_the_manifest_leaves_out_is_refused(self):
        with open(os.path.join(self.root, "kernel/extra"), "wb") as f:
            f.write(b"x")
        with self.assertRaisesRegex(ImageBomError, "kernel/extra: in the tree, not in"):
            self.build([self.img])

    def test_a_missing_file_is_refused(self):
        os.remove(os.path.join(self.root, "capsules/vfs/vfs"))
        with self.assertRaisesRegex(ImageBomError, "capsules/vfs/vfs: in nonos-build.json, not in the tree"):
            self.build([self.img])

    def test_a_missing_image_is_refused(self):
        with self.assertRaisesRegex(ImageBomError, "no such image"):
            self.build([os.path.join(self.tmp.name, "gone.img")])

    def test_an_image_named_twice_is_refused(self):
        with self.assertRaisesRegex(ImageBomError, "named twice"):
            self.build([self.img, self.img])

    def test_the_bill_is_the_same_bytes_each_time(self):
        a, b = os.path.join(self.tmp.name, "a.json"), os.path.join(self.tmp.name, "b.json")
        image.write(self.build([self.img, self.iso]), a)
        image.write(self.build([self.img, self.iso]), b)
        with open(a, "rb") as fa, open(b, "rb") as fb:
            self.assertEqual(fa.read(), fb.read())

    def test_the_command_writes_the_bill_or_names_the_fault(self):
        out = os.path.join(self.tmp.name, "img.cdx.json")
        with redirect_stdout(io.StringIO()):
            self.assertEqual(image.main(["--artifacts", self.root, "--image", self.img, "--out", out,
                                         "--commit", COMMIT, "--firmware", self.pin]), 0)
        with open(out) as f:
            self.assertEqual(json.load(f)["metadata"]["component"]["name"], "nonos-city")
        os.remove(os.path.join(self.root, "capsules/vfs/vfs"))
        err = io.StringIO()
        with redirect_stderr(err):
            self.assertEqual(image.main(["--artifacts", self.root, "--image", self.img, "--out", out + "2",
                                         "--commit", COMMIT, "--firmware", self.pin]), 1)
        self.assertIn("capsules/vfs/vfs", err.getvalue())
        self.assertFalse(os.path.exists(out + "2"))

    def quietly(self, args):
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
            return image.main(args)

    def test_a_failed_run_leaves_no_earlier_bill(self):
        out = os.path.join(self.tmp.name, "again.cdx.json")
        args = ["--artifacts", self.root, "--image", self.img, "--out", out, "--firmware", self.pin]
        self.assertEqual(self.quietly(args + ["--commit", COMMIT]), 0)
        self.assertEqual(self.quietly(args + ["--commit", "f" * 40]), 1)
        self.assertFalse(os.path.exists(out))

    def test_the_bill_never_replaces_what_it_is_made_from(self):
        for out in (self.img, self.pin, os.path.join(self.root, image.MANIFEST)):
            before = image.sha256(out)
            args = ["--artifacts", self.root, "--image", self.img, "--out", out, "--firmware", self.pin]
            self.assertEqual(self.quietly(args + ["--commit", COMMIT]), 1, out)
            self.assertEqual(image.sha256(out), before)

    def test_the_command_holds_a_release_tree_to_its_built_kernel(self):
        out = os.path.join(self.tmp.name, "rel.cdx.json")
        args = ["--artifacts", self.root, "--image", self.img, "--out", out, "--commit", COMMIT, "--firmware", self.pin]
        err = io.StringIO()
        with redirect_stderr(err), redirect_stdout(io.StringIO()):
            self.assertEqual(image.main(args + ["--release"]), 1)
            self.assertEqual(image.main(args), 0)
        self.assertIn("config.bootloader is not built", err.getvalue())

    def test_no_bill_is_written_for_a_tree_without_its_kernel(self):
        note = dict(self.m["config"], kernel="not built: the kernel embeds every capsule")
        for files, cfg in (({image.KERNEL: None, "kernel/README": b"not built"}, note),
                           ({image.KERNEL: None, "kernel/README": b"not built"}, None),
                           ({}, note)):
            with self.subTest(cfg=cfg and cfg["kernel"], kernel=image.KERNEL in files):
                lay(self.root, files, cfg=cfg)
                stale = os.path.join(self.root, image.KERNEL)
                if image.KERNEL in files and os.path.exists(stale):
                    os.remove(stale)
                with self.assertRaisesRegex(ImageBomError, "the tree holds no kernel"):
                    self.build([self.img])


GOOD_CFG = {"name": "city", "profile": "city", "commit": "c" * 40, "enabled": []}


def manifest(**over):
    m = {"format": image.FORMAT, "config": dict(GOOD_CFG), "artifacts": dict(FW_ARTS, **{image.TREE_BOM: "a" * 64})}
    m.update(over)
    return m


class Readers(unittest.TestCase):
    IMG = [("nonos.img", "b" * 64)]

    def bad_manifest(self, m, text):
        with self.assertRaisesRegex(ImageBomError, text):
            image.image_bom(m, TREE_BOM, self.IMG, PIN)

    def test_manifests_it_refuses(self):
        self.bad_manifest(manifest(format="nonos-build/2"), "format")
        self.bad_manifest(manifest(artifacts={}), "no artifacts")
        self.bad_manifest(manifest(artifacts={image.TREE_BOM: "a" * 64, "../x": "a" * 64}), "leaves the tree")
        self.bad_manifest(manifest(artifacts={image.TREE_BOM: "a" * 64, "/x": "a" * 64}), "leaves the tree")
        self.bad_manifest(manifest(artifacts={image.TREE_BOM: "A" * 64}), "not a sha256")
        self.bad_manifest(manifest(artifacts={"k": "a" * 64}), "holds no")
        self.bad_manifest(manifest(config=None), "no config")
        self.bad_manifest(manifest(config=dict(GOOD_CFG, name="a/b")), "config.name")
        self.bad_manifest(manifest(config=dict(GOOD_CFG, profile="")), "config.profile")
        self.bad_manifest(manifest(config=dict(GOOD_CFG, commit="")), "config.commit")
        self.bad_manifest(manifest(config=dict(GOOD_CFG, enabled=[1])), "config.enabled")

    def test_tree_bills_it_refuses(self):
        for bom, text in ((dict(TREE_BOM, specVersion="1.4"), "CycloneDX 1.5"),
                          (dict(TREE_BOM, bomFormat="SPDX"), "CycloneDX 1.5"),
                          (dict(TREE_BOM, components=[]), "no components"),
                          (dict(TREE_BOM, components=[{"version": "1"}]), "no components"),
                          (dict(TREE_BOM, metadata={}), "no version")):
            with self.assertRaisesRegex(ImageBomError, text):
                image.image_bom(manifest(), bom, self.IMG, PIN)

    def test_images_it_refuses(self):
        for imgs, text in (([], "no image"), ([("a/b", "b" * 64)], "not an image"),
                           ([("nonos.img", "xyz")], "not an image")):
            with self.assertRaisesRegex(ImageBomError, text):
                image.image_bom(manifest(), TREE_BOM, imgs, PIN)

    def test_random_trees_list_each_file_once_by_its_sha256(self):
        rnd = random.Random(94)
        for _ in range(300):
            arts = dict(FW_ARTS, **{image.TREE_BOM: sha(b"bom")})
            for _ in range(rnd.randrange(0, 12)):
                rel = "/".join("".join(rnd.choice(string.ascii_lowercase) for _ in range(rnd.randrange(1, 6)))
                               for _ in range(rnd.randrange(1, 4)))
                arts[rel] = sha(rel.encode())
            imgs = [("nonos.img", sha(b"i"))] + ([("nonos.iso", sha(b"o"))] if rnd.random() < .5 else [])
            m = manifest(artifacts=arts, config=dict(GOOD_CFG, enabled=rnd.sample(["a", "b", "c"], rnd.randrange(4))))
            bom = image.image_bom(m, TREE_BOM, imgs, PIN)
            files = [c for c in bom["components"] if c.get("bom-ref", "").startswith(("file:", "image:"))]
            listed = ours(bom)
            self.assertEqual(len(listed), len(files))
            self.assertEqual(listed, dict(arts, **dict(imgs[1:])))
            self.assertEqual(bom["metadata"]["component"]["hashes"][0]["content"], sha(b"i"))
            self.assertEqual(sorted(bom["dependencies"][0]["dependsOn"]), sorted(c["bom-ref"] for c in files))

    def test_fuzzed_inputs_give_a_bill_or_a_refusal(self):
        rnd = random.Random(4)
        atoms = [None, True, 0, -1, 1.5, "", "x", "a" * 64, "../x", "/", [], {}, [1], {"a": 1}]

        def mutate(v, depth=0):
            if isinstance(v, dict) and v and rnd.random() < .7:
                v = dict(v)
                k = rnd.choice(list(v))
                if rnd.random() < .2:
                    del v[k]
                else:
                    v[k] = mutate(v[k], depth + 1)
                return v
            if isinstance(v, list) and v and rnd.random() < .7:
                v = list(v)
                i = rnd.randrange(len(v))
                v[i] = mutate(v[i], depth + 1)
                return v
            return rnd.choice(atoms)

        good_m = manifest(artifacts=dict(FW_ARTS, **{image.TREE_BOM: "a" * 64, "kernel/k": "b" * 64}))
        for _ in range(4000):
            m, b = copy.deepcopy(good_m), copy.deepcopy(TREE_BOM)
            if rnd.random() < .5:
                m = mutate(m)
            else:
                b = mutate(b)
            try:
                bom = image.image_bom(m, b, self.IMG, PIN)
            except ImageBomError:
                continue
            json.dumps(bom)
            self.assertEqual(bom["metadata"]["component"]["hashes"][0]["content"], "b" * 64)


if __name__ == "__main__":
    unittest.main()
