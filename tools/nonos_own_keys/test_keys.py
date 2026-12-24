# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The development key set, made by a stand-in for capsule-sign: once, whole,
for its owner alone, away from .keys/ and from the trust set of the release."""

import hashlib
import io
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import threading
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

import nonos_own_keys as keys

ROOT = Path(__file__).resolve().parents[2]
SIGNER = f"""#!{sys.executable}
import os, sys
alg, out = sys.argv[sys.argv.index("--alg") + 1], sys.argv[sys.argv.index("--out") + 1]
if os.path.exists(os.path.join(os.path.dirname(__file__), "fail")): sys.exit("secret words")
seed = os.urandom(32)
open(out + ".seed", "wb").write(b"SK" + seed); open(out + ".pub", "wb").write(b"PK" + alg.encode() + seed[::-1])
"""
NAMES = ("clock_publisher_ed25519", "clock_publisher_mldsa65")


@unittest.skipUnless(shutil.which("openssl"), "the policy key is made by openssl")
class Set(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = Path(d.name) / "tree"
        (self.root / keys.RELEASE / "policy").mkdir(parents=True)
        (self.root / keys.RELEASE / "policy/floor_paths.toml").write_text("paths")
        (self.root / keys.RELEASE / "policy/boot_root.approval").write_text("a release's")
        (self.root / keys.RELEASE / "policy/image_capability_ceiling.bin").write_bytes(b"sealed!!")
        (self.root / ".keys").mkdir()
        self.signer = Path(d.name) / "capsule-sign"
        self.signer.write_text(SIGNER)
        self.signer.chmod(0o755)
        self.folder = self.root / keys.FOLDER

    def make(self, names=NAMES):
        return keys.make(self.root, self.signer, names)

    def sums(self):
        return {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in self.folder.iterdir()}

    def test_the_set_is_whole_and_its_owners_alone(self):
        made, point = self.make()
        self.assertEqual((made, len(point)), (2 + 3 + 2 + 1, 64))
        self.assertEqual(stat.S_IMODE(self.folder.stat().st_mode), 0o700)
        for p in self.folder.iterdir():
            if p.suffix != ".pub":
                self.assertEqual(stat.S_IMODE(p.stat().st_mode), 0o600, p.name)
        self.assertEqual([p.name for p in self.folder.iterdir() if p.name.startswith(".new")], [])
        self.assertTrue(keys.there(self.root))

    def test_a_key_is_made_once_and_never_replaced(self):
        self.make()
        was = self.sums()
        self.assertEqual(self.make()[0], 0)
        self.assertEqual(self.sums(), was)
        self.assertEqual(self.make((*NAMES, "files_publisher_ed25519"))[0], 1, "a new app gets a key of its own")
        self.assertEqual({k: v for k, v in self.sums().items() if k in was}, was)

    def test_a_filesystem_without_hard_links_is_named(self):
        self.folder.mkdir()
        new = self.folder / "new"
        new.write_bytes(b"x")
        with mock.patch.object(keys.os, "link", side_effect=OSError(95, "Operation not supported")):
            with self.assertRaisesRegex(keys.KeySetError, "a filesystem with hard links"):
                keys.place(new, self.folder / "to", 0o600)

    def test_a_file_at_its_place_is_never_overwritten(self):
        self.folder.mkdir()
        there, new = self.folder / "a", self.folder / "b"
        there.write_text("mine")
        new.write_text("other")
        with self.assertRaisesRegex(keys.KeySetError, "stays as it is"):
            keys.place(new, there, 0o600)
        self.assertEqual(there.read_text(), "mine")

    def test_a_maker_that_fails_leaves_no_half_key(self):
        (self.signer.parent / "fail").touch()
        with self.assertRaises(keys.KeySetError) as e:
            self.make()
        self.assertNotIn("secret", str(e.exception), "what a key maker prints is not shown")
        self.assertEqual([p.name for p in self.folder.glob("*.seed")] + [p.name for p in self.folder.glob(".new*")], [])
        (self.signer.parent / "fail").unlink()
        self.assertEqual(self.make()[0], 6, "the raw keys were whole and stayed")

    def test_what_a_stopped_maker_left_is_removed(self):
        (self.folder / ".new-old").mkdir(parents=True)
        (self.folder / ".new-old/x.seed").write_text("half")
        self.make()
        self.assertFalse((self.folder / ".new-old").exists())

    def test_one_stopped_between_the_halves_goes_on(self):
        self.make()
        (self.folder / f"{NAMES[0]}.seed").unlink()
        self.assertEqual(self.make()[0], 1)
        (self.folder / f"{NAMES[0]}.pub").unlink()
        with self.assertRaisesRegex(keys.KeySetError, "lost its"):
            self.make()

    def test_two_at_once_make_one_set(self):
        out = []
        some = [threading.Thread(target=lambda: out.append(self.make()[0])) for _ in range(2)]
        for t in some:
            t.start()
        for t in some:
            t.join()
        self.assertEqual(sorted(out), [0, 8])

    def test_a_link_in_place_of_the_folder_is_refused(self):
        os.symlink(self.root / ".keys", self.folder)
        with self.assertRaisesRegex(keys.KeySetError, "no folder of its own"):
            self.make()
        self.assertEqual(list((self.root / ".keys").iterdir()), [])

    def test_the_trust_set_holds_public_halves_and_nothing_a_release_signed(self):
        _, point = self.make()
        to = self.root / "target/own-trust"
        (to / "policy").mkdir(parents=True)
        (to / "policy/image_capability_ceiling.bin").write_bytes(b"sealed!!")    # copied by an earlier one
        keys.trust(self.root, "target/own-trust", point)
        files = sorted(str(p.relative_to(to)) for p in to.rglob("*") if p.is_file())
        self.assertEqual([f for f in files if f.startswith("policy")], ["policy/device_policy_p256.pub", "policy/floor_paths.toml"])
        self.assertTrue(all(f.endswith(".pub") for f in files if f.startswith("keys")))
        stamp = (to / "keys" / f"{NAMES[0]}.pub").stat().st_mtime_ns
        keys.trust(self.root, "target/own-trust", point)
        self.assertEqual((to / "keys" / f"{NAMES[0]}.pub").stat().st_mtime_ns, stamp, "or make signs everything once more")
        with self.assertRaises(keys.KeySetError):
            keys.trust(self.root, keys.RELEASE, point)

    def test_a_loader_of_this_set_is_of_the_development_class(self):
        # The two files the loader build compares its kernel keys with; one that differs is enough (is_release_key).
        rule = (ROOT / "nonos-bootloader/build_trust/key_class.rs").read_text(encoding="utf-8")
        published = [Path(p) for p in re.findall(r'^const PUBLISHED_\w+: &str = "\.\./([^"]+)";$', rule, re.M)]
        self.assertEqual(published, [Path(keys.RELEASE, "keys", f"{name}.pub") for name in ("kernel_signing_ed25519", keys.KERNEL)])
        for path in published:
            (self.root / path).parent.mkdir(exist_ok=True)
            shutil.copyfile(ROOT / path, self.root / path)
        _, point = self.make()
        keys.trust(self.root, "target/own-trust", point)
        for path in published:
            self.assertEqual((self.root / path).read_bytes(), (ROOT / path).read_bytes(), "make image leaves the published keys alone")
        own = (self.folder / f"{keys.KERNEL}.pub").read_bytes()
        self.assertNotIn(own, [(ROOT / path).read_bytes() for path in published])
        self.assertEqual((self.root / "target/own-trust/keys" / f"{keys.KERNEL}.pub").read_bytes(), own)
        # And make gives the loader this pair, not a published one.
        mode = (ROOT / "mk/00-config.mk").read_text(encoding="utf-8").split("ifeq ($(NONOS_OWN_KEYS),1)\n", 1)[1].split("\nendif", 1)[0]
        self.assertIn(f"KEYS_DIR       := {keys.FOLDER}\n", mode)
        self.assertIn(f"KERNEL_MLDSA65_PREFIX := $(KEYS_DIR)/{keys.KERNEL}\n", mode)
        self.assertIn(f"SIGNING_KEY    := $(KEYS_DIR)/{keys.RAW[0]}\n", mode)

    def said(self, *names):
        """What the tool prints for this tree."""
        import runpy
        main, out = runpy.run_path(str(ROOT / "tools/nonos-own-keys"))["main"], io.StringIO()
        with mock.patch.dict(main.__globals__, ROOT=self.root), redirect_stdout(out):
            self.assertEqual(main(["--signer", str(self.signer), "--trust", "target/t", *names]), 0)
        return out.getvalue()

    def test_an_image_signed_earlier_is_said_once_before_the_new_keys_sign(self):
        for name in keys.EARLIER:
            with self.subTest(name):
                shutil.rmtree(self.folder, ignore_errors=True)
                (self.root / name).parent.mkdir(parents=True, exist_ok=True)
                (self.root / name).write_text("earlier")
                self.assertEqual(self.said().splitlines()[0],
                                 "make image: a machine with an image this checkout signed earlier takes no update signed with these new keys")
                self.assertEqual(self.said(), "Development keys: those of .nonos-keys\n")
                (self.root / name).unlink()

    def test_neither_the_words_nor_the_trust_set_hold_a_private_half(self):
        self.assertEqual(self.said(*NAMES), "Development keys: 8 made in .nonos-keys\n")
        seeds = [p.read_bytes()[-32:] for p in self.folder.iterdir() if p.suffix in (".seed", ".bin")]
        self.assertEqual(len(seeds), 7)
        for p in (self.root / "target/t").rglob("*"):
            for s in seeds:
                self.assertFalse(p.is_file() and s in p.read_bytes(), p.name)


class Kept(unittest.TestCase):
    def test_git_ignores_the_folder(self):
        r = subprocess.run(["git", "check-ignore", "-q", f"{keys.FOLDER}/x.pub"], cwd=ROOT, check=False)
        self.assertEqual(r.returncode, 0)


if __name__ == "__main__":
    unittest.main()
