# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The menu driven key by key, without a terminal: what each key changes,
what is asked before anything is lost, and that every setting is the same
after it was saved and opened once more."""

import os
import shlex
import tempfile
import unittest
from unittest import mock

from nonos_config import boots, flags, store
from nonos_config.goals import GOALS
from nonos_config.options import OPTIONS
import nonos_need as need
from nonos_menu import acts, loop, record, runs, sample
from nonos_menu.facts import build, index, protect, tryit
from nonos_menu.hands import press
from nonos_menu.screens.frame import Grid


def keys(a, *some):
    for key in some:
        for one in [key] if key in ("enter", "esc", "tab", "backtab", "up", "down", "home", "end", "backspace") or isinstance(key, tuple) else key:
            press(a, one)
            sample.drawn(a, *a.size)


def mark(a, key):
    """Put the mark on the row called `key` of the page in front."""
    a.at[a.listing] = [r.key for r in a.page().rows].index(key)


class Case(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir, self.path = d.name, os.path.join(d.name, "config")

    def app(self, goal="Desktop", **more):
        return sample.app(goal, path=self.path, **more)

    def again(self):
        """The menu opened once more on the saved file."""
        a = sample.app(path=self.path)
        self.assertEqual((a.problems, a.unsaved), ([], False))
        return a.choice


class Settings(Case):
    def test_every_goal_is_one_key_and_enter(self):
        for i, g in enumerate(GOALS):
            a = sample.app(path=self.path)
            keys(a, *["down"] * i, "enter")
            self.assertEqual((a.stage, a.title, a.choice), ("page", g.name, a.goal(g)))
            keys(a, "s")
            self.assertEqual(self.again(), a.goal(g))
            os.unlink(self.path)

    def test_what_a_component_needs_comes_on_with_it(self):
        a = self.app("Small system")
        a.choice = a.choice.but(on=frozenset(a.cat.mandatory))
        a.turn("browser")
        self.assertLessEqual({"browser", "wm", "compositor", "input-router"}, a.choice.on)
        self.assertEqual(a.cat.wanted("browser", a.choice.on), [])
        self.assertIn("On with it:", a.message)

    def test_every_component_turns_and_stays_so(self):
        a = self.app("Everything")
        for slug in sorted(sample.CAT.metas):
            a.choice = a.goal(GOALS[-1])
            a.stage, a.under = "page", []
            a.open("part:" + slug)
            was = slug in a.choice.on
            keys(a, " ")
            if slug in sample.CAT.mandatory:
                self.assertIn(slug, a.choice.on)
                self.assertIn("is part of every system.", a.message)
                continue
            self.assertNotEqual(slug in a.choice.on, was, slug)
            keys(a, "s")
            self.assertEqual(self.again(), a.choice, slug)

    def test_every_field_of_a_start_goes_through_its_values(self):
        for f in boots.FIELDS:
            if f.name in ("packages", "models"):
                continue
            a = self.app()
            a.open("try")
            mark(a, f.name)
            seen = set()
            for _ in tryit.values(f.name):
                keys(a, " ")
                seen.add(getattr(a.choice, f.name))
                keys(a, "s")
                self.assertEqual(getattr(self.again(), f.name), getattr(a.choice, f.name), f.name)
            self.assertEqual(seen, set(tryit.values(f.name)), f.name)

    def test_a_value_is_typed_and_a_wrong_one_is_refused(self):
        for field, good, bad in (("smp", "7", "300"), ("mem", "12g", "much"), ("screen", "1600x900", "wide"), ("blank", "40", "1"),
                                 ("packages", "drive.img", "a b"), ("models", "models.img", "a;b"), ("rollback", "4", "0"),
                                 ("name", "My laptop", "a/b")):
            a = self.app()
            was = getattr(a.choice, field)
            for text in (bad, good):
                acts.typed(a, field)
                a.asking.text = ""
                keys(a, text, "enter")
                if text == bad:
                    self.assertEqual((getattr(a.choice, field), a.bad), (was, True), field)
            self.assertEqual(getattr(a.choice, field), good.upper() if field == "mem" else good)
            keys(a, "s")
            self.assertEqual(self.again(), a.choice)

    def test_the_options_the_loader_and_the_development_switches(self):
        a = self.app()
        found = {r.act[:2]: path for path, r in index.everything(a) if r.act[:1] in (("option",), ("dev",))}
        for o in OPTIONS:
            self.assertIn(("option", o.feature), found, "every option has a row")
        for (kind, what), path in found.items():
            sample.go(a, path)
            a.at[a.name] = [r.act[:2] for r in a.page().rows].index((kind, what))
            was = a.choice
            keys(a, " ")
            self.assertNotEqual(a.choice, was, what)
            keys(a, "s")
            self.assertEqual(self.again(), a.choice)
        for loader in protect.LOADERS:
            a.open("security")
            a.open("pick:loader")
            mark(a, loader)
            keys(a, "enter", "s")
            self.assertEqual((a.name, self.again().loader), ("security", loader))


class Keys(Case):
    def test_undo_and_redo_go_through_every_change(self):
        a = self.app()
        states = [a.choice]
        for slug in ("clock", "browser", "compositor"):
            a.turn(slug)
            states.append(a.choice)
        for want in reversed(states[:-1]):
            keys(a, "u")
            self.assertEqual(a.choice, want)
        for want in states[1:]:
            keys(a, "r")
            self.assertEqual(a.choice, want)
        a.turn("clock")
        keys(a, "r")
        self.assertEqual(a.message, "Nothing to do again.")

    def test_leaving_asks_before_a_change_is_lost(self):
        a = self.app()
        a.turn("clock")
        for key, quits, saved in (("esc", False, False), ("n", True, False), ("s", True, True)):
            a.quit = False
            keys(a, "q")
            self.assertFalse(a.quit)
            keys(a, key)
            self.assertEqual((a.quit, os.path.exists(self.path)), (quits, saved), key)
        a = self.app()
        a.history = []
        keys(a, "q")
        self.assertTrue(a.quit, "nothing was changed")

    def test_a_save_that_fails_says_so_and_does_not_leave(self):
        a = self.app()
        a.turn("clock")
        a.path = os.path.join(self.dir, "no", "such", "folder", "\0")
        with mock.patch("nonos_config.file.write", side_effect=acts.file.ConfigError("No space left on device")):
            keys(a, "q", "s")
        self.assertEqual((a.quit, a.bad, a.unsaved), (False, True, True))
        self.assertIn("No space left", a.message)

    def test_two_menus_never_replace_each_others_file_unasked(self):
        a, b = self.app(), self.app()
        a.turn("clock")
        b.turn("calculator")
        keys(a, "s")
        keys(b, "s")
        self.assertEqual((b.unsaved, b.bad, self.again()), (True, True, a.choice))
        self.assertIn("Something else changed", b.message)
        keys(b, "s")
        self.assertEqual((b.unsaved, self.again()), (False, b.choice))
        keys(b, "s")
        self.assertFalse(b.bad, "its own file is no surprise")

    def test_a_damaged_file_opens_and_is_not_written_unasked(self):
        with open(self.path, "w", encoding="utf-8") as f:
            f.write("NONOS_CUSTOM_SLUGS := clock no-such-part\nbroken line\n")
        a = sample.app(path=self.path)
        self.assertTrue(a.problems)
        text = sample.text(a)
        self.assertIn("A line of the file is wrong", text)
        keys(a, "q")
        self.assertTrue(a.quit)
        with open(self.path, encoding="utf-8") as f:
            self.assertIn("broken line", f.read())

    def test_search_goes_to_the_row_it_found(self):
        a = self.app()
        keys(a, "/", "memory")
        self.assertGreater(len(a.page().rows), 0)
        keys(a, "backspace", "backspace", "enter")
        self.assertIsNone(a.query)
        keys(a, "/", "messages", "enter")
        self.assertEqual((a.name, a.marked().name), ("apps", "Messages"))
        keys(a, "/", "zzz", "enter", "esc")
        self.assertEqual(a.name, "apps")

    def test_tab_walks_the_rail_and_escape_goes_back(self):
        a = self.app()
        names = [n for n, _ in index.RAIL]
        for want in names[1:] + names[:1]:
            keys(a, "tab")
            self.assertEqual(a.name, want)
        keys(a, "backtab")
        self.assertEqual(a.name, names[-1])
        a.open("tools")
        keys(a, "esc")
        self.assertEqual(a.name, names[-1])
        keys(a, "esc")
        self.assertEqual(a.stage, "start")

    def test_the_mouse_marks_then_opens(self):
        a = self.app()
        for size in ((120, 34), (80, 24)):
            a.size, a.at = size, {}
            g = Grid(*size)
            keys(a, ("click", g.margin + 1, g.rail(2, False)))
            self.assertEqual(a.name, "system")
            keys(a, ("click", g.list + 3, g.first + 2 * g.step))
            self.assertEqual(a.at["system"], 2)
            keys(a, ("click", g.list + 3, g.first + 2 * g.step))
            self.assertNotEqual(a.name, "system")
            keys(a, ("click", 0, 0), ("click", size[0] - 1, size[1] - 1), "esc")

    def test_a_paste_is_text_for_a_question_and_no_key_of_a_page(self):
        a = self.app()
        a.turn("clock")
        was = a.choice
        press(a, ("paste", "sq cleanup u y"))
        self.assertEqual((a.choice, a.quit, a.unsaved, a.asking), (was, False, True, None))
        self.assertFalse(os.path.exists(self.path))
        keys(a, "q")
        asked = a.asking.text
        press(a, ("paste", "n"))
        self.assertFalse(a.quit, "an answer is a key and never a paste")
        self.assertEqual(a.asking.text, asked)
        keys(a, "esc", "w")
        press(a, ("paste", "my-laptop"))
        self.assertEqual(a.asking.text[-9:], "my-laptop")
        keys(a, "esc", "/")
        press(a, ("paste", "nvme"))
        self.assertEqual(a.query, "nvme")

    def test_a_name_and_a_file_open_again(self):
        a = self.app()
        with mock.patch.object(store, "path_of", lambda root, name: os.path.join(self.dir, name)):
            a.turn("clock")
            keys(a, "w")
            a.asking.text = ""
            keys(a, "My laptop", "enter")
            self.assertTrue(os.path.exists(os.path.join(self.dir, "my-laptop")), a.message)
            b = self.app()
            acts.load(b, "my-laptop")
            self.assertEqual((b.choice, b.title), (a.choice, "My laptop"))
        acts.import_(b)
        keys(b, os.path.join(self.dir, "not-there"), "enter")
        self.assertTrue(b.bad)


class Problems(Case):
    def test_the_first_answer_mends_it_and_the_last_builds_anyway(self):
        a = self.app()
        a.turn("compositor")
        a.open("build")
        mark(a, "image")
        keys(a, "enter")
        self.assertEqual((a.stage, a.action), ("problem", None))
        keys(a, "enter")
        self.assertEqual((a.stage, "compositor" in a.choice.on), ("page", True))
        a.turn("compositor")
        runs.run(a, "image")
        keys(a, "end", "enter")
        self.assertEqual(a.action, ([["make", "image"]], "image"))
        self.assertTrue(os.path.exists(self.path), "saved before it builds")

    def test_every_part_turned_off_is_mended_by_enter(self):
        for slug in sorted(sample.CAT.metas):
            a = self.app()
            if slug in a.choice.on and slug not in sample.CAT.mandatory:
                a.turn(slug)
                runs.run(a, "image")
                for _ in range(9):
                    if a.stage != "problem":
                        break
                    keys(a, "enter")
                self.assertNotEqual(a.stage, "problem", slug)

    def test_a_refusal_of_the_kernel_is_never_built_past(self):
        a = self.app(refuse=lambda *_: ["no"])
        runs.run(a, "image")
        self.assertEqual(a.stage, "problem")
        self.assertNotIn(("anyway",), [act for _, act in runs.problem.found(a)[0].fixes])


class Asked(Case):
    def test_a_stick_is_never_written_without_its_disk_typed(self):
        a = self.app()
        with mock.patch("nonos_menu.disks.removable", lambda: [("/dev/sdz", "Stick, 16 GB")]), \
                mock.patch("nonos_menu.disks.written", lambda root: ["target/nonos.img"]):
            runs.run(a, "usb")
            self.assertEqual(a.asking.text, "target/nonos.img")
            keys(a, "enter")
            self.assertEqual((a.asking.text, a.action), ("", None), "the disk is not filled in")
            keys(a, "enter")
            self.assertIsNone(a.action, "no disk, no write")
            runs.run(a, "usb")
            keys(a, "enter", "/dev/sdz", "enter")
        self.assertEqual(a.action, ([["make", "usb", "DISK=/dev/sdz", "USB_IMG=target/nonos.img"]], "usb"))

    def test_an_image_of_this_choice_is_packed_before_it_is_written(self):
        a = self.app()
        with mock.patch.object(type(a), "same_image", lambda self: True), mock.patch("nonos_menu.disks.removable", lambda: []):
            runs.run(a, "usb")
            keys(a, "/dev/sdz", "enter")
        self.assertEqual(a.action[0][0], ["make", "nonos-mk-own-usb-img"])

    def test_an_image_of_another_choice_is_not_started_unasked(self):
        a = self.app()
        with mock.patch.object(type(a), "same_image", lambda _: False):
            runs.run(a, "boot-image")
            self.assertIsNone(a.action)
            self.assertIn("another choice", a.asking.text)
            keys(a, "s")
            self.assertEqual(a.action[1], "boot-image")
            a.action = None
            runs.run(a, "boot-image")
            keys(a, "b")
            self.assertEqual(a.action[1], "image")
        a.action = None
        with mock.patch.object(type(a), "same_image", lambda _: True):
            runs.run(a, "boot-image")
            self.assertEqual((a.asking, a.action[1]), (None, "boot-image"))

    def test_a_start_is_noted_for_the_choice_the_image_is_of(self):
        a = self.app()
        for same, status, said in ((False, 0, ""), (True, 1, ""), (True, 0, "Opened in a window on")):
            a.root, a.action = self.dir, ([["make", "boot-image"]], "boot-image")
            with mock.patch.object(type(a), "same_image", lambda _, same=same: same), mock.patch.object(loop, "on_terminal", lambda *_, s=status: s):
                loop.act(a, mock.Mock())
            self.assertTrue(record.says(self.dir, record.key(a.choice, a.cat)).startswith(said) and (said or not a.tested()), (same, status))

    def test_the_loader_nobody_signs_is_no_choice_that_works(self):
        a = self.app()
        for g in GOALS:
            self.assertNotEqual(a.goal(g).loader, "production", g.name)
        a.change(a.choice.but(loader="production"))
        row = build.verdict(a)
        self.assertEqual((row.value, row.tone), ("Needs a signature", "weak"))
        self.assertIn("a key your firmware trusts", row.about)
        runs.run(a, "image")
        self.assertEqual((a.stage, a.action), ("problem", None))
        keys(a, "enter")
        self.assertEqual((a.choice.loader, build.verdict(a).value), ("standard", "Works"))

    def test_b_goes_to_the_build_from_every_page(self):
        for name, _ in index.RAIL:
            a = self.app()
            a.open(name)
            a.open("part:vfs")
            keys(a, "b")
            self.assertEqual((a.name, a.marked().key), ("build", "image"), name)

    def test_what_the_computer_lacks_is_a_page_with_the_way_out(self):
        lacks = {"image": dict(state="no", lacks=[need.NIX, "disk: 4 GB free"], first=["x"], notes=["y"])}
        a = self.app(machine=sample.ready(targets=lacks, install=(("one \\", "  two"), "Why this one.")))
        keys(a, "b", "enter")
        text = [line for line, _ in a.page().text]
        self.assertEqual((a.action, a.name), (None, "shown"))
        at = text.index("one \\")
        self.assertEqual(text[at:at + 4], ["one \\", "  two", "Why this one.", "https://nixos.org/download"])
        self.assertEqual((text[-1], "x." in text), ("Disk: 4 GB free.", False))
        keys(a, "esc")
        self.assertEqual(a.name, "build")
        a = self.app(machine=sample.ready(targets=lacks))
        keys(a, "b", "enter")
        self.assertEqual([line for line, _ in a.page().text][:2], ["Every tool of the build comes from Nix. Install it from:", "https://nixos.org/download"])

    def test_the_command_can_be_typed_as_it_is(self):
        a = self.app()
        a.change(a.choice.but(name="My OS"))
        line = build.command(a).text[1][0]
        self.assertEqual(shlex.split(line), ["tools/nonos-config", *flags.words(a.choice, a.cat)])

    def test_a_start_of_make_reads_the_machine_saved_first(self):
        for target in build.BOOTS:
            with self.subTest(target):
                if os.path.exists(self.path):
                    os.remove(self.path)
                a = self.app()
                a.change(a.choice.but(smp="4"))
                runs.run(a, target)
                self.assertEqual(a.action, ([["make", target]], target))
                with open(self.path, encoding="utf-8") as f:
                    self.assertIn("NONOS_BOOT_SMP := 4\n", f.read())

    def test_clean_and_a_release_ask_or_refuse(self):
        a = self.app()
        runs.run(a, "clean")
        keys(a, "esc")
        self.assertIsNone(a.action)
        runs.run(a, "seal")
        self.assertIsNone(a.action)
        self.assertIn("by hand", a.message)

    def test_a_copy_of_the_keys_is_for_its_owner_alone(self):
        os.mkdir(os.path.join(self.dir, acts.FOLDER))
        with open(os.path.join(self.dir, acts.FOLDER, "x.seed"), "w", encoding="utf-8") as f:
            f.write("s")
        a = self.app(root=self.dir)
        acts.backup(a)
        keys(a, self.dir, "enter")
        to = os.path.join(self.dir, "nonos-keys")
        self.assertEqual((os.stat(to).st_mode & 0o777, os.listdir(to)), (0o700, ["x.seed"]))
        acts.backup(a)
        keys(a, self.dir, "enter")
        self.assertTrue(a.bad, "one that is there is not written over")


if __name__ == "__main__":
    unittest.main()
