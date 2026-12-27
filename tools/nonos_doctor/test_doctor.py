# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The doctor: a line for each fact of the machine, on made-up facts; the
state of each target and the exit status that follows; then the command, with
a stand-in for nix, in words and as JSON."""

import json
import os
import socket
import subprocess
import sys
import tempfile
import unittest
from dataclasses import replace

from nonos_doctor import FLAKE, SHOWN, judge, machine_lines, port_free, status, text
from nonos_need import NO_NIX, TARGETS, Facts

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GOOD = Facts(nix=True, git=True, kvm=True, free_gb=500, clean=True, config=True, full_image=True, test_image=True)
FREE = {2222: True, 8080: True}


def level(word, f=GOOD, flake=True, ports=FREE):
    """The level and text of the one line that holds `word`."""
    (found,) = [(l, t) for l, t in machine_lines(f, flake, ports) if word in t]
    return found


class Machine(unittest.TestCase):
    def test_a_good_machine_is_all_ok(self):
        self.assertEqual({l for l, _ in machine_lines(GOOD, True, FREE)}, {"ok"})

    def test_what_stops_a_build_is_a_no(self):
        self.assertEqual(level("Darwin-x86_64", replace(GOOD, host="Darwin-x86_64"))[0], "no")
        self.assertEqual(level("nix", replace(GOOD, nix=False))[0], "no")
        self.assertEqual(level("flake", flake=False), ("no", "nix cannot read the flake"))

    def test_what_only_slows_it_is_a_note(self):
        self.assertEqual(level("QEMU emulates", replace(GOOD, kvm=False))[0], "note")
        self.assertEqual(level("QEMU emulates", replace(GOOD, host="Linux-aarch64"))[0], "note")
        self.assertEqual(level("7 GB of memory", replace(GOOD, mem_gb=7))[0], "note")
        self.assertEqual(level("20 GB free where /nix is", replace(GOOD, store_gb=20))[0], "note")
        self.assertEqual(level("20 GB free", replace(GOOD, free_gb=20, built=True))[0], "ok")

    def test_a_taken_port_is_named_and_a_free_one_is_not(self):
        self.assertEqual(level("port 8080 in use", ports={2222: True, 8080: False})[0], "note")
        self.assertNotIn("port", " ".join(t for _, t in machine_lines(GOOD, True, FREE)))

    def test_the_development_keys_are_said_to_be_there_or_not(self):
        self.assertEqual(level("development keys"),
                         ("ok", "development keys: none yet; make image makes them, to sign your own images"))
        self.assertEqual(level("development keys", replace(GOOD, own_keys=True)),
                         ("ok", "development keys: made, in .nonos-keys; make image signs your own images with them"))

    def test_wsl2_and_a_container_are_named(self):
        self.assertIn("Linux-x86_64 in WSL2", level("Linux", replace(GOOD, wsl=True)))
        self.assertIn("Linux-x86_64 in a container", level("Linux", replace(GOOD, container=True)))

    def test_a_listening_port_is_not_free(self):
        s = socket.socket()
        s.bind(("localhost", 0))
        s.listen(1)
        try:
            self.assertFalse(port_free(s.getsockname()[1]))
        finally:
            s.close()


class Targets(unittest.TestCase):
    def rep(self, f, flake=True):
        return {"machine": [], "nix_said": "", "flake": flake, "targets": {t: judge(t, f, flake) for t in TARGETS}}

    def test_each_state_and_its_exit_status(self):
        for f, state, code in ((GOOD, "yes", 0), (replace(GOOD, sealed_image=False), "first", 3),
                               (replace(GOOD, sealed_image=False, wsl=True), "no", 1)):
            rep = self.rep(f)
            self.assertEqual((rep["targets"]["usb"]["state"], status(rep, ["usb"])), (state, code))
        rep = self.rep(replace(GOOD, sealed_image=False, free_gb=1))
        self.assertEqual(status(rep, ["usb", "build"]), 1, "what the machine lacks outweighs what comes first")
        self.assertEqual(status(rep, ["dev-boot", "usb"]), 3)

    def test_a_flake_nix_cannot_read_stops_all_but_the_stick(self):
        rep = self.rep(GOOD, flake=False)
        for t in TARGETS:
            self.assertEqual(rep["targets"][t]["lacks"], [] if t in NO_NIX else [FLAKE], t)
        self.assertNotIn(FLAKE, judge("build", replace(GOOD, nix=False), False)["lacks"], "no nix is said once")

    def test_the_text_has_a_line_a_target_and_what_to_do(self):
        lines = text(self.rep(replace(GOOD, dev_image=False)))
        self.assertEqual([l.split()[1] for l in lines if l.startswith("make ")], list(SHOWN))
        self.assertIn("make dev-boot    first  a development image: run make dev-image first", lines)
        self.assertIn("make build       yes", lines)

    def test_notes_are_said_of_a_target_asked_for(self):
        rep = self.rep(replace(GOOD, kvm=False))
        self.assertNotIn("TCG", "\n".join(text(rep)))
        self.assertIn("TCG", "\n".join(text(rep, ["boot"])))


class Command(unittest.TestCase):
    def run_it(self, *args, nix="true", **env):
        with tempfile.TemporaryDirectory() as d:
            git = os.path.join(d, "git")
            with open(git, "w") as f:
                f.write("#!/bin/sh\nexit 0\n")
            os.chmod(git, 0o755)
            e = dict(os.environ, NIX=nix, NONOS_MIN_FREE_GB="0", PATH=d + os.pathsep + os.environ["PATH"], **env)
            return subprocess.run([sys.executable, os.path.join(ROOT, "tools/nonos-doctor"), *args], cwd=d, env=e,
                                  capture_output=True, text=True, timeout=60)

    def test_with_no_target_it_answers_for_build(self):
        r = self.run_it()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertTrue(r.stdout.endswith("This machine can build NONOS: make\n"))
        r = self.run_it(nix="/no/such/nix")
        self.assertEqual(r.returncode, 1)
        self.assertNotIn("This machine can build", r.stdout)

    def test_what_nix_said_is_shown_when_it_cannot_read_the_flake(self):
        r = self.run_it(nix="sh -c 'echo the reason >&2; exit 1'")
        self.assertEqual(r.returncode, 1)
        self.assertIn("nix cannot read the flake\n", r.stdout)
        self.assertIn("      the reason\n", r.stdout)

    def test_the_flags_of_a_flake_are_given_to_nix(self):
        r = self.run_it(nix="sh -c 'echo \"$*\" >&2; exit 1' nix")
        self.assertIn("--extra-experimental-features nix-command flakes flake metadata .", r.stdout)

    def test_the_json_holds_every_target_and_the_status_stays(self):
        r = self.run_it("--json", "image")
        rep = json.loads(r.stdout)
        self.assertEqual(r.returncode, 3)
        self.assertEqual(set(rep["targets"]), set(TARGETS))
        self.assertEqual(rep["targets"]["image"]["state"], "first")
        self.assertEqual(set(rep), {"host", "nix", "flake", "nix_said", "kvm", "free_gb", "memory_gb", "cpus", "wsl",
                                    "container", "machine", "targets"})

    def test_a_word_that_is_no_target_is_a_usage_error(self):
        self.assertEqual(self.run_it("bulid").returncode, 64)
        self.assertEqual(self.run_it("--yaml").returncode, 64)


if __name__ == "__main__":
    unittest.main()
