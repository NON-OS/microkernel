# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The boot walk: its verdicts on a walk that went through and on each fault
planted in one, the first boot's steps driven against a machine that answers
keys as setup and the shell do and against a screen that takes no key, the
steps of both boots made of keys alone, and the second boot started only from
the stick the first left once it powered off."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_boot_walk import verdict, walk  # noqa: E402
from nonos_drive import step  # noqa: E402
from nonos_drive.test_steps_files import steps  # noqa: E402
from nonos_drive.test_then import Machine  # noqa: E402
from nonos_test_image.rows import blind_setup  # noqa: E402

SCREENS = "".join(f"[SETUP] screen {i} of 14: {n}\n" for i, n in enumerate(verdict.SCREENS, 1))
FIRST = (SCREENS + "[INIT] spawned name=desktop_shell\n[SHELL] lock screen up\n"
         "[SHELL] lock screen: unlocked\n[LOG] [    1.204] Handoff OK\n"
         "[POWER] leave: driver.virtio_blk0 done\n")
LOGIN = "[INIT] spawned name=desktop_shell\n[SHELL] lock screen up\n[SHELL] lock screen: unlocked\n"


def failed(first, off, login):
    return [what for what, held in verdict.verdicts(first, off, login) if not held]


class Verdicts(unittest.TestCase):
    def test_a_walk_that_went_through_holds_every_verdict(self):
        self.assertEqual(failed(FIRST, True, LOGIN), [])

    def test_each_fault_planted_fails_its_verdict(self):
        cases = [
            (FIRST.replace("[SETUP] screen 9 of 14: privacy\n", ""), True, LOGIN, "setup walked"),
            (FIRST.replace("[SETUP] screen 14 of 14: review\n", "") + "[SETUP] screen 14 of 14: review\n",
             True, LOGIN, "the desktop opened"),
            (FIRST.replace("[SHELL] lock screen: unlocked\n", ""), True, LOGIN, "the desktop opened"),
            (FIRST.replace("[LOG] [    1.204] Handoff OK\n", "log Handoff\nHandoff OK\n"), True, LOGIN,
             "the Terminal ran"),
            ("[LOG] [    1.204] Handoff OK\n" + FIRST.replace("[LOG] [    1.204] Handoff OK\n", ""), True,
             LOGIN, "the Terminal ran"),
            (FIRST.replace("[POWER] leave: driver.virtio_blk0 done\n", ""), True, LOGIN, "power off went"),
            (FIRST, False, LOGIN, "powered itself off"),
            (FIRST, True, "[SETUP] screen 1 of 14: keyboard\n" + LOGIN, "went past setup"),
            (FIRST, True, LOGIN.replace("[SHELL] lock screen up\n", ""), "came to the login"),
            (FIRST, True, LOGIN.replace("[SHELL] lock screen: unlocked\n", ""), "the login opened"),
            (FIRST, True, "[SHELL] lock screen: unlocked\n[SHELL] lock screen up\n", "the login opened"),
        ]
        for first, off, login, want in cases:
            with self.subTest(want=want):
                got = failed(first, off, login)
                self.assertTrue(got and all(want in g for g in got[:1]), got)


class Deaf(Machine):
    """A screen that takes no key: setup comes up and stays on its first screen."""

    def key(self, *keys, hold_ms=None):
        return {}


class Keys(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.serial = str(self.dir / "serial.log")
        Path(self.serial).write_text("")
        self.sleep, self.until = step.time.sleep, step.until
        step.time.sleep = lambda s: None
        step.BEGAN.clear()

    def tearDown(self):
        step.time.sleep = self.sleep
        step.until = self.until

    def drive(self, kind):
        """The first boot's steps up to the Terminal, against a machine of
        `kind` that boots as the first step begins, with every wait cut to
        none: (whether each happened, the machine)."""
        step.run(None, "wait:0", self.dir, self.serial)
        m = kind(self.serial)

        def until(serial, text, secs):
            start = step.size(serial)
            m.come()
            with open(serial, errors="replace") as f:
                f.seek(start)
                return text in f.read()
        step.until = until
        ss = steps(walk.FIRST)
        end = ss.index("key:esc", ss.index("until:name=desktop_shell:1800"))
        for s in ss[1:end]:
            if s.startswith(("then:", "until:")):
                s = s.rsplit(":", 1)[0] + ":0"
            if not step.run(m, s, self.dir, self.serial):
                return False, m
        return True, m

    def test_a_machine_that_answers_keys_comes_to_the_desktop(self):
        ok, m = self.drive(Machine)
        self.assertTrue(ok)
        self.assertEqual(m.state, "desktop")

    def test_a_screen_that_takes_no_key_fails_the_walk(self):
        ok, m = self.drive(Deaf)
        self.assertFalse(ok)
        self.assertEqual(m.screen, 0)
        self.assertIn("setup walked", failed(Path(self.serial).read_text(), False, "")[0])

    def test_both_boots_are_keys_alone(self):
        mouse = ("click", "press", "release", "move", "abs", "glide")
        for path in (walk.FIRST, walk.LOGIN):
            with self.subTest(path=path.name):
                self.assertEqual([s for s in steps(path) if s.partition(":")[0] in mouse], [])

    def test_setup_is_walked_by_its_screens_not_blind(self):
        self.assertIsNone(blind_setup(steps(walk.FIRST)))


class Both(unittest.TestCase):
    def run_both(self, off):
        calls = []

        def boot(image, state, out, path, then=None):
            calls.append((image, path))
            (state / "stick.img").write_text("left")
            return True, off, "log"
        real, walk.boot = walk.boot, boot
        try:
            with tempfile.TemporaryDirectory() as d:
                got = walk.both(Path("/i/nonos.img"), Path(d))
                left = (Path(d) / "state").exists()
            return got, calls, left
        finally:
            walk.boot = real

    def test_the_second_boot_takes_the_stick_the_first_left(self):
        got, calls, left = self.run_both(True)
        self.assertEqual(got, ("log", True, "log"))
        self.assertEqual([p for _, p in calls], [walk.FIRST, walk.LOGIN])
        self.assertEqual(calls[0][0], Path("/i/nonos.img"))
        self.assertEqual(calls[1][0].name, "stick.img")
        self.assertFalse(left)

    def test_no_second_boot_when_the_first_never_powered_off(self):
        got, calls, _ = self.run_both(False)
        self.assertEqual(got, ("log", False, ""))
        self.assertEqual(len(calls), 1)


if __name__ == "__main__":
    unittest.main()
