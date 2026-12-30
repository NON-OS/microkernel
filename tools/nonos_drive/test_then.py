# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""`then:` reads from where the step before it began, so the line a key
brings about is met though it came while the key step still ran; and the
shared walk, driven by step.run against a machine that answers each key as
Setup and the shell do, meets every line it waits for."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SETUP_STARTS = tuple(f"{verb}:[SETUP-WIZARD] capsule spawned:1800" for verb in ("until", "then"))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402
from nonos_drive.test_steps_files import steps, steps_files  # noqa: E402

NAMES = ["keyboard", "time zone", "name", "host", "lock", "mode", "network", "route",
         "privacy", "appearance", "qwen", "apps", "local software", "review"]


class Machine:
    """Setup and the desktop shell as their code answers keys: each screen
    says its line as it comes up (screen_said.rs); the first Enter of the
    lock screen asks for the passphrase again, says so, and stays
    (lock/mod.rs, AGAIN_LINE);
    Down moves a choice on the same screen; the last Enter ends setup and
    the shell starts locked (lock/start.rs); Enter on it unlocks."""

    def __init__(self, serial):
        self.serial, self.screen, self.again, self.state = serial, 0, False, "setup"
        self.later = []
        self.say("[SETUP-WIZARD] capsule spawned")
        self.say("[SETUP] screen 1 of 14: keyboard")
        self.say("[SETUP] keyboard held")

    def come(self):
        """What the machine says some time after a key: the desktop starts
        a while after setup ends."""
        for line in self.later:
            self.say(line)
        self.later = []

    def say(self, line):
        with open(self.serial, "a") as f:
            f.write(line + "\n")

    def key(self, *keys, hold_ms=None):
        if keys != ("ret",) or self.state == "desktop":
            return {}
        if self.state == "locked":
            self.say("[SHELL] lock screen: unlocked")
            self.state = "desktop"
        elif self.screen == 4 and not self.again:
            self.again = True
            self.say("[SETUP] lock: type the passphrase again")
        elif self.screen == 13:
            self.later = ["[INIT] spawned name=desktop_shell", "[SHELL] lock screen up"]
            self.state = "locked"
        else:
            self.screen += 1
            self.say(f"[SETUP] screen {self.screen + 1} of 14: {NAMES[self.screen]}")
        return {}

    def type_text(self, text):
        pass

    def cmd(self, *a, **k):
        return {}

    def shot(self, path):
        Path(path).write_bytes(b"\x89PNG\r\n\x1a\n")
        return {}


class Then(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.serial = str(self.dir / "serial.log")
        Path(self.serial).write_text("")
        self.sleep, self.until = step.time.sleep, step.until
        step.time.sleep = lambda s: None

    def tearDown(self):
        step.time.sleep = self.sleep
        step.until = self.until

    def until_on(self, m):
        """until as steps.py has it, TEXT said after the step began, with
        the machine saying what comes later once the step has begun."""
        def until(serial, text, secs):
            start = step.size(serial)
            m.come()
            with open(serial, errors="replace") as f:
                f.seek(start)
                return text in f.read()
        return until

    def test_logged_meets_a_line_said_before_any_step(self):
        """A lease taken while setup runs comes before the step that waits
        for it; logged: reads the whole boot."""
        Path(self.serial).write_text("[NET-CORE] lease of the guest network\n")
        step.run(None, "wait:0", self.dir, self.serial)
        self.assertTrue(step.run(None, "logged:[NET-CORE] lease :1", self.dir, self.serial))
        self.assertFalse(step.then(self.serial, step.BEGAN[self.serial], "[NET-CORE] lease ", 0))

    def test_logged_reads_from_the_start_of_the_boot_and_no_further_back(self):
        Path(self.serial).write_text("[NET-CORE] bind: interface up on driver.virtio_net0\n")
        self.assertFalse(step.then(self.serial, 0, "[NET-CORE] lease ", 0))

    def test_a_line_said_during_the_step_before_is_met(self):
        step.run(None, "wait:0", self.dir, self.serial)
        Path(self.serial).write_text("[SETUP] screen 2 of 14: time zone\n")
        self.assertTrue(step.run(None, "then:screen 2 of 14:1", self.dir, self.serial))

    def test_a_line_said_before_the_step_before_is_not(self):
        Path(self.serial).write_text("[SETUP] screen 2 of 14: time zone\n")
        step.run(None, "wait:0", self.dir, self.serial)
        self.assertFalse(step.then(self.serial, step.BEGAN[self.serial], "screen 2 of 14", 0))

    def test_until_misses_what_then_meets(self):
        """The reason for then: until reads only what came after it began."""
        step.run(None, "wait:0", self.dir, self.serial)
        Path(self.serial).write_text("[SHELL] lock screen up\n")
        start = step.BEGAN[self.serial]
        self.assertFalse(step.until(self.serial, "lock screen up", 0))
        self.assertTrue(step.then(self.serial, start, "lock screen up", 0))

    def test_a_log_begun_again_is_read_from_its_start(self):
        Path(self.serial).write_text("x" * 100 + "\n")
        step.run(None, "wait:0", self.dir, self.serial)
        Path(self.serial).write_text("[SHELL] lock screen up\n")
        self.assertTrue(step.run(None, "then:lock screen up:1", self.dir, self.serial))

    def test_every_shared_walk_meets_each_line_it_waits_for(self):
        walked = 0
        benches = sorted(p for p in (ROOT / "benchmarks").rglob("*.steps") if "target" not in p.parts)
        for path in steps_files() + benches:
            ss = steps(path)
            # The walk to the installer (tools/nonos_test_image/kept/install.steps)
            # ends in its screens, not at the desktop.
            if "then:[SETUP] keyboard held:1800" not in ss or "until:name=desktop_shell:1800" not in ss:
                continue
            walked += 1
            end = ss.index("key:esc", ss.index("until:name=desktop_shell:1800"))
            with self.subTest(file=str(path.relative_to(ROOT))):
                # The walk's first step waits from power-on for the line
                # init says as Setup starts: it begins on an empty log, and
                # the machine boots while it waits.
                Path(self.serial).write_text("")
                step.BEGAN.clear()
                # A walk with waits ahead of it reads the line from where
                # the last of them began.
                first = next(i for i, s in enumerate(ss) if s in SETUP_STARTS)
                self.assertTrue(step.run(None, "wait:0", self.dir, self.serial))
                m = Machine(self.serial)
                step.until = self.until_on(m)
                for s in ss[first + 1:end]:
                    if s.startswith(("then:", "until:")):
                        s = s.rsplit(":", 1)[0] + ":0"
                    self.assertTrue(step.run(m, s, self.dir, self.serial), f"{path.name}: {s}")
                self.assertEqual(m.state, "desktop")
        self.assertGreater(walked, 50)


if __name__ == "__main__":
    unittest.main()


class Quiet:
    """A machine whose monitor answers nothing, for the dump a missed step
    takes."""

    def cmd(self, *a, **k):
        return {}

    def shot(self, path):
        return {}


class ThenAfterThen(unittest.TestCase):
    """A `then:` straight after another reads from where the line of the
    first ends: two lines a key brought about, both said while the key step
    ran, are each met. A `then:` read only from where the first began, past
    both, and the first-hour walk waited 1800 s for a desktop shell spawned
    32 lines after the consent its step before had found."""

    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.serial = str(self.dir / "serial.log")
        Path(self.serial).write_text("")
        for table in (step.BEGAN, step.LAST, step.THEN_END):
            table.pop(self.serial, None)

    def said(self, *lines):
        with open(self.serial, "a") as f:
            f.write("".join(line + "\n" for line in lines))

    def test_lines_a_key_brought_about_together_are_each_met(self):
        step.run(None, "wait:0", self.dir, self.serial)
        step.run(None, "wait:0", self.dir, self.serial)
        self.said("[SETUP] consent given again and kept on this disk",
                  "[SPAWN] name=desktop_shell pid=0x31")
        self.assertTrue(step.run(None, "then:[SETUP] consent given again:0", self.dir, self.serial))
        self.assertTrue(step.run(None, "then:name=desktop_shell:0", self.dir, self.serial))

    def test_a_line_said_before_the_one_the_step_before_met_is_still_not(self):
        step.run(None, "wait:0", self.dir, self.serial)
        step.run(None, "wait:0", self.dir, self.serial)
        self.said("[SPAWN] name=desktop_shell pid=0x31",
                  "[SETUP] consent given again and kept on this disk")
        self.assertTrue(step.run(None, "then:[SETUP] consent given again:0", self.dir, self.serial))
        self.assertFalse(step.take(Quiet(), "then:name=desktop_shell:0", self.dir, self.serial))

    def test_the_prelude_of_the_first_hour_meets_its_shell(self):
        prelude = ["then:[SETUP] keyboard held:0", "key:down", "wait:0", "key:ret",
                   "then:[SETUP] consent given again and kept on this disk:0",
                   "then:name=desktop_shell:0"]
        self.said("[SETUP] keyboard held")

        class Keys:
            def __init__(self, test):
                self.test, self.rets = test, 0

            def key(self, *keys, hold_ms=None):
                if keys == ("ret",):
                    self.test.said("[SETUP] consent given again and kept on this disk",
                                   "[SPAWN] name=desktop_shell pid=0x31")
                return {}

            def cmd(self, *a, **k):
                return {}

        q = Keys(self)
        self.assertTrue(all(step.take(q, s, self.dir, self.serial) for s in prelude))


class AfterAKey(unittest.TestCase):
    """`after:` straight after a key counts its line from where the key
    step began: a volume key said its level while the key step still ran,
    and an `after:` that counted it as there already waited 30 s and failed
    the row as if the key had been lost."""

    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.serial = str(self.dir / "serial.log")
        Path(self.serial).write_text("[SHELL] volume key: Volume 100%; said on screen\n")
        for table in (step.BEGAN, step.LAST, step.THEN_END):
            table.pop(self.serial, None)

    def key_saying(self, line):
        test = self

        class Keys(Quiet):
            def key(self, *keys, hold_ms=None):
                with open(test.serial, "a") as f:
                    f.write(line + "\n")
                return {}

        return Keys()

    def test_the_line_a_key_brought_about_while_its_step_ran_is_counted(self):
        q = self.key_saying("[SHELL] volume key: Volume 95%; said on screen")
        self.assertTrue(step.take(q, "wait:0", self.dir, self.serial))
        self.assertTrue(step.take(q, "key:volumedown", self.dir, self.serial))
        self.assertTrue(step.take(q, "after:[SHELL] volume key: Volume :1", self.dir, self.serial))

    def test_a_line_from_before_the_key_is_not_counted_as_its_answer(self):
        q = self.key_saying("[SHELL] something else")
        self.assertTrue(step.take(q, "wait:0", self.dir, self.serial))
        self.assertTrue(step.take(q, "key:volumedown", self.dir, self.serial))
        self.assertFalse(step.take(q, "after:[SHELL] volume key: Volume :1", self.dir, self.serial))

    def test_without_a_key_before_it_the_whole_log_is_counted_as_before(self):
        self.assertTrue(step.take(Quiet(), "wait:0", self.dir, self.serial))
        with open(self.serial, "a") as f:
            f.write("[SHELL] volume key: Volume 95%; said on screen\n")
        self.assertFalse(step.take(Quiet(), "after:[SHELL] volume key: Volume :1", self.dir, self.serial))
