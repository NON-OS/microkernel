# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the menu reads of the machine and the tree: the doctor facts by a
thread, the images and disks a stick can take, the targets that exist, and
the way out where there is no full screen."""

import os
import pty
import select
import subprocess
import sys
import tempfile
import time
import unittest

import nonos_need as need
from nonos_config.file import render
from nonos_doctor import FLAKE
from nonos_menu import disks, machine, targets
from nonos_menu.sample import CAT, START
from nonos_make_help import entries

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOL = os.path.join(ROOT, "tools/nonos-menu")


class Case(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir = d.name

    def write(self, path, text=""):
        path = os.path.join(self.dir, path)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        return path


class Targets(unittest.TestCase):
    def test_each_is_a_make_target_the_doctor_knows(self):
        there = {name for _, name, _ in entries(ROOT)[0]}
        for t in targets.ALL:
            self.assertIn(t.name, there)
            self.assertTrue(t.about and t.signs and t.keys, t.name)
            if t.name != "seal":
                self.assertIn(t.name, need.TARGETS)

    def test_only_seal_asks_for_the_release_keys(self):
        self.assertEqual([t.name for t in targets.ALL if t.signs == "needs the release keys"], ["seal"])


class Reader(Case):
    def read(self, nix, ask_flake=True):
        woken = []
        r = machine.Reader(self.dir, os.path.join(self.dir, ".nonos-config"), lambda: woken.append(1), nix, ask_flake)
        r.sites = []
        r.ask()
        r.thread.join(60)
        self.assertTrue(woken)
        return r

    def test_the_flake_is_asked_and_what_nix_says_is_kept(self):
        good = self.write("nix-good", "#!/bin/sh\nexit 0\n")
        bad = self.write("nix-bad", "#!/bin/sh\necho no flakes >&2\nexit 1\n")
        os.chmod(good, 0o755)
        os.chmod(bad, 0o755)
        r = self.read(good)
        self.assertIs(r.now.flake, True)
        self.assertIn(("ok", "nix reads the flake"), r.now.lines)
        r = self.read(bad)
        self.assertEqual((r.now.flake, r.now.said), (False, "no flakes"))
        self.assertIn(("no", "nix cannot read the flake"), r.now.lines)
        self.assertIn(FLAKE, " ".join(r.now.says("build")))
        r = self.read(bad, ask_flake=False)
        self.assertIsNone(r.now.flake)
        self.assertIn(("ok", "asking nix to read the flake"), r.now.lines)

    def test_closing_ends_a_nix_that_does_not_answer(self):
        slow = self.write("nix-slow", "#!/bin/sh\nexec sleep 600\n")
        os.chmod(slow, 0o755)
        r = machine.Reader(self.dir, os.path.join(self.dir, "x"), lambda: None, slow)
        r.sites = []
        r.ask()
        limit = time.time() + 30
        while r.process is None and time.time() < limit:
            time.sleep(0.01)
        r.close()
        r.thread.join(30)
        self.assertFalse(r.thread.is_alive())

    def test_an_image_to_write_makes_usb_ready(self):
        nix = self.write("nix", "#!/bin/sh\n")
        os.chmod(nix, 0o755)
        self.assertNotEqual(self.read(nix).now.state("usb"), "yes")
        self.write(disks.DEV_IMAGES + "/qemu-dev/nonos.img")
        self.assertEqual(self.read(nix).now.state("usb"), "yes")

    def test_which_choice_the_last_image_is_of(self):
        self.assertEqual(machine.built(self.dir), "")
        self.write("target/own-image.json", '{"config_sha256": "ab"}')
        self.assertEqual(machine.built(self.dir), "ab")
        self.write("target/own-image.json", "[]")
        self.assertEqual(machine.built(self.dir), "")


class Sticks(Case):
    def test_images_sealed_ones_first(self):
        for rel in (disks.DEV_IMAGES + "/qemu-dev/nonos.img", disks.OWN_STICK, disks.SEALED_IMAGES + "/standard/nonos.img"):
            self.write(rel)
        self.assertEqual([p.split("/")[-2] for p in disks.written(self.dir)], ["standard", "target", "qemu-dev"])

    def test_removable_disks_alone_with_their_size(self):
        for name, size, flag in (("sda", "1000", "0"), ("sdb", str(16 * 10 ** 9 // 512), "1"), ("sr0", "0", "1")):
            self.write(f"block/{name}/size", size + "\n")
            self.write(f"block/{name}/removable", flag + "\n")
        self.write("block/sdb/device/vendor", "ACME \n")
        self.write("block/sdb/device/model", "Stick\n")
        self.assertEqual(disks.removable(os.path.join(self.dir, "block"), "linux"), [("/dev/sdb", "ACME Stick, 16 GB")])


class Doors(Case):
    """The command itself, on this tree."""

    def run_(self, *argv, stdin=subprocess.DEVNULL, **env):
        env = dict(os.environ, NONOS_CONFIG_FILE=os.path.join(self.dir, "cfg"), **env)
        return subprocess.run([sys.executable, TOOL, *argv], stdin=stdin, capture_output=True, text=True, cwd=self.dir,
                              env=env, timeout=120, check=False)

    def test_no_terminal_asks_in_lines_and_writes_nothing_unanswered(self):
        r = self.run_()
        self.assertEqual(r.returncode, 1)
        self.assertIn("Starting point", r.stdout)
        self.assertNotIn("\x1b", r.stdout + r.stderr)
        self.assertFalse(os.path.exists(os.path.join(self.dir, "cfg")))

    def test_answers_on_a_pipe_are_taken(self):
        with open(self.write("answers", "3\n"), encoding="utf-8") as f:
            r = self.run_("--plain", stdin=f)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue(os.path.exists(os.path.join(self.dir, "cfg")))

    def test_usage(self):
        for argv in (["--bogus"], ["--capture"], ["--capture", "80"], ["--capture", "80x24", "--page", "nope"]):
            self.assertEqual(self.run_(*argv).returncode, 64, argv)
        self.assertEqual(self.run_("--help").returncode, 0)

    def test_capture_prints_a_page(self):
        self.write("cfg", render(START, CAT))
        r = self.run_("--capture", "80x24", "--page", "components", NIX="no-such-nix", TERM="xterm", LANG="C.UTF-8", LC_ALL="", LC_CTYPE="")
        self.assertEqual(r.returncode, 0, r.stderr)
        lines = r.stdout.splitlines()
        self.assertEqual(len(lines), 24)
        self.assertIn("NØNOS", lines[0])

    def drive(self, term):
        """The output of the menu on a terminal of that kind, after q."""
        try:
            pid, fd = pty.fork()
        except OSError:
            self.skipTest("no pseudo-terminal in this sandbox")
        if pid == 0:
            os.environ.update(TERM=term, NONOS_CONFIG_FILE=os.path.join(self.dir, "cfg"), NIX="no-such-nix")
            os.execv(sys.executable, [sys.executable, TOOL])
        out, sent, limit = b"", False, time.time() + 60
        while time.time() < limit:
            if select.select([fd], [], [], 0.2)[0]:
                try:
                    data = os.read(fd, 65536)
                except OSError:
                    break
                out += data
            if not sent and (b"quit" in out or b"Start from" in out):
                os.write(fd, b"q" if b"\x1b[" in out else b"\x04")
                sent = True
        os.close(fd)
        return out.decode("utf-8", "replace"), os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1])

    def test_it_opens_on_this_tree_and_leaves_without_writing(self):
        out, status = self.drive("xterm-256color")
        self.assertEqual(status, 0, out[-500:])
        self.assertTrue(out.rstrip().endswith("is not written"), out[-200:])
        self.assertFalse(os.path.exists(os.path.join(self.dir, "cfg")))

    def test_a_dumb_terminal_gets_the_questions(self):
        out, status = self.drive("dumb")
        self.assertIn("Starting point", out)
        self.assertNotIn("\x1b[", out)
        self.assertEqual(status, 1)


if __name__ == "__main__":
    unittest.main()
