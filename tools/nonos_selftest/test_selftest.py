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


"""The bounded boot, with stand-in commands; nothing here boots. Run
with python3 -m unittest discover -s tools/nonos_selftest -p 'test_*.py'."""

import os
import sys
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import boots, capsule_lane, watch  # noqa: E402

watch.POLL = 0.05


def alive(pid):
    """Running, not gone and not a zombie no parent has reaped yet."""
    try:
        with open(f"/proc/{pid}/stat") as f:
            return f.read().rsplit(")", 1)[1].split()[0] != "Z"
    except FileNotFoundError:
        return False


def script(body):
    return [sys.executable, "-c", body]


class Watch(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.log, self.pid = os.path.join(d.name, "boot.log"), os.path.join(d.name, "child.pid")

    def test_seen_then_settled_and_the_whole_group_stopped(self):
        # The command starts a child of its own, as make starts QEMU; both go.
        body = (f"import subprocess,sys,time; c=subprocess.Popen([sys.executable,'-c','import time; time.sleep(60)']);"
                f"open({self.pid!r},'w').write(str(c.pid)); open({self.log!r},'w').write('[ATTACK-FAULT] pid 4\\n');"
                "time.sleep(60)")
        t = time.monotonic()
        self.assertEqual(watch.run(script(body), self.log, [r"\[ATTACK-FAULT\]"], 0.3, 30), "seen")
        self.assertLess(time.monotonic() - t, 20)
        child = int(open(self.pid).read())
        time.sleep(0.2)
        self.assertFalse(alive(child), "the boot's child outlived it")

    def test_the_bound_ends_a_boot_that_never_shows_its_lines(self):
        self.assertEqual(watch.run(script("import time; time.sleep(60)"), self.log, ["never"], 0, 0.5), "bound")

    def test_a_command_that_ends_says_how(self):
        self.assertEqual(watch.run(script("raise SystemExit(3)"), self.log, [], 0, 10), "exited 3")
        self.assertEqual(watch.run(script("pass"), self.log, ["x"], 0, 10), "exited 0")

    def test_a_boot_that_cannot_finish_is_stopped_at_once_with_why(self):
        body = (f"import time; open({self.log!r},'w').write('[ATTACK-START] capsule pid 9\\n"
                f"[CAP-KILL] pid=9 capsule=test.attack syscall=MkMmioMap(0x1) allowlist=manifest:0x119\\n');"
                "time.sleep(60)")
        t = time.monotonic()
        how = watch.run(script(body), self.log, [r"\[ATTACK-FAULT\]"], 0, 30, fail=capsule_lane.attack_cut_short)
        self.assertTrue(how.startswith("failed: the kernel ended the attack capsule (pid 9) at MkMmioMap"), how)
        self.assertLess(time.monotonic() - t, 10, "not left to the bound")


class Clock:
    def __init__(self):
        self.t = 0.0

    def __call__(self):
        return self.t


class Stall(unittest.TestCase):
    """A run held behind one phase ends at once, naming where it stopped,
    instead of sitting in the whole budget of the boot."""

    START = "[ATTACK-START] capsule pid 12\n"

    def setUp(self):
        self.clock = Clock()
        self.stalled = capsule_lane.Stalled(self.clock)

    def at(self, t, body):
        self.clock.t = t
        return self.stalled(body)

    def test_attempts_that_keep_coming_never_stall(self):
        body = self.START
        for i in range(20):
            body += f"[ATTACK] cap-escape refused: try {i}\n"
            self.assertIsNone(self.at(i * (capsule_lane.BETWEEN - 1), body))

    def test_no_new_attempt_for_the_bound_names_the_last_one(self):
        body = self.START + "[ATTACK] cap-escape refused: a\n[ATTACK] deputy-escape asking the shell\n"
        self.assertIsNone(self.at(0, body))
        body += "[ANON] microdescs 5700\n"
        self.assertIsNone(self.at(capsule_lane.BETWEEN - 1, body), "other lines are not progress, but not yet")
        why = self.at(capsule_lane.BETWEEN, body)
        self.assertIn("stalled", why)
        self.assertIn("deputy-escape asking the shell", why)
        self.assertIn("[ANON] microdescs 5700", why)

    def test_a_boot_that_never_starts_the_suite_ends_too(self):
        body = "[BOOT] kernel\n[ANON] microdescs 100\n"
        self.assertIsNone(self.at(10, body))
        self.assertIsNone(self.at(10 + capsule_lane.BEFORE_START - 1, body))
        why = self.at(10 + capsule_lane.BEFORE_START, body)
        self.assertIn("no [ATTACK-START]", why)
        self.assertIn("microdescs 100", why)

    def test_an_empty_log_starts_no_clock(self):
        self.assertIsNone(self.at(0, ""))
        self.assertIsNone(self.at(10 * capsule_lane.BEFORE_START, ""))
        self.assertIsNone(self.at(10 * capsule_lane.BEFORE_START + 1, "[BOOT]\n"))

    def test_the_capsule_boot_carries_both_checks(self):
        (c,) = boots.plan(["capsule"], "/r", "o")
        self.assertIn("MkMmioMap", c.fail(self.START + "[CAP-KILL] pid=12 capsule=test.attack "
                                          "syscall=MkMmioMap(0x9) allowlist=manifest:0x119\n"))


class AttackCutShort(unittest.TestCase):
    START = "[ATTACK-START] capsule pid 12\n"

    def test_its_own_kill_before_done_is_the_reason(self):
        log = self.START + "[ATTACK] cap-escape refused: x\n[CAP-KILL] pid=12 capsule=test.attack syscall=MkMmioMap(0x9) allowlist=manifest:0x119\n"
        self.assertIn("MkMmioMap", capsule_lane.attack_cut_short(log))

    def test_another_pids_kill_is_not(self):
        log = self.START + "[CAP-KILL] pid=7 capsule=app.x syscall=MkMmioMap(0x9) allowlist=manifest:0x1\n"
        self.assertIsNone(capsule_lane.attack_cut_short(log))

    def test_a_kill_after_done_is_not(self):
        log = self.START + "[ATTACK-DONE] capsule\n[CAP-KILL] pid=12 capsule=test.attack syscall=MkKill(0x3) allowlist=manifest:0x119\n"
        self.assertIsNone(capsule_lane.attack_cut_short(log))

    def test_a_pid_that_only_starts_the_same_is_not_confused(self):
        log = self.START + "[CAP-KILL] pid=123 capsule=app.y syscall=MkMmioMap(0x9) allowlist=manifest:0x1\n"
        self.assertIsNone(capsule_lane.attack_cut_short(log))

    def test_nothing_yet_and_a_clean_run_are_not(self):
        self.assertIsNone(capsule_lane.attack_cut_short(""))
        self.assertIsNone(capsule_lane.attack_cut_short(self.START + "[ATTACK-DONE] capsule\n[ATTACK-FAULT] pid 12 writes address 0x0\n"))

    def test_a_panic_ends_every_boot(self):
        self.assertIn("panicked", capsule_lane.attack_cut_short("[PANIC] at src/x.rs\n"))
        self.assertIn("panicked", capsule_lane.attack_cut_short("KERNEL PANIC\n"))


if __name__ == "__main__":
    unittest.main()
