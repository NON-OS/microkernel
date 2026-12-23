# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The command that installs Nix, by what the machine is, as nixos.org/download
gives it for each system."""

import itertools
import os
import shlex
import tempfile
import unittest
from dataclasses import replace

from nonos_need import facts
from nonos_need.install import install_nix

LINUX = facts.Facts(nix=False, git=True, kvm=True, free_gb=500, clean=True, config=True, full_image=True, test_image=True)
MAC = replace(LINUX, host="Darwin-arm64", systemd=False)
FETCH = ["curl", "--proto", "=https", "--tlsv1.2", "-L", "https://nixos.org/nix/install"]


def typed(f):
    """The words a shell reads when both lines are pasted, (curl ..., sh ...)."""
    words = shlex.split("\n".join(install_nix(f)[0]).replace("\\\n", ""))
    return words[:words.index("|")], words[words.index("|") + 1:]


class Install(unittest.TestCase):
    def test_each_system_has_its_own_command(self):
        for f, sh in ((LINUX, ["sh", "-s", "--", "--daemon"]), (replace(LINUX, wsl=True), ["sh", "-s", "--", "--daemon"]),
                      (replace(LINUX, systemd=False), ["sh", "-s", "--", "--no-daemon"]),
                      (replace(LINUX, wsl=True, systemd=False), ["sh", "-s", "--", "--no-daemon"]),
                      (replace(LINUX, selinux=True), ["sh", "-s", "--", "--no-daemon"]), (MAC, ["sh"])):
            self.assertEqual(typed(f), (FETCH, sh), f)

    def test_the_page_says_why_this_one(self):
        for f, word in ((LINUX, "runs systemd"), (replace(LINUX, selinux=True), "SELinux is enforcing"), (MAC, "macOS 14.0"),
                        (replace(LINUX, wsl=True, systemd=False), "This WSL2 distribution runs without systemd"),
                        (replace(LINUX, container=True, systemd=False), "This container runs without systemd")):
            self.assertIn(word, install_nix(f)[1])
        self.assertNotIn("SELinux", install_nix(LINUX)[1])
        self.assertEqual(install_nix(replace(LINUX, host="MINGW64-x86_64")), ((), ""))

    def test_a_line_is_never_broken_by_the_page(self):
        for host, a, b, c in itertools.product(("Linux-x86_64", "Linux-aarch64", "Darwin-arm64"), *[(False, True)] * 3):
            first, second = install_nix(replace(LINUX, host=host, systemd=a, selinux=b, wsl=c))[0]
            self.assertLessEqual(max(len(first), len(second)), 62)
            self.assertTrue(first.endswith(" \\"))

    def test_selinux_is_read_from_the_kernel(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "enforce")
            self.assertFalse(facts.enforcing(path))
            for text, on in (("1", True), ("0", False), ("1\n", True)):
                with open(path, "w", encoding="ascii") as f:
                    f.write(text)
                self.assertEqual(facts.enforcing(path), on)

    def test_systemd_is_the_folder_it_makes(self):
        with tempfile.TemporaryDirectory() as d:
            was = facts.SYSTEMD
            try:
                for facts.SYSTEMD, on in ((d, True), (os.path.join(d, "none"), False)):
                    self.assertEqual(facts.gather(d, os.path.join(d, "c")).systemd, on)
            finally:
                facts.SYSTEMD = was


if __name__ == "__main__":
    unittest.main()
