# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What each key does on each page, on the sample catalogue: the choice it
makes, what is asked before anything is lost, and the command it starts."""

import os
import tempfile
import unittest
from unittest import mock

from nonos_config import store
from nonos_config.file import load, render, write
from nonos_menu import disks
from nonos_menu.canvas import Canvas
from nonos_menu.draw import screen
from nonos_menu.loop import press
from nonos_menu.pages import run, start
from nonos_menu.pages.components import rows
from nonos_menu.pages.review import shell_lines
from nonos_menu.sample import CAT, START, app, machine


class Case(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir = d.name

    def app(self, **how):
        self.a = app(self.dir, **how)
        return self.a

    def keys(self, words):
        for key in words.split():
            press(self.a, " " if key == "space" else key)
        return self.a

    def on_disk(self):
        return load(self.a.path, CAT)[0]

    def pick(self, slug):
        """Open the components with the cursor on one of them."""
        self.keys("3")
        self.a.at["components"] = [s for _, s in rows(self.a)].index(slug)


class Components(Case):
    def test_space_turns_on_with_needs_and_off_and_u_goes_back(self):
        self.app()
        self.pick("browser")
        self.keys("space")
        self.assertEqual(self.a.choice.on - START.on, {"browser", "net-core", "driver-virtio-net"})
        self.assertIn("net-core", self.a.message)
        self.keys("u")
        self.assertEqual(self.a.choice, START)
        self.keys("u")
        self.assertIn("nothing to undo", self.a.message)

    def test_off_names_what_loses_its_need_and_a_required_one_stays(self):
        self.app(saved=START.but(on=START.on | {"browser", "net-core", "driver-virtio-net"}))
        self.pick("net-core")
        self.keys("space")
        self.assertIn("browser needs it", self.a.message)
        self.assertNotIn("net-core", self.a.choice.on)
        self.pick("vfs")
        self.keys("space")
        self.assertIn("vfs", self.a.choice.on)
        self.assertIn("required", self.a.message)

    def test_the_cursor_never_rests_on_a_heading(self):
        self.app()
        self.keys("3")
        for key in ["down"] * 25 + ["up"] * 30 + ["]", "]", "[", "end", "home", "pgdn", "pgup", "]"] * 2:
            press(self.a, key)
            self.assertIsNotNone(rows(self.a)[self.a.at["components"]][1], key)

    def test_search_follows_each_letter_and_escape_shows_all(self):
        self.app()
        self.keys("3 / U s b")
        self.assertEqual([s for _, s in rows(self.a) if s], ["driver-usb-hid", "driver-ehci", "driver-xhci"])
        self.keys("backspace backspace backspace")
        self.assertEqual(self.a.query, "")
        self.keys("q z z enter")
        self.assertEqual(rows(self.a), [])
        self.keys("down space f f")                # nothing found, nothing to do
        self.assertEqual(self.a.choice, START)
        self.keys("esc")
        self.assertEqual((self.a.query, self.a.only), ("", "all"))

    def test_the_filter_goes_through_on_off_and_changed(self):
        self.app()
        self.keys("3 f")
        self.assertEqual({s for _, s in rows(self.a) if s}, START.on)
        self.keys("f")
        self.assertEqual({s for _, s in rows(self.a) if s}, set(CAT.metas) - START.on, "the closed group opened too")
        self.keys("f")
        self.assertEqual(rows(self.a), [])
        self.a.turn("clock")
        self.assertEqual([s for _, s in rows(self.a) if s], ["clock"])

    def test_the_tests_are_closed_until_they_are_opened(self):
        self.app()
        self.keys("3 end")
        self.assertEqual(rows(self.a)[-2:], [("Tests and probes", None), ("Tests and probes", "")])
        self.keys("space")
        self.assertEqual(self.a.choice, START, "opening turns nothing on")
        self.assertEqual(rows(self.a)[-1], ("Tests and probes", "lab-probe"))
        self.keys("c")
        self.assertEqual(rows(self.a)[-1], ("Tests and probes", ""))
        self.keys("/ l a b - enter")
        self.assertEqual(rows(self.a), [("Tests and probes", None), ("Tests and probes", "lab-probe")])

    def test_a_permission_that_can_do_harm_is_marked_and_not_by_colour_alone(self):
        self.app()
        self.pick("browser")
        cv = Canvas(120, 36)
        screen(cv, self.a)
        self.assertTrue(any("It may       ! use the network" in line for line in cv.lines()))


class Values(Case):
    def test_the_machine_steps_types_and_refuses(self):
        self.app()
        self.keys("4 right")
        self.assertEqual(self.a.choice.smp, "8")
        self.keys("left left left left left left")
        self.assertEqual(self.a.choice.smp, "", "the first value is where it stops")
        self.keys("enter 1 2 enter")
        self.assertEqual(self.a.choice.smp, "12")
        self.keys("enter 9 9 9 enter")
        self.assertEqual((self.a.choice.smp, self.a.bad), ("12", True))
        self.keys("enter enter")
        self.assertEqual(self.a.choice.smp, "", "nothing typed is the default")
        self.keys("down right down space")
        self.assertEqual((self.a.choice.iommu, self.a.choice.gpu), ("intel", "gop"))

    def test_security(self):
        self.app()
        self.keys("5 space")
        self.assertEqual(self.a.choice, START)
        self.assertIn("always on", self.a.message)
        self.keys("down down 7 enter")
        self.assertEqual(self.a.choice.rollback, "7")
        self.keys("enter x enter")
        self.assertEqual((self.a.choice.rollback, self.a.bad), ("7", True))
        self.keys("down space down enter")
        self.assertEqual(self.a.choice.dev, {"unconfined-dma", "unremapped-interrupts"})
        self.keys("space")
        self.assertEqual(self.a.choice.dev, {"unconfined-dma"})

    def test_undo_goes_back_and_redo_forth_until_something_else_changes(self):
        self.app()
        self.keys("U")
        self.assertIn("nothing to bring back", self.a.message)
        self.a.turn("clock")
        self.keys("u U")
        self.assertIn("clock", self.a.choice.on)
        self.keys("u")
        self.a.turn("wasm")
        self.keys("U")
        self.assertNotIn("clock", self.a.choice.on)


class Mend(Case):
    def test_what_does_not_work_is_put_right_with_one_key(self):
        self.app(saved=START.but(on=START.on - {"compositor", "driver-bga"}))
        self.assertTrue(any("terminal does not work" in b.text for b in self.a.broken()))
        self.keys("6 f")
        self.assertEqual(self.a.broken(), [])
        self.assertLessEqual(START.on, self.a.choice.on)
        self.keys("f")
        self.assertIn("nothing to put right", self.a.message)


class Files(Case):
    def test_s_saves_and_the_page_says_so(self):
        self.app(saved=None)
        self.assertIsNone(self.a.saved)
        self.assertEqual(self.a.choice.on, CAT.seed("full"))
        self.keys("s")
        self.assertEqual(self.on_disk(), self.a.choice)
        self.assertFalse(self.a.unsaved)

    def test_a_file_that_cannot_be_written_is_said_and_the_choice_stays(self):
        self.app()
        os.chmod(self.a.path, 0o444)
        self.a.turn("clock")
        self.keys("s")
        self.assertTrue(self.a.bad and "read-only" in self.a.message)
        self.assertTrue(self.a.unsaved)
        self.keys("q s")
        self.assertFalse(self.a.quit, "a save that failed does not quit")

    def test_quit_asks_only_when_something_would_be_lost(self):
        self.app()
        self.keys("q")
        self.assertTrue(self.a.quit)
        self.app(saved=None)
        os.unlink(self.a.path)
        self.a.reload()
        self.keys("q")
        self.assertTrue(self.a.quit, "a choice nobody touched")
        self.app()
        self.a.turn("clock")
        self.keys("q x")
        self.assertTrue(self.a.asking and not self.a.quit)
        self.keys("esc")
        self.assertFalse(self.a.asking or self.a.quit)
        self.keys("q q")
        self.assertTrue(self.a.quit)
        self.assertEqual(self.on_disk(), START)
        self.a.quit = False
        self.keys("q s")
        self.assertTrue(self.a.quit)
        self.assertIn("clock", self.on_disk().on)

    def test_a_broken_file_opens_and_saving_puts_it_right(self):
        for text, said in (("NONOS_ATTES := 1\n", "no such setting"),
                           (render(START, CAT).replace("SMP := 4", "SMP := 999"), "from 1 to 256")):
            with open(os.path.join(self.dir, ".nonos-config"), "w", encoding="utf-8") as f:
                f.write(text)
            self.app()
            write(self.a.path, text)
            self.a.reload()
            self.assertIn(said, self.a.problems[0])
            self.assertIsNone(self.a.saved, "a file make image refuses is no saved choice")
            self.assertEqual(start.next_step(self.a)[0], "Look at your configuration")
            self.keys("s")
            self.assertEqual((self.a.problems, self.a.unsaved), ([], False))

    def test_a_name_is_written_once_and_taken_back(self):
        self.app()
        self.a.turn("clock")
        self.keys("w m i n e enter")
        self.assertEqual(store.names(self.dir), ["mine"])
        self.assertTrue(self.a.unsaved, "a name is not the file make image reads")
        self.keys("w m i n e enter")
        self.assertTrue(self.a.bad)
        self.keys("w M y enter")
        self.assertTrue(self.a.bad)
        self.a = app(self.dir, names=["mine"])
        self.keys("2 end enter")
        self.assertIn("clock", self.a.choice.on)

    def test_a_profile_takes_its_components_and_leaves_the_machine(self):
        self.app()
        self.keys("2 down enter")
        self.assertEqual(self.a.choice, START.but(on=CAT.seed("minimal"), options=CAT.seed_with("minimal")[0], loader=CAT.seed_with("minimal")[1]))

        self.keys("down down enter")
        self.assertEqual((self.a.choice.loader, self.a.choice.options), ("production", {"nonos-log-tail"}))


class Runs(Case):
    def row(self, name):
        self.keys("7")
        self.a.at["run"] = [t.name for t in run.ALL].index(name)
        self.keys("enter")

    def test_a_ready_target_is_the_make_command(self):
        self.app()
        self.row("image")
        self.assertEqual(self.a.action, (["make", "image"], "image"))

    def test_what_cannot_run_says_why(self):
        self.app(now=machine(nix=False))
        self.row("image")
        self.assertIsNone(self.a.action)
        self.assertIn("nix", self.a.message)

    def test_an_unsaved_choice_is_asked_about_first(self):
        self.app()
        self.a.turn("clock")
        self.row("image")
        self.assertIsNone(self.a.action)
        self.keys("esc enter n")
        self.assertEqual((self.a.action[1], self.on_disk()), ("image", START))
        self.a.action = None
        self.keys("enter s")
        self.assertEqual(self.a.action[1], "image")
        self.assertIn("clock", self.on_disk().on)

    def test_seal_is_never_started(self):
        self.app()
        self.row("seal")
        self.assertIsNone(self.a.action)
        self.assertIn("release keys", self.a.message)

    def test_usb_asks_for_the_image_and_the_disk_and_leaves_the_question_to_make(self):
        self.app(now=machine(sealed_image=True))
        with mock.patch.object(disks, "written", lambda root: ["a.img"]), mock.patch.object(disks, "removable", lambda: []):
            self.row("usb")
            self.keys("enter")
            self.assertIsNone(self.a.action)
            self.keys("enter")
            self.assertIsNone(self.a.action, "no disk, nothing started")
            self.row("usb")
            self.keys("enter / d e v / s d x enter")
        self.assertEqual(self.a.action[0], ["make", "usb", "DISK=/dev/sdx", "USB_IMG=a.img"])

    def test_the_review_saves_what_the_kernel_takes_and_stops_at_what_it_refuses(self):
        self.app()
        self.a.turn("clock")
        self.keys("6 enter")
        self.assertEqual((self.a.page, self.a.unsaved), (6, False))
        self.a.turn("net-raw")
        self.keys("6 enter")
        self.assertEqual((self.a.page, self.a.unsaved, self.a.bad), (5, True, True))


class NextStep(Case):
    def test_each_step_leads_to_the_next(self):
        a = self.app(saved=None)
        self.assertEqual(start.next_step(a)[0], "Choose a profile")
        self.keys("enter enter")
        self.assertEqual(start.next_step(a)[0], "Choose a profile")
        self.keys("s")
        self.assertEqual(start.next_step(a)[0], "Build your image")
        a.turn("clock")
        self.assertEqual(start.next_step(a)[0], "Review and save")
        a.choice = a.saved.but(on=a.saved.on | {"net-raw"})
        self.keys("s")
        self.assertEqual(start.next_step(a)[0], "Change what the kernel refuses")

    def test_a_built_image_is_booted_and_one_of_an_older_choice_built(self):
        from nonos_menu.machine import digest
        a = self.app()
        for sha, own, step in ((digest(a.path), True, "Boot your image"), ("0" * 64, True, "Build your image"),
                               (digest(a.path), False, "Build your image")):
            a = self.app(now=machine(sha, own_image=own))
            self.assertEqual(start.next_step(a)[0], step)

    def test_a_machine_that_cannot_build_comes_first(self):
        self.assertEqual(start.next_step(self.app(saved=None, now=machine(nix=False)))[0], "Make this machine ready")


class Frame(Case):
    def test_the_pages_go_round_and_help_closes_on_any_key(self):
        self.app()
        self.keys("backtab")
        self.assertEqual(self.a.page, 6)
        self.keys("tab tab 4")
        self.assertEqual(self.a.page, 3)
        self.keys("? 5")
        self.assertEqual((self.a.page, self.a.help), (3, False))

    def test_no_key_on_any_page_breaks_it(self):
        names = ["up", "down", "left", "right", "pgup", "pgdn", "home", "end", "enter", " ", "esc", "tab", "backspace", "ctrl-u",
                 "delete", "/", "f", "[", "]", "0", "w", "u", "r", "?", "é", "x"]
        for saved in (START, None):
            for page in range(7):
                self.app(saved=saved)
                self.a.open(page)
                for i in range(len(names) * 3):
                    press(self.a, names[(i * 7 + page) % len(names)])
                    self.a.action = None
                    screen(Canvas(80, 24), self.a)


class Commands(unittest.TestCase):
    def test_a_long_command_is_cut_as_a_shell_joins_it(self):
        text = "tool --seed full --remove " + ",".join(f"part-{n}" for n in range(40)) + " --boot-smp 8"
        for width in (30, 50, 76):
            lines = shell_lines(text, width)
            self.assertTrue(all(len(line) <= width for line in lines), lines)
            joined = "\n".join(lines).replace("\\\n", "")
            self.assertEqual(joined.split(), text.split(), width)


if __name__ == "__main__":
    unittest.main()
