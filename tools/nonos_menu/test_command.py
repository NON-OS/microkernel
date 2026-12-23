# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The command make menu starts, on this tree: a page as text, the questions
where there is no screen, and that what it saved is what make reads."""

import os
import pty
import select
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

from nonos_config import boots, file
from nonos_menu import sample

ROOT = str(sample.ROOT)
TOOL = os.path.join(ROOT, "tools/nonos-menu")
NAMES = {f.name: f.make for f in boots.FIELDS}
SET = dict(smp="3", iommu="amd", gpu="bga", mem="12G", tpm="tis", net="isolated", capture="on", data="nvme", blank="40",
           screen="1600x900", packages="target/p.img", models="target/m.img")


class Case(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir, self.path = d.name, os.path.join(d.name, "cfg")


class Doors(Case):
    def run_(self, *argv, stdin=subprocess.DEVNULL, **env):
        env = dict(os.environ, NONOS_CONFIG_FILE=self.path, **env)
        return subprocess.run([sys.executable, TOOL, *argv], stdin=stdin, capture_output=True, text=True, cwd=self.dir, env=env, timeout=120,
                              check=False)

    def test_no_terminal_asks_in_lines_and_writes_nothing_unanswered(self):
        r = self.run_()
        self.assertEqual(r.returncode, 1)
        self.assertIn("Starting point", r.stdout)
        self.assertNotIn("\x1b", r.stdout + r.stderr)
        self.assertFalse(os.path.exists(self.path))

    def test_answers_on_a_pipe_are_taken(self):
        with open(os.path.join(self.dir, "answers"), "w+", encoding="utf-8") as f:
            f.write("3\n")
            f.seek(0)
            r = self.run_("--plain", stdin=f)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue(os.path.exists(self.path))

    def test_usage(self):
        for argv in (["--bogus"], ["--capture"], ["--capture", "80"], ["--capture", "80x24", "--page", "nope"]):
            self.assertEqual(self.run_(*argv).returncode, 64, argv)
        self.assertEqual(self.run_("--help").returncode, 0)

    def test_capture_prints_a_page_of_a_saved_choice(self):
        with open(self.path, "w", encoding="utf-8") as f:
            f.write(file.render(sample.app("Desktop").choice, sample.CAT))
        r = self.run_("--capture", "80x24", "--page", "security", NIX="no-such-nix", TERM="xterm", LANG="C.UTF-8", LC_ALL="", LC_CTYPE="")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(len(r.stdout.splitlines()), 24)
        for word in ("NØNOS", "Kernel proof", "Development key"):
            self.assertIn(word, r.stdout)

    def drive(self, term, first, key):
        """The output of the menu on a terminal of that kind, after `key`."""
        try:
            pid, fd = pty.fork()
        except OSError:
            self.skipTest("no pseudo-terminal in this sandbox")
        if pid == 0:
            os.environ.update(TERM=term, NONOS_CONFIG_FILE=self.path, NIX="no-such-nix", NO_COLOR="1")
            os.execv(sys.executable, [sys.executable, "-B", TOOL])
        out, sent, limit = b"", False, time.time() + 60
        while time.time() < limit:
            if select.select([fd], [], [], 0.2)[0]:
                try:
                    out += os.read(fd, 65536)
                except OSError:
                    break
            if not sent and first in out:
                os.write(fd, key)
                sent = True
        os.close(fd)
        return out.decode("utf-8", "replace"), os.waitstatus_to_exitcode(os.waitpid(pid, 0)[1])

    def test_it_opens_on_this_tree_and_leaves_without_writing(self):
        out, status = self.drive("xterm-256color", b"What are you building?", b"q")
        self.assertEqual(status, 0, out[-500:])
        self.assertTrue(out.rstrip().endswith("was not changed."), out[-200:])
        self.assertFalse(os.path.exists(self.path))

    def test_a_dumb_terminal_gets_the_questions(self):
        out, status = self.drive("dumb", b"Start from", b"\x04")
        self.assertIn("Starting point", out)
        self.assertNotIn("\x1b[", out)
        self.assertEqual(status, 1)


@unittest.skipUnless(shutil.which("make"), "the file is read by make")
class Reaches(Case):
    """What the menu saves is what the makefiles read, field by field."""

    def read(self, choice, words):
        with open(self.path, "w", encoding="utf-8") as f:
            f.write(file.render(choice, sample.CAT))
        r = subprocess.run(["make", "-s", "--no-print-directory", "--eval", f"tell: ; @echo '{words}'", "tell", f"NONOS_CONFIG_FILE={self.path}"],
                           cwd=ROOT, env=dict(os.environ, NONOS_IN_FLAKE="1"), capture_output=True, text=True, timeout=120, check=False)
        self.assertEqual(r.returncode, 0, r.stderr)
        return r.stdout.splitlines()[-1].split()

    def test_every_component_option_and_the_loader(self):
        a = sample.app("Everything")
        base = a.choice
        got = self.read(base, "$(NONOS_CUSTOM_SLUGS) | $(NONOS_CUSTOM_FEATURES)")
        self.assertEqual(set(got[:got.index("|")]), set(base.on))
        features = set(got[got.index("|") + 1].split(","))
        self.assertLessEqual({sample.CAT.metas[s].feature for s in base.on} - {""}, features)
        other = base.but(options=base.options ^ {"nonos-agentproof"}, loader="production", rollback="9")
        got = self.read(other, "$(NONOS_CUSTOM_FEATURES) $(NONOS_ROLLBACK_INDEX) $(BOOTLOADER_POLICY)")
        self.assertEqual("nonos-agentproof" in got[0].split(","), "nonos-agentproof" in other.options)
        self.assertEqual(got[1], "9")
        self.assertIn("production", " ".join(got[2:]))

    def test_every_field_of_a_start_reaches_the_command_that_starts_it(self):
        self.assertEqual(set(SET), set(NAMES))
        got = self.read(sample.app("Desktop").choice.but(**SET), "$(BOOT_TPM) $(BOOT_HW)")
        for name, value in SET.items():
            self.assertTrue([w for w in got if ("boot-net.pcap" if name == "capture" else value) in w], (name, got))


if __name__ == "__main__":
    unittest.main()
