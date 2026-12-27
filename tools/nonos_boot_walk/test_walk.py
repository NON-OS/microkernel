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
FIRST = ("[NONOS] Handoff OK\n" + SCREENS + "[INIT] spawned name=desktop_shell\n[SHELL] lock screen up\n"
         "[SHELL] lock screen: unlocked\n[LOG] [NONOS] Handoff OK\n"
         "[SHELL] power off asked: Power Off or Cancel\n[POWER] leave: driver.virtio_blk0 done\n")
AGAIN = "[NONOS] Handoff OK\n[SETUP] screen 1 of 14: keyboard\n[SETUP] screen 2 of 14: time zone\n"


def failed(first, off, again):
    return [what for what, state in verdict.verdicts(first, off, again) if state != verdict.OK]


def states(first, off, again):
    return dict(verdict.verdicts(first, off, again))


class Verdicts(unittest.TestCase):
    def test_a_walk_that_went_through_holds_every_verdict(self):
        self.assertEqual(failed(FIRST, True, AGAIN), [])

    def test_each_fault_planted_fails_its_verdict(self):
        cases = [
            (FIRST.replace("[SETUP] screen 9 of 14: privacy\n", ""), True, AGAIN, "setup walked"),
            (FIRST.replace("[SETUP] screen 14 of 14: review\n", "") + "[SETUP] screen 14 of 14: review\n",
             True, AGAIN, "the desktop opened"),
            (FIRST.replace("[SHELL] lock screen: unlocked\n", ""), True, AGAIN, "the desktop opened"),
            (FIRST.replace("[LOG] [NONOS] Handoff OK\n", "log Handoff\n[NONOS] Handoff OK\n"), True, AGAIN,
             "the Terminal ran"),
            ("[LOG] [NONOS] Handoff OK\n" + FIRST.replace("[LOG] [NONOS] Handoff OK\n", ""), True,
             AGAIN, "the Terminal ran"),
            (FIRST.replace("[SHELL] power off asked: Power Off or Cancel\n", ""), True, AGAIN, "the Power key asked"),
            (FIRST.replace("[POWER] leave: driver.virtio_blk0 done\n", ""), True, AGAIN, "power off went"),
            (FIRST, False, AGAIN, "powered itself off"),
            (FIRST, True, "", "ran setup again"),
            (FIRST, True, "[NONOS] Handoff OK\n[SETUP] screen 1 of 14: keyboard\n", "ran setup again"),
            (FIRST, True, "[NONOS] Handoff OK\n[SETUP] screen 2 of 14: time zone\n", "ran setup again"),
            (FIRST, True, AGAIN + "[SHELL] lock screen up\n", "opened no desktop"),
        ]
        for first, off, again, want in cases:
            with self.subTest(want=want):
                got = failed(first, off, again)
                self.assertTrue(got and all(want in g for g in got[:1]), got)


class NotRun(unittest.TestCase):
    """A verdict with nothing to check says not run: never ok, never a FAIL
    that blames what the walk never reached."""

    def test_a_boot_that_never_started_runs_none_of_its_verdicts(self):
        got = verdict.verdicts("", False, "")
        self.assertEqual({s for _, s in got}, {verdict.NOT_RUN})
        loader_only = "BdsDxe: loading Boot0001\nStarting\n" + SCREENS
        self.assertEqual({s for _, s in verdict.verdicts(loader_only, False, "")}, {verdict.NOT_RUN})

    def test_what_follows_the_first_failure_is_not_run(self):
        got = states(FIRST.replace("[SHELL] lock screen: unlocked\n", ""), True, AGAIN)
        self.assertEqual(got["setup walked by keys through every screen to its review"], verdict.OK)
        self.assertEqual(got["the desktop opened from its lock screen after setup"], verdict.FAIL)
        for what in ("the Terminal ran the command on the desktop", "the machine powered itself off"):
            self.assertEqual(got[what], verdict.NOT_RUN, what)

    def test_a_second_boot_that_reached_nothing_shows_no_kept_desktop(self):
        stuck = "[NONOS] Handoff OK\n[INIT] Starting\n"
        got = states(FIRST, True, stuck)
        self.assertEqual(got["the second boot opened no desktop kept from the first"], verdict.NOT_RUN)
        self.assertEqual(states(FIRST, True, AGAIN)["the second boot opened no desktop kept from the first"],
                         verdict.OK)
        never = states(FIRST, False, "")
        self.assertEqual(never["the second boot ran setup again, on its second screen by a key"], verdict.NOT_RUN)
        self.assertEqual(never["the second boot opened no desktop kept from the first"], verdict.NOT_RUN)

    def test_a_walk_passes_only_with_every_verdict_ok(self):
        self.assertTrue(verdict.passed(verdict.verdicts(FIRST, True, AGAIN)))
        self.assertFalse(verdict.passed(verdict.verdicts(FIRST, True, "[NONOS] Handoff OK\n")))
        self.assertFalse(verdict.passed([]))
        self.assertFalse(verdict.passed([("x", verdict.NOT_RUN)]))

    def test_the_kernel_line_counts_only_at_the_start_of_a_line(self):
        self.assertFalse(verdict.started("[LOG] [NONOS] Handoff OK\n"))
        self.assertTrue(verdict.started("x\n[NONOS] Handoff OK\n"))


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
        for path in (walk.FIRST, walk.TERMINAL, walk.OFF, walk.AGAIN):
            with self.subTest(path=path.name):
                self.assertEqual([s for s in steps(path) if s.partition(":")[0] in mouse], [])

    def test_setup_is_walked_by_its_screens_not_blind(self):
        self.assertIsNone(blind_setup(steps(walk.FIRST)))


class Stages(unittest.TestCase):
    """The stages of the first boot taken in order, the Terminal's again when
    its line does not come, and stuck.txt saying where a walk stopped."""

    def setUp(self):
        self.out = Path(tempfile.mkdtemp())
        self.serial = self.out / "serial.log"
        self.serial.write_text("[SHELL] lock screen: unlocked\n[INIT] something else\n")
        self.real = walk.run

    def tearDown(self):
        walk.run = self.real

    def drive(self, fails):
        """walk() over the first boot's stages, with each step taken as
        happening but those `fails` says did not: (the walk passed, the steps
        taken in order)."""
        taken = []

        def run(q, s, out, serial, film=None):
            taken.append(s)
            if fails(s, taken):
                (out / walk.STUCK).write_text("registers\n")
                return False
            return True
        walk.run = run
        return walk.walk(None, walk.FIRST, self.out, str(self.serial)), taken

    def test_the_terminal_is_taken_again_when_its_line_does_not_come(self):
        line = "then:[LOG] [NONOS] Handoff OK:120"
        ok, taken = self.drive(lambda s, t: s == line and t.count(line) == 1)
        self.assertTrue(ok)
        self.assertEqual(taken.count("key:ctrl+alt+t"), 2)
        self.assertEqual(taken[-1], "then:[POWER] leave::300")
        self.assertFalse((self.out / walk.STUCK).exists(), "the try that failed is not where it stopped")

    def test_a_walk_that_stops_names_the_step_the_screen_the_key_and_the_line(self):
        line = "then:[LOG] [NONOS] Handoff OK:120"
        ok, taken = self.drive(lambda s, t: s == line)
        self.assertFalse(ok)
        self.assertEqual(taken.count(line), 4)
        self.assertNotIn("key:power", taken)
        said = (self.out / walk.STUCK).read_text().splitlines()
        self.assertEqual(said[:5], [f"stopped at: {line}", "screen: [SHELL] lock screen: unlocked",
                                    "last key: key:ret", "last serial line: [INIT] something else",
                                    "registers"])

    def test_a_step_that_is_not_a_wait_stops_the_walk_where_it_is(self):
        ok, taken = self.drive(lambda s, t: s == "key:power")
        self.assertFalse(ok)
        self.assertEqual(taken[-1], "key:power")
        self.assertIn("last key: key:power", (self.out / walk.STUCK).read_text())

    def test_the_waits_of_an_emulated_machine_are_three_times_as_long(self):
        self.assertEqual(walk.slowed("wait:10", 3), "wait:30")
        self.assertEqual(walk.slowed("wait:0.5", 3), "wait:1.5")
        self.assertEqual(walk.slowed("then:[POWER] leave::300", 3), "then:[POWER] leave::900")
        self.assertEqual(walk.slowed("then:[SHELL] power off asked: Power Off or Cancel:300", 3),
                         "then:[SHELL] power off asked: Power Off or Cancel:900")
        self.assertEqual(walk.slowed("until:name=desktop_shell:1800", 3), "until:name=desktop_shell:5400")
        for same in ("key:ctrl+alt+t", "type:log Handoff", "shot:desktop", "then:[LOG] untimed"):
            self.assertEqual(walk.slowed(same, 3), same)

    def test_the_screen_is_the_last_line_that_names_one(self):
        self.assertEqual(verdict.screen(SCREENS + "[INIT] x\n"), "[SETUP] screen 14 of 14: review")
        self.assertIsNone(verdict.screen("[INIT] x\n"))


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
        self.assertEqual([p for _, p in calls], [walk.FIRST, walk.AGAIN])
        self.assertEqual(calls[0][0], Path("/i/nonos.img"))
        self.assertEqual(calls[1][0].name, "stick.img")
        self.assertFalse(left)

    def test_no_second_boot_when_the_first_never_powered_off(self):
        got, calls, _ = self.run_both(False)
        self.assertEqual(got, ("log", False, ""))
        self.assertEqual(len(calls), 1)


if __name__ == "__main__":
    unittest.main()
