# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the menu knows of a build, a computer and the past: the steps read from
the lines of the build, a build that is stopped, the record of what ran, the
devices of a computer, the images and the sticks."""

import dataclasses
import json
import os
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

from nonos_doctor import FLAKE
from nonos_menu import builder, devices, disks, machine, processes, record, runs, sample
from nonos_menu.facts.steps import STEPS, Steps, clock

LINES = ("make image: 40 features, no kernel guard refuses them", "Parts to build: 3", "Building app.clock capsule...",
         "Signing app.clock capsule manifest...", "Signing app.clock capsule manifest...", "Signing vfs capsule manifest...",
         "Signing policy capsule manifest...", "Building kernel (x86_64)", "Signing kernel (Ed25519)", "Packaging EFI System Partition",
         "Bootable image ready: target/esp")


class Case(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir = d.name

    def write(self, path, text="", mode=0o644):
        path = os.path.join(self.dir, path)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        os.chmod(path, mode)
        return path


class Progress(unittest.TestCase):
    def test_the_bar_moves_on_counted_steps_alone(self):
        now = [0]
        b = Steps({"app.clock": "Clock"}, now=lambda: now[0])
        shares = [b.share()]
        for line in LINES:
            now[0] += 100
            b.feed(line)
            shares.append(b.share())
        self.assertEqual(shares, sorted(shares))
        self.assertEqual(shares[2:4], [1 / 8, 1 / 8], "a part that begins is not one that is done")
        self.assertEqual(shares[4], shares[5], "a part signed twice counts once")
        self.assertLess(shares[-1], 1.0)
        now[0] += 10 ** 6
        self.assertEqual(b.share(), shares[-1], "time alone moves nothing")
        b.end(0)
        self.assertEqual(b.share(), 1.0)
        self.assertEqual({state for *_, state in b.rows()}, {"done"})

    def test_a_build_that_ends_badly_keeps_its_step(self):
        b = Steps(now=lambda: 0)
        for line in LINES[:7]:
            b.feed(line)
        was = b.share()
        b.end(2)
        self.assertEqual((b.share(), b.rows()[1][1:]), (was, ("3 of 3", "stopped")))
        self.assertEqual([s for *_, s in b.rows()[2:]], ["waiting"] * (len(STEPS) - 2))

    def test_no_number_is_shown_that_the_build_did_not_say(self):
        b = Steps(now=lambda: 0)
        b.feed("Building app.clock capsule...")
        self.assertEqual(b.rows()[1][1], "")

    def test_the_lines_are_those_the_makefiles_print(self):
        """Each mark the steps wait for is still printed by the build."""
        text = "".join((sample.ROOT / p).read_text(encoding="utf-8") for p in ("mk/20-build.mk", "nonos-mk/capsule.mk"))
        for words in ("Parts to build: ", "capsule...", "capsule manifest...", "Building kernel (", "Building UEFI bootloader", "Signing kernel (",
                      "Packaging EFI System Partition", "Bootable image ready", "Signed and attested "):
            self.assertIn(words, text)

    def test_time_reads_as_a_person_says_it(self):
        self.assertEqual([clock(s) for s in (0, 59.9, 60, 192, 3600, 3900)],
                         ["0 s", "59 s", "1 min 0 s", "3 min 12 s", "1 h 00 min", "1 h 05 min"])


class Build(Case):
    def run_(self, script):
        steps = Steps()
        b = builder.Builder([self.write("tool", "#!/bin/sh\n" + script, 0o755)], self.dir, steps, lambda: None)
        self.addCleanup(b.stop)
        return b, steps

    def test_its_lines_go_to_the_log_and_its_end_to_the_steps(self):
        b, steps = self.run_("echo out; echo err >&2; echo flags ${MAKEFLAGS:-none}; exit 3\n")
        b.thread.join(20)
        self.assertEqual((steps.status, steps.last), (3, ["out", "err", "flags none"]))
        with open(os.path.join(self.dir, builder.LOG), encoding="utf-8") as f:
            self.assertEqual(f.read(), "out\nerr\nflags none\n")

    def test_stopping_ends_every_process_of_it(self):
        b, steps = self.run_("sleep 600 &\necho $!\nwait\n")
        limit = time.time() + 20
        while not steps.last and time.time() < limit:
            time.sleep(0.01)
        b.stop()
        self.assertTrue(steps.stopped and steps.status)
        child = int(steps.last[0])
        while time.time() < limit:
            state = processes.state_of(child)
            if not state or state.startswith("Z"):
                break
            time.sleep(0.05)
        self.assertTrue(not state or state.startswith("Z"), state)

    def test_the_make_it_starts_is_told_who_holds_the_lock(self):
        b, steps = self.run_("echo lock ${NONOS_IMAGE_LOCK:-none}\n")
        b.thread.join(20)
        self.assertEqual(steps.last, ["lock held"])

    def test_two_menus_never_build_at_once(self):
        first, _ = self.run_("echo one; sleep 600\n")
        limit = time.time() + 20
        while not first.steps.last and time.time() < limit:
            time.sleep(0.01)
        _, steps = self.run_("echo two\n")
        self.assertEqual((steps.status, steps.last), (1, [builder.BUSY]))
        with open(os.path.join(self.dir, builder.LOG), encoding="utf-8") as f:
            self.assertEqual(f.read(), "one\n", "the log of the first is left alone")
        first.stop()
        last, steps = self.run_("echo two\n")
        last.thread.join(20)
        self.assertEqual((steps.status, steps.last), (0, ["two"]))

    def test_a_program_that_is_not_there_is_an_end(self):
        steps = Steps()
        builder.Builder(["/no/such/make"], self.dir, steps, lambda: None)
        self.assertEqual((steps.status, len(steps.last)), (127, 1))

    def test_a_disk_without_room_for_the_log_does_not_stop_it(self):
        if not os.path.exists("/dev/full"):
            self.skipTest("no full device here")
        steps = Steps()
        b = builder.Builder([self.write("tool", "#!/bin/sh\necho a; echo b\n", 0o755)], self.dir, steps, lambda: None, "/dev/full")
        b.thread.join(20)
        self.assertEqual((steps.status, steps.last), (0, ["a", "b"]))


class Record(Case):
    def test_only_what_ran_is_said_of_exactly_that_choice(self):
        a = sample.app("Desktop", root=self.dir)
        self.assertEqual(a.tested(), "")
        a.saved = a.choice
        runs.ended(a, 2)
        self.assertEqual(a.tested(), "", "a build that failed is none")
        runs.ended(a, 0)
        self.assertRegex(a.tested(), r"^Built on \d+ \w+ \d{4}$")
        a.choice = a.choice.but(smp="4", name="mine")
        self.assertRegex(a.tested(), "^Built", "the machine and the name are no part of the image")
        a.of = a.choice
        a.turn("clock")
        self.assertEqual(a.tested(), "")
        a.saved = a.choice
        runs.ended(a, 0)
        self.assertEqual(a.tested(), "", "a choice saved while another was built is not the one that was built")

    def test_a_record_somebody_damaged_or_that_has_no_room_is_no_error(self):
        for text in ("", "[]", '{"choices": 7}', '{"choices": {"k": 7}}', '{"choices": {"k": {"built": "soon"}}}'):
            self.write(record.FILE, text)
            self.assertEqual(record.says(self.dir, "k"), "")
        self.assertTrue(record.note(self.dir, "k", "opened"))
        self.assertIn("Opened in a window on", record.says(self.dir, "k"))
        self.assertEqual(os.listdir(os.path.join(self.dir, "target")), ["menu-record.json"])
        self.write("file")
        self.assertFalse(record.note(os.path.join(self.dir, "file"), "k", "built"))

    def test_the_oldest_are_forgotten(self):
        for i in range(record.KEPT + 5):
            record.note(self.dir, str(i), "built")
        with open(os.path.join(self.dir, record.FILE), encoding="utf-8") as f:
            self.assertEqual(len(json.load(f)["choices"]), record.KEPT)
        self.assertEqual(record.says(self.dir, "0"), "")


class Computer(Case):
    def pci(self, *some):
        for i, (vendor, device, code) in enumerate(some):
            for name, text in (("vendor", vendor), ("device", device), ("class", code)):
                self.write(f"pci/{i:02}/{name}", f"0x{text}\n")
        return devices.devices(str(sample.ROOT), sample.CAT, os.path.join(self.dir, "pci"))

    def test_each_device_names_its_driver_or_none(self):
        found = self.pci(("8086", "2922", "010601"), ("1234", "5678", "020000"), ("8086", "1237", "060000"))
        self.assertEqual([d.what for d in found], ["SATA disks", "Network card"], "a bridge needs no driver")
        self.assertIn("driver-ahci", found[0].slugs)
        self.assertEqual(found[1].slugs, ())
        self.assertIsNone(devices.devices(str(sample.ROOT), sample.CAT, "/no/such"))

    def test_only_these_drivers_keep_what_is_plugged_in_and_a_window(self):
        a = sample.app("Everything")
        found = self.pci(("8086", "2922", "010601"))
        c = devices.only(a.choice, sample.CAT, found)
        self.assertLess(len(c.on), len(a.choice.on))
        self.assertIn("driver-ahci", c.on)
        self.assertEqual({s for s in a.choice.on - c.on if sample.CAT.metas[s].group != "driver"}, set(), "no app is lost")
        plugged = {s for s in a.choice.on if sample.CAT.metas[s].provides[:1] in (("keyboard",), ("pointer",), ("usb-host",))}
        self.assertTrue(plugged)
        self.assertEqual(plugged - c.on, set(), "a keyboard and a stick may be plugged in later")
        a.choice = c
        self.assertEqual(runs.problem.problems(a), [], "and what is left works")

    def reader(self, nix, ask_flake=True):
        r = machine.Reader(self.dir, os.path.join(self.dir, ".nonos-config"), lambda: None, None, nix, ask_flake)
        r.sites = []
        r.ask()
        return r

    def test_the_flake_is_asked_and_what_nix_says_is_kept(self):
        for script, ask, flake, line in (("exit 0", True, True, ("ok", "nix reads the flake")),
                                         ("echo no flakes >&2; exit 1", True, False, ("no", "nix cannot read the flake")),
                                         ("exit 1", False, None, ("ok", "asking nix to read the flake"))):
            r = self.reader(self.write("nix", f"#!/bin/sh\n{script}\n", 0o755), ask)
            r.thread.join(60)
            self.assertIs(r.now.flake, flake)
            self.assertIn(line, r.now.lines)
            self.assertEqual(r.now.install[0][0][:4], "curl", "the command that installs Nix on this machine")
            if flake is False:
                self.assertEqual(r.now.said, "no flakes")
                self.assertIn(FLAKE, " ".join(r.now.says("build")))

    def test_leaving_ends_a_nix_that_does_not_answer(self):
        r = self.reader(self.write("slow", "#!/bin/sh\nexec sleep 600\n", 0o755))
        limit = time.time() + 30
        while r.process is None and time.time() < limit:
            time.sleep(0.01)
        r.close()
        r.thread.join(30)
        self.assertFalse(r.thread.is_alive())

    def test_an_image_there_is_can_be_written_the_sealed_ones_first(self):
        nix = self.write("nix", "#!/bin/sh\n", 0o755)
        for rel, last in ((disks.DEV_IMAGES + "/qemu-dev/nonos.img", "qemu-dev"), (disks.OWN_STICK, "target"),
                          (disks.SEALED_IMAGES + "/standard/nonos.img", "standard")):
            self.write(rel)
        # On this machine: WSL2 and a container see no USB disk, and say so.
        real = machine.need.gather
        plain = lambda *a, **k: dataclasses.replace(real(*a, **k), wsl=False, container=False)  # noqa: E731
        with mock.patch.object(machine.need, "gather", plain):
            r = self.reader(nix)
            r.thread.join(60)
        self.assertEqual(r.now.state("usb"), "yes")
        self.assertEqual([p.split("/")[-2] for p in disks.written(self.dir)], ["standard", "target", "qemu-dev"])

    def test_removable_disks_alone_with_their_size(self):
        for name, size, flag in (("sda", "1000", "0"), ("sdb", str(16 * 10 ** 9 // 512), "1"), ("sr0", "0", "1")):
            self.write(f"block/{name}/size", size + "\n")
            self.write(f"block/{name}/removable", flag + "\n")
        self.write("block/sdb/device/vendor", "ACME \n")
        self.write("block/sdb/device/model", "Stick\n")
        self.assertEqual(disks.removable(os.path.join(self.dir, "block"), "linux"), [("/dev/sdb", "ACME Stick, 16 GB")])


if __name__ == "__main__":
    unittest.main()
