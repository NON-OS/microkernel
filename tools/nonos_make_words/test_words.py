# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The words of make: the short help and nothing more, each older name the
same plan as its word, the nearest word to a typo, what make image builds
and why, and the images make run, make usb and make status find. make runs
with stand-ins where it would build or boot, and images are files of a few
bytes in a folder of their own."""

import json
import os
import re
import shutil
import subprocess
import tempfile
import time
import unittest

from nonos_make_words import GOALS, OLD, WORDS, distance, images, nearest, short, typo
from nonos_make_words import choose as choosing
from nonos_make_words.__main__ import HIDDEN, known, main, run_plan, status, usb_file

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# The checkout git answers for: this one, or the one a copy of the files links to.
GIT = subprocess.run(["git", "-C", os.path.join(ROOT, "src"), "rev-parse", "--show-toplevel"],
                     capture_output=True, text=True, check=False).stdout.strip() or ROOT


def make(*args, env=None):
    e = dict(os.environ, **(env or {}))
    e.pop("NONOS_IN_FLAKE", None)
    return subprocess.run(["make", "--no-print-directory", *args], cwd=ROOT, env=e, capture_output=True, text=True,
                          timeout=120, stdin=subprocess.DEVNULL)


def tree(*files):
    """A folder with an image file of a few bytes at each path, each newer than the one before."""
    d = tempfile.mkdtemp()
    for i, rel in enumerate(files):
        path = os.path.join(d, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write("x")
        os.utime(path, (1_000_000 + i * 100, 1_000_000 + i * 100))
    return d


class Words(unittest.TestCase):
    def test_help_shows_the_words_and_nothing_more(self):
        lines = short().splitlines()
        self.assertEqual([l.split("  ")[1].strip() for l in lines],
                         ["make", "make image", "make run", "make usb", "make test", "make status", "make doctor",
                          "make release", "make help"])
        r = make("help")
        self.assertEqual((r.returncode, r.stdout), (0, short()))

    def test_help_all_shows_every_target_and_the_older_names(self):
        r = make("help", "all")
        self.assertEqual(r.returncode, 0, r.stderr)
        for name in known(ROOT) - HIDDEN:
            self.assertIn(f"make {name} ", r.stdout, name)
        for old, word in OLD.items():
            self.assertRegex(r.stdout, rf"make {old}\s+{word}\n")

    def test_plain_make_with_no_terminal_prints_the_words_and_builds_nothing(self):
        r = make()
        self.assertEqual((r.returncode, r.stdout), (0, short()))

    def test_each_word_and_each_older_name_is_a_target(self):
        names = known(ROOT)
        for cmd, _ in WORDS[1:]:
            self.assertIn(cmd.split()[1], names, cmd)
        for old, word in OLD.items():
            self.assertIn(old, names)
            self.assertIn(word.split()[1], names, word)


class OldNames(unittest.TestCase):
    def test_an_older_name_says_its_word_first_and_not_when_a_word_ran_it(self):
        r = make("check", "NEED=false")
        self.assertEqual(r.stderr.splitlines()[0], "make check: now make test, the same recipe")
        r = make("check", "NEED=false", "NONOS_WORD=run")
        self.assertNotIn("now make test", r.stderr)
        r = make("test", "NEED=false")
        self.assertNotIn("now make", r.stderr)


class SamePlan(unittest.TestCase):
    """An older name and its word run one rule: make -n prints the same commands
    for both, but the line the older name says and the lines of make run itself."""

    def plan(self, *args, env=None):
        r = make("-n", *args, "NIX=echo nix", "NEED=true", env=env)
        own = ("plan=$(", "eval \"make", "[ \"$plan\"", "exec $(", "INSTALLED=")
        said = re.compile(r"NIX='[^']*' sh tools/nonos-python tools/nonos-make-words old \S+; ")
        # Without the lines that only hand over to another make, the one of the
        # older name or of make run itself, and with the spaces of each made one.
        lines = [" ".join(said.sub("", l).split()) for l in r.stdout.splitlines()
                 if not l.lstrip().startswith(own) and "make-words run" not in l]
        lines = [l for l in lines if "make --no-print-directory " not in l]
        self.assertTrue(lines, args)
        return lines

    def test_test_is_check_and_release_is_seal(self):
        self.assertEqual(self.plan("test"), self.plan("check"))
        self.assertEqual(self.plan("release"), self.plan("seal"))

    def test_make_run_starts_what_the_boot_of_its_kind_starts(self):
        full = tree(images.FULL)
        self.addCleanup(shutil.rmtree, full)
        env = {"NONOS_IMAGES": full}
        self.assertEqual(self.plan("run", env=env), self.plan("boot-full", env=env))
        self.assertEqual(self.plan("run", "FOR=full", "HEADLESS=1", env=env),
                         self.plan("boot-full", "QEMU_ARGS=--headless", env=env))
        sealed = tree("target/release/standard/nonos.img")
        self.addCleanup(shutil.rmtree, sealed)
        env = {"NONOS_IMAGES": sealed}
        self.assertEqual(self.plan("run", "INSTALL=1", env=env), self.plan("boot-install", "PROFILE=standard", env=env))
        self.assertEqual(self.plan("run", "FOR=release", "INSTALLED=1", env=env),
                         self.plan("boot-installed", "PROFILE=standard", env=env))


class Typo(unittest.TestCase):
    def test_a_typo_gets_the_nearest_word_and_no_rule_of_make(self):
        r = make("imgae")
        self.assertEqual(r.returncode, 2)
        self.assertEqual(r.stderr.splitlines()[0], "make imgae: no such command; did you mean make image?")
        self.assertNotIn("No rule to make target", r.stderr)

    def test_the_nearest_word_counts_a_swap_as_one_edit(self):
        names = known(ROOT) - HIDDEN
        for word, near in (("imgae", "image"), ("rnu", "run"), ("stauts", "status"), ("relase", "release"),
                           ("dcotor", "doctor"), ("hlep", "help"), ("boot-ful", "boot-full")):
            self.assertEqual(nearest(word, names), near, word)
        self.assertIsNone(nearest("xyzzy", names))
        self.assertEqual(typo("xyzzy", names), "make xyzzy: no such command; make help lists them")
        self.assertEqual((distance("ab", "ba"), distance("abc", "abc"), distance("", "ab")), (1, 0, 2))

    def test_a_file_a_rule_needs_is_no_command(self):
        self.assertEqual(main(["typo", "lib.o", "image"]), 2)


class Choose(unittest.TestCase):
    def setUp(self):
        self.out = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.out)
        self.missing = os.path.join(self.out, "none")

    def test_each_goal_is_the_choice_of_make_menu_and_is_written_beside_the_saved_one(self):
        from nonos_config import catalogue, file, goals
        cat = catalogue.read(ROOT)
        for word, name in GOALS.items():
            if word == "everything":
                continue
            path, why = choosing.plan(ROOT, word, self.missing)
            self.assertEqual(path, f"target/choices/{word}.config")
            goal = next(g for g in goals.GOALS if g.name == name)
            with open(os.path.join(ROOT, path), encoding="utf-8") as f:
                self.assertEqual(f.read(), file.render(goals.choice_of(goal, cat), cat), word)
            self.assertIn(f"as FOR={word} asks", why)

    def test_without_for_the_saved_choice_and_without_one_the_desktop(self):
        saved = os.path.join(self.out, "saved")
        with open(saved, "w") as f:
            f.write("x")
        self.assertEqual(choosing.plan(ROOT, "", saved)[0], saved)
        path, why = choosing.plan(ROOT, "", self.missing)
        self.assertEqual(path, "target/choices/desktop.config")
        self.assertIn("since FOR= names none", why)

    def test_everything_is_make_full_and_a_profile_is_its_choice(self):
        self.assertEqual(choosing.plan(ROOT, "everything", self.missing)[0], "full")
        self.assertEqual(choosing.plan(ROOT, "airgapped", self.missing)[0], "target/choices/airgapped.config")
        with self.assertRaises(choosing.Refused) as e:
            choosing.plan(ROOT, "nowhere", self.missing)
        self.assertIn("make image FOR=desktop builds the desktop", str(e.exception))


class Images(unittest.TestCase):
    def test_the_newest_image_is_the_one_make_run_starts(self):
        d = tree(images.OWN_KERNEL, images.FULL, "target/release/hardened/nonos.img")
        self.addCleanup(shutil.rmtree, d)
        env = {"NONOS_IMAGES": d}
        self.assertEqual(run_plan(ROOT, env)[0], ["boot", "PROFILE=hardened"])
        self.assertEqual(run_plan(ROOT, dict(env, FOR="image"))[0], ["boot-image"])
        self.assertEqual(run_plan(ROOT, dict(env, FOR="full", HEADLESS="1", INSTALL="1"))[0],
                         ["boot-full", "QEMU_ARGS=--headless --install-target"])
        with self.assertRaises(choosing.Refused) as e:
            run_plan(ROOT, dict(env, FOR="dev"))
        self.assertEqual(str(e.exception), "make run: no dev image is here; make dev-image builds it")
        with self.assertRaises(choosing.Refused):
            run_plan(ROOT, {"NONOS_IMAGES": tempfile.gettempdir() + "/no-such-tree"})

    def test_the_line_says_which_image_its_age_its_commit_and_its_keys(self):
        d = tree(images.OWN_KERNEL)
        self.addCleanup(shutil.rmtree, d)
        _, said = run_plan(ROOT, {"NONOS_IMAGES": d})
        self.assertRegex(said, r"^make run: the image of your own, target/esp, built \d+ days ago, its commit not "
                               r"recorded, signed with the development keys of this checkout \(\.nonos-keys\)$")
        images.record(d, "image", config=".nonos-config", git_root=GIT)
        img = images.found(d)[0]
        self.assertTrue(img.commit and img.made_for == "")
        self.assertIn(f"from commit {img.commit}", images.line(GIT, img))

    def test_a_record_says_whether_the_image_is_up_to_date(self):
        d = tree(images.FULL)
        self.addCleanup(shutil.rmtree, d)
        img = images.found(d)[0]
        self.assertIn("its commit is not known", images.freshness(GIT, img))
        img.commit, img.dirty = images.head(GIT)[0], False
        said = images.freshness(GIT, img)
        self.assertTrue(said.startswith(("up to date", "made from this commit")), said)
        img.commit = "0000000000"
        self.assertTrue(images.freshness(GIT, img).startswith("the source has moved on"))

    def test_status_names_each_image_and_the_next_step(self):
        d = tree(images.FULL, images.OWN_KERNEL)
        self.addCleanup(shutil.rmtree, d)
        said = status(ROOT, {"NONOS_IMAGES": d})
        self.assertIn("the full image: target/dev/tree/target/release/standard-dev/nonos.img", said)
        self.assertIn("the image of your own: target/esp", said)
        self.assertTrue(said.rstrip().endswith("Next: make run, to start the image of your own."), said)
        self.assertIn("Next: make image", status(ROOT, {"NONOS_IMAGES": tempfile.gettempdir() + "/no-such-tree"}))

    def test_usb_writes_the_image_make_run_starts(self):
        d = tree(images.FULL, images.OWN_KERNEL)
        self.addCleanup(shutil.rmtree, d)
        env = {"NONOS_IMAGES": d}
        self.assertEqual(usb_file(ROOT, env)[0], "target/nonos.img", "an image of your own is packed first")
        self.assertEqual(usb_file(ROOT, dict(env, FOR="full"))[0], images.FULL)
        self.assertEqual(usb_file(ROOT, dict(env, USB_IMG="x.img"))[0], "x.img")
        with self.assertRaises(choosing.Refused) as e:
            usb_file(ROOT, dict(env, PROFILE="hardened"))
        self.assertTrue(str(e.exception).startswith("make usb:"))

    def test_the_release_reads_its_commit_from_its_receipt(self):
        d = tree("target/release/standard/nonos.img")
        self.addCleanup(shutil.rmtree, d)
        with open(os.path.join(d, "target/release/standard/build-receipt.json"), "w") as f:
            json.dump({"source": {"commit": "abcdef0123456789", "dirty": False}}, f)
        self.assertEqual(images.found(d)[0].commit, "abcdef0123")

    def test_age_as_a_person_says_it(self):
        self.assertEqual([images.age(s) for s in (5, 120, 7200, 172800)],
                         ["just now", "2 minutes ago", "2 hours ago", "2 days ago"])
        self.assertLess(abs(time.time() - time.time()), 1)


if __name__ == "__main__":
    unittest.main()
