# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The installer walks wait for the lines the installer says, never for a
clock: the boot it read and the keyboard it holds, then one Enter per screen
once that screen is said, the word only on Confirm, and how the write ended.
Every installer line they wait for is one capsule_install says
(src/install/said.rs), so a renamed line cannot leave a walk waiting."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SAID = ROOT / "userland/capsule_install/src/install/said.rs"
BUS = ROOT / "userland/nonos_blk_client/src/driver/bus.rs"
KEPT = ROOT / "tools/nonos_test_image/kept/install.steps"
FULL = ROOT / "tools/nonos_full_run/installer.steps"
SCREEN = re.compile(r"\[INSTALL\] screen (\d+): ([a-z ]+)")
CHOSEN = re.compile(r"\[INSTALL\] disk chosen: (\w+), ")


def steps(path):
    return [line for line in path.read_text().splitlines() if line and not line.startswith("#")]


class KeptInstall(unittest.TestCase):
    def test_each_key_waits_for_its_screen(self):
        s = steps(KEPT)
        review = s.index("then:[SETUP] screen 14 of 14: review:300")
        word = s.index("type:rget")
        walk = [x for x in s[review + 1:word] if x == "key:ret" or x.startswith("then:[INSTALL] screen")]
        self.assertEqual(walk, ["key:ret", "then:[INSTALL] screen 1: welcome:600",
                                "key:ret", "then:[INSTALL] screen 2: proofs:60",
                                "key:ret", "then:[INSTALL] screen 3: disks:120",
                                "key:ret", "then:[INSTALL] screen 4: confirm:120"])
        self.assertFalse([x for x in s[review:] if x.startswith("wait:")], "no key waits on a clock")
        held = s.index("logged:[INSTALL] keyboard: held:60")
        self.assertLess(held, s.index("key:ret", held), "no key before the keyboard is held")
        self.assertEqual(s[-1], "ends:[INSTALL] done: wrote |[INSTALL] failed after :3600")

    def test_lines_said_at_one_moment_are_not_waited_for_in_turn(self):
        """then: reads on from where the step before it began, so of lines
        the installer says together the third is already behind it."""
        for path in (KEPT, FULL):
            s = [x for x in steps(path) if "[INSTALL]" in x or x.startswith(("key:", "type:"))]
            for before, step in zip(s, s[1:]):
                with self.subTest(file=path.name, step=step):
                    self.assertFalse(before.startswith("then:") and step.startswith("then:"), step)

    def test_every_installer_line_waited_for_is_said(self):
        said = SAID.read_text()
        for path in (KEPT, FULL):
            for x in steps(path):
                text = x.partition(":")[2].rpartition(":")[0]
                for part in text.split("|"):
                    if not part.startswith("[INSTALL] "):
                        continue
                    with self.subTest(file=path.name, line=part):
                        screen, chosen = SCREEN.fullmatch(part), CHOSEN.fullmatch(part)
                        if screen:
                            self.assertTrue(f'({screen.group(1)}, "{screen.group(2)}")' in said, part)
                        elif chosen:
                            self.assertTrue('"[INSTALL] disk chosen: {}, ' in said, part)
                            self.assertTrue(f'=> b"{chosen.group(1)}",' in BUS.read_text(), part)
                        elif not part.startswith(("[INSTALL] done:", "[INSTALL] failed after")):
                            self.assertTrue(part in said, part)


if __name__ == "__main__":
    unittest.main()


class KeptStarts(unittest.TestCase):
    def test_the_tools_list_is_waited_for_after_toolchains_is_read(self):
        # The kernel reads the tools list the first time /toolchains is
        # read (src/fs/toolchains/list.rs, by vfs), not at boot: a start that
        # waits for its line before anything reads /toolchains waits for good.
        for name in ("first.steps", "second.steps"):
            s = steps(ROOT / "tools/nonos_test_image/kept" / name)
            told = s.index("logged:[TOOLS] tools list at LBA:60")
            read = next(i for i, x in enumerate(s) if x.startswith("type:") and "/toolchains" in x)
            self.assertLess(read, told, name)
            self.assertIn("until:[KEPT-TOOLS]:120", s[read:told], name)


class StickPull(unittest.TestCase):
    def test_the_pulled_stick_is_asked_before_its_loss_is_waited_for(self):
        # The block layer says the stick is gone on the first request it
        # answers as no disk, and the store is served from the loader's copy:
        # with nothing asking the disk, the line never came.
        s = steps(ROOT / "userland/usb_msc_proofs/boot/usb-data-pull.steps")
        pulled = s.index("unplug:lane-usb-stick")
        gone = s.index("then:[BLOCK] the disk the store is on stopped answering:120")
        asks = [x for x in s[pulled:gone] if x.startswith("type:") and "/toolchains" in x]
        self.assertTrue(asks, "a request reaches the pulled stick")
