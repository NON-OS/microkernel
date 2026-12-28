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

"""Each rule of what a target needs, on made-up facts; then every set of
facts at once, against the rules stated a second time as a table, so a rule
dropped or added in one place and not the other shows; then the command."""

import itertools
import os
import subprocess
import sys
import tempfile
import unittest
from dataclasses import replace
from unittest import mock

from nonos_need import (AGAIN_FREE_GB, BOOTS, BUILDS, CHECK_AGAIN_FREE_GB, FULL_IMAGE, GATE_FREE_GB, HOSTS,
                        LEAST_MEM_GB, NO_NIX, TARGETS, TEST_STAMP, Facts, found, gather, needs)
from nonos_need import facts as machine
from nonos_need.__main__ import busy

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GOOD = Facts(nix=True, git=True, kvm=True, free_gb=500, clean=True, config=True, full_image=True, test_image=True)


def missing(target, f, **kw):
    return [l for l in needs(target, f, **kw) if l.startswith("missing")]


class Rules(unittest.TestCase):
    def test_a_machine_with_everything_lacks_nothing(self):
        for t in TARGETS:
            self.assertEqual(needs(t, GOOD), [], t)

    def test_every_target_needs_nix_but_the_copy_to_a_stick_and_the_read_of_a_program(self):
        for t in NO_NIX:
            self.assertEqual(missing(t, replace(GOOD, nix=False)), [], t)
        for t in set(TARGETS) - set(NO_NIX):
            self.assertEqual(len(missing(t, replace(GOOD, nix=False))), 1, t)
            self.assertIn("missing nix", missing(t, replace(GOOD, nix=False))[0])

    def test_inspect_needs_llvm_objdump_and_says_how_to_install_it(self):
        self.assertEqual(missing("inspect", replace(GOOD, objdump=False, toolchain="nightly-2026-01-02")),
                         ["missing llvm-objdump of the pinned toolchain: make inspect reads the program with it; "
                          "rustup component add llvm-tools-preview --toolchain nightly-2026-01-02 installs it"])
        for t in set(TARGETS) - {"inspect"}:
            self.assertEqual(missing(t, replace(GOOD, objdump=False)), [], t)

    def test_image_needs_the_saved_choice_and_names_it(self):
        lines = missing("image", replace(GOOD, config=False), config_name="cfg/x")
        self.assertEqual(lines, ["missing cfg/x: make image builds what it describes; run make menu first"])
        self.assertEqual(missing("full", replace(GOOD, config=False)), [], "make full does not read it")

    def test_boot_full_needs_the_image_and_only_notes_kvm(self):
        self.assertIn(FULL_IMAGE, missing("boot-full", replace(GOOD, full_image=False))[0])
        lines = needs("boot-full", replace(GOOD, kvm=False))
        self.assertEqual(missing("boot-full", replace(GOOD, kvm=False)), [])
        self.assertEqual(len(lines), 1)
        self.assertTrue(lines[0].startswith("note"), lines)

    def test_the_gate_needs_kvm_git_a_clean_tree_and_its_disk(self):
        self.assertIn("/dev/kvm", missing("gate", replace(GOOD, kvm=False))[0])
        self.assertIn("missing git", missing("gate", replace(GOOD, git=False))[0])
        self.assertIn("clean checkout", missing("gate", replace(GOOD, clean=False))[0])
        self.assertEqual(missing("gate", replace(GOOD, free_gb=GATE_FREE_GB)), [], "the floor itself is enough")
        self.assertEqual(missing("gate", replace(GOOD, free_gb=GATE_FREE_GB - 1)),
                         [f"missing disk: {GATE_FREE_GB - 1} GB free, the gate needs {GATE_FREE_GB} GB"])
        self.assertEqual(missing("gate", replace(GOOD, free_gb=10), min_free_gb=5), [])

    def test_the_test_rows_need_the_stamped_test_image_and_only_note_kvm(self):
        self.assertEqual(missing("test-rows", replace(GOOD, test_image=False)),
                         [f"missing {TEST_STAMP}: run make test-image first"])
        self.assertEqual(missing("test-rows", replace(GOOD, kvm=False)), [])
        self.assertTrue(needs("test-rows", replace(GOOD, kvm=False))[0].startswith("note"))
        self.assertEqual(missing("test-image", replace(GOOD, test_image=False, full_image=False)), [])

    def test_a_first_build_needs_its_disk_and_the_next_one_little(self):
        first = replace(GOOD, full_image=False, test_image=False)
        for t, gb in BUILDS.items():
            self.assertEqual(missing(t, replace(first, free_gb=gb)), [], (t, "the floor itself is enough"))
            again = CHECK_AGAIN_FREE_GB if t == "check" else AGAIN_FREE_GB
            self.assertEqual(missing(t, replace(GOOD, free_gb=again, built=True)), [], t)
            self.assertEqual(len(missing(t, replace(GOOD, free_gb=again - 1, built=True))), 1, t)
            for fact, where in (("free_gb", "the checkout"), ("store_gb", "/nix"), ("windows_gb", "Windows drive")):
                line, = missing(t, replace(first, **{fact: gb - 1}))
                self.assertIn(f"missing disk: {gb - 1} GB free", line, (t, fact))
                self.assertIn(where, line, (t, fact))
            self.assertEqual(missing(t, replace(first, free_gb=1), least_gb=0), [], t)
        self.assertGreater(BUILDS["check"], BUILDS["build"])

    def test_make_full_asks_for_its_language_images_beside_the_build(self):
        f = replace(GOOD, full_image=False, languages_mb=2201)
        gb = BUILDS["full"] + 3
        self.assertEqual(missing("full", replace(f, free_gb=gb)), [])
        line, = missing("full", replace(f, free_gb=gb - 1))
        self.assertIn(f"make full fills up to {gb} GB", line)
        self.assertEqual(missing("test-image", replace(f, free_gb=BUILDS["test-image"])), [], "the test image carries none")

    def test_the_image_of_another_profile_does_not_make_a_twin_small(self):
        for t, image in (("full", "full_image"), ("test-image", "test_image")):
            f = replace(GOOD, built=True, **{image: False}, free_gb=AGAIN_FREE_GB)
            line, = missing(t, f)
            self.assertIn(f"fills up to {BUILDS[t]} GB", line, t)
            self.assertEqual(missing(t, replace(f, **{image: True})), [], t)

    def test_the_language_images_are_read_from_their_pins(self):
        from nonos_dev_image import medium
        root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        mb = machine.languages_mb(root)
        laid = -(-2 * sum(f.size for f in medium.wanted(root)) // 1_000_000)
        self.assertGreaterEqual(mb, laid)
        self.assertLessEqual(mb, laid + sum(m for _, m in medium.MAKING.values()))
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(machine.languages_mb(d), 0, "a tree that pins none asks for none")

    def test_little_memory_stops_a_build_and_some_is_noted(self):
        for t in BUILDS:
            self.assertIn("missing memory: 3 GB", missing(t, replace(GOOD, mem_gb=LEAST_MEM_GB - 1))[0])
            self.assertEqual(missing(t, replace(GOOD, mem_gb=LEAST_MEM_GB)), [])
            self.assertIn("JOBS=1", needs(t, replace(GOOD, mem_gb=7))[0])
            self.assertEqual(needs(t, replace(GOOD, mem_gb=8)), [])

    def test_a_host_the_flake_has_no_system_for_can_do_nothing(self):
        for t in TARGETS:
            for host in HOSTS:
                self.assertNotIn("a host", " ".join(missing(t, replace(GOOD, host=host))))
            self.assertIn("this is Darwin-x86_64", missing(t, replace(GOOD, host="Darwin-x86_64"))[0])

    def test_kvm_counts_on_an_x86_64_host_alone(self):
        for host, why in (("Darwin-arm64", "Apple silicon"), ("Linux-aarch64", "aarch64 guests only")):
            for t in BOOTS:
                self.assertIn(why, needs(t, replace(GOOD, host=host))[0], (t, host))
                self.assertEqual(missing(t, replace(GOOD, host=host)), [], (t, host))
            self.assertIn("/dev/kvm", missing("gate", replace(GOOD, host=host))[0])
            self.assertEqual(needs("build", replace(GOOD, host=host)), [])

    def test_a_guest_larger_than_the_machine_is_noted_but_for_the_small_one(self):
        self.assertIn("--mem 4G", needs("boot", replace(GOOD, mem_gb=8))[0])
        self.assertEqual(needs("boot", replace(GOOD, mem_gb=9)), [])
        self.assertEqual(needs("boot-image", replace(GOOD, mem_gb=8)), [])

    def test_a_stick_is_written_where_the_disks_are_seen(self):
        for f in (replace(GOOD, wsl=True), replace(GOOD, container=True)):
            self.assertIn("USB disk", missing("usb", f)[0])
            self.assertEqual(missing("build", f), [])

    def test_a_space_stops_the_lane_make_itself_builds_and_no_other(self):
        for t in TARGETS:
            self.assertEqual(len(missing(t, replace(GOOD, space_in_path=True))), int(t == "image"), t)

    def test_a_checkout_on_a_windows_drive_is_noted(self):
        self.assertIn("inside WSL2", needs("build", replace(GOOD, wsl=True, windows_files=True))[0])

    def test_what_another_target_makes_names_it(self):
        for t, fact, first in (("boot-image", "own_image", "make image"), ("dev-boot", "dev_image", "make dev-image"),
                               ("boot", "sealed_image", "make seal"), ("usb", "sealed_image", "make seal")):
            self.assertIn(first, missing(t, replace(GOOD, **{fact: False}))[0])
        for t in ("boot", "usb"):
            self.assertIn("release keys", missing(t, replace(GOOD, sealed_image=False))[0])

    def test_missing_lines_come_before_notes(self):
        lines = needs("boot-full", replace(GOOD, kvm=False, full_image=False, nix=False))
        kinds = [l.split()[0] for l in lines]
        self.assertEqual(kinds, sorted(kinds, key=lambda k: k != "missing"))

    def test_the_seal_names_each_file_of_the_stick_tier_it_lacks_with_its_size_and_sha256(self):
        from nonos_qwen_tier import stick
        rel, size, digest = stick.files()[0]
        f = replace(GOOD, stick_wanting=((rel, size, digest),))
        self.assertEqual(needs("seal", f), [f"missing {stick.line(rel, size, digest)}"])
        said = needs("seal", f)[0]
        for words in (rel, f"{size} bytes", f"sha256 {digest}", "fetches nothing once it starts",
                      "python3 tools/nonos-qwen-tier.py fetch qwen3-0.6b --dir target/models/files"):
            self.assertIn(words, said)
        self.assertEqual(needs("seal", GOOD), [])
        for t in TARGETS:
            if t != "seal":
                self.assertEqual(needs(t, f), needs(t, GOOD), t)

    def test_an_unknown_target_is_refused(self):
        with self.assertRaises(ValueError):
            needs("polish", GOOD)


# The same rules once more, as a table: target -> the facts whose absence stops it.
STOPS = {
    "build": {"nix", "checkout", "disk"},
    "check": {"nix", "checkout", "disk"},
    "image": {"nix", "checkout", "disk", "config"},
    "dev-image": {"nix", "checkout", "disk"},
    "full": {"nix", "checkout", "disk"},
    "test-image": {"nix", "checkout", "disk"},
    "twice": {"nix", "checkout", "disk"},
    "selftest": {"nix", "checkout", "disk"},
    "seal": {"nix", "checkout", "disk"},
    "boot": {"nix", "sealed_image"},
    "dev-boot": {"nix", "dev_image"},
    "boot-full": {"nix", "full_image"},
    "boot-image": {"nix", "own_image"},
    "test-rows": {"nix", "test_image"},
    "gate": {"nix", "kvm", "git", "clean", "disk"},
    "usb": {"sealed_image"},
    "inspect": {"objdump"},
}


class EveryFact(unittest.TestCase):
    def test_every_combination_stops_exactly_when_the_table_says(self):
        self.assertEqual(set(STOPS), set(TARGETS))
        bools = ("nix", "git", "kvm", "clean", "config", "full_image", "test_image", "own_image", "dev_image",
                 "sealed_image", "checkout", "objdump")
        for values in itertools.product((True, False), repeat=len(bools)):
            for free in (0, 10_000):
                f = Facts(free_gb=free, **dict(zip(bools, values)))
                absent = {b for b, v in zip(bools, values) if not v} | (set() if free else {"disk"})
                for t in TARGETS:
                    lines = needs(t, f)
                    want = absent & STOPS[t]
                    self.assertEqual(len([l for l in lines if l.startswith("missing")]), len(want), (t, f))
                    self.assertTrue(all(l.startswith(("missing ", "note ")) for l in lines), lines)
                    self.assertEqual(len(lines), len(set(lines)), "no line twice")


class Machine(unittest.TestCase):
    def test_a_lock_another_build_holds_is_busy_and_a_free_one_stays_taken(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "lock")
            with open(path, "w") as mine, open(path, "w") as other:
                self.assertFalse(busy(mine.fileno()))
                self.assertFalse(busy(mine.fileno()), "it is its own")
                self.assertTrue(busy(other.fileno()))
                with mock.patch.dict(os.environ, NONOS_IMAGE_LOCK="held"):
                    self.assertFalse(busy(other.fileno()), "the menu that started this make holds it")
                self.assertFalse(busy(9999), "what cannot be locked stops no build")

    def test_gather_reads_the_files_it_is_pointed_at(self):
        with tempfile.TemporaryDirectory() as d:
            cfg = os.path.join(d, "cfg")
            f = gather(d, cfg, kvm_dev=os.path.join(d, "kvm"))
            self.assertEqual((f.config, f.kvm, f.full_image, f.test_image, f.clean), (False, False, False, False, True))
            open(cfg, "w").close()
            open(os.path.join(d, "kvm"), "w").close()
            os.makedirs(os.path.dirname(os.path.join(d, FULL_IMAGE)))
            open(os.path.join(d, FULL_IMAGE), "w").close()
            os.makedirs(os.path.dirname(os.path.join(d, TEST_STAMP)), exist_ok=True)
            open(os.path.join(d, TEST_STAMP), "w").close()
            f = gather(d, cfg, kvm_dev=os.path.join(d, "kvm"))
            self.assertEqual((f.config, f.kvm, f.full_image, f.test_image), (True, True, True, True))
            self.assertGreaterEqual(f.free_gb, 0)

    def test_the_stick_tier_is_read_whole_for_the_seal_and_by_size_else(self):
        import hashlib
        from nonos_qwen_tier import stick
        with tempfile.TemporaryDirectory() as d:
            cfg = os.path.join(d, "cfg")
            body = b"qwen"
            spec = [("target/models/files/q.gguf", len(body), hashlib.sha256(body).hexdigest())]
            path = os.path.join(d, spec[0][0])
            with mock.patch.object(stick, "files", lambda tier=stick.TIER: spec):
                self.assertEqual(gather(d, cfg).stick_wanting, tuple(spec), "absent")
                os.makedirs(os.path.dirname(path))
                with open(path, "wb") as fh:
                    fh.write(b"xx")
                self.assertEqual(gather(d, cfg).stick_wanting, tuple(spec), "a part of it")
                with open(path, "wb") as fh:
                    fh.write(b"xxxx")
                self.assertEqual(gather(d, cfg).stick_wanting, (), "the size alone, outside the seal")
                self.assertEqual(gather(d, cfg, deep=True).stick_wanting, tuple(spec), "another sha256")
                with open(path, "wb") as fh:
                    fh.write(body)
                self.assertEqual(gather(d, cfg, deep=True).stick_wanting, ())

    def test_only_the_seal_reads_the_stick_tier_whole(self):
        from nonos_need import __main__ as cli
        asked = []

        def gather_(*a, **kw):
            asked.append(kw.get("deep"))
            return GOOD
        with mock.patch.object(cli, "gather", gather_), mock.patch("sys.stdout"):
            cli.main(["seal"])
            cli.main(["image"])
        self.assertEqual(asked, [True, False])

    def test_an_earlier_build_and_each_image_are_found_where_make_leaves_them(self):
        for rel, facts in (("result", {"built"}), ("target/dev/tree/target/release/qemu-dev/nonos.img", {"built", "dev_image"}),
                           ("target/esp/EFI/nonos/kernel.bin", {"built", "own_image"}),
                           ("target/release/default/nonos.img", {"sealed_image"})):
            with tempfile.TemporaryDirectory() as d:
                os.makedirs(os.path.dirname(os.path.join(d, rel)), exist_ok=True)
                open(os.path.join(d, rel), "w").close()
                f = gather(d, os.path.join(d, "cfg"))
                there = {n for n in ("built", "dev_image", "own_image", "sealed_image") if getattr(f, n)}
                self.assertEqual(there, facts, rel)

    def test_this_machine_is_measured(self):
        with tempfile.TemporaryDirectory(prefix="with space ") as d:
            f = gather(d, os.path.join(d, "cfg"))
            self.assertTrue(f.space_in_path)
            self.assertTrue(1 <= f.mem_gb < 1 << 10, f.mem_gb)
            self.assertEqual(f.cores, os.cpu_count())
            self.assertEqual(machine.free_gb(os.path.join(d, "not/yet")), machine.free_gb(d))
            self.assertLess(f.store_gb, 1 << 20)

    def test_wsl2_is_known_by_its_kernel_and_its_drive_is_measured(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.object(machine, "WINDOWS_DRIVE", d):
            with mock.patch.object(machine, "in_wsl", return_value=True):
                f = gather(d, os.path.join(d, "cfg"))
                self.assertEqual((f.wsl, f.windows_gb), (True, machine.free_gb(d)))
                self.assertTrue(gather("/mnt/c/x", "cfg").windows_files)
            with mock.patch.object(machine, "in_wsl", return_value=False):
                f = gather(d, os.path.join(d, "cfg"))
            self.assertEqual((f.wsl, f.windows_gb, f.windows_files), (False, 1 << 20, False))
        with mock.patch("builtins.open", mock.mock_open(read_data="5.15.167.4-microsoft-standard-WSL2")):
            self.assertTrue(machine.in_wsl())
        with mock.patch("builtins.open", side_effect=OSError):
            self.assertFalse(machine.in_wsl())

    def test_a_shell_under_rosetta_is_apple_silicon(self):
        for said, want in (("1\n", "Darwin-arm64"), ("0\n", "Darwin-x86_64"), ("", "Darwin-x86_64")):
            with mock.patch("platform.system", return_value="Darwin"), \
                    mock.patch("platform.machine", return_value="x86_64"), \
                    mock.patch("subprocess.run", return_value=mock.Mock(stdout=said)):
                self.assertEqual(machine.host(), want)

    def test_the_nix_looked_for_is_the_one_make_runs(self):
        self.assertTrue(found(sys.executable + " -c pass"))
        self.assertTrue(found("sh -c 'echo handed over: nix'"))
        for command in ("/no/such/nix", "", "   ", "'unclosed"):
            self.assertFalse(found(command), command)
        with tempfile.TemporaryDirectory() as d:
            self.assertFalse(gather(d, os.path.join(d, "cfg"), nix="/no/such/nix").nix)
            self.assertTrue(gather(d, os.path.join(d, "cfg"), nix=f"{sys.executable} -c pass").nix)

    def test_the_command_reads_nix_from_make(self):
        with tempfile.TemporaryDirectory() as d:
            r = self.run_need("full", d, NIX="/no/such/nix")
            self.assertEqual(r.returncode, 2)
            self.assertIn("make full: missing nix", r.stdout)
            path = self.stand_ins(d, "git") + os.pathsep + os.environ["PATH"]
            r = self.run_need("full", d, NIX=f"{sys.executable} -c pass", NONOS_MIN_FREE_GB="0", PATH=path)
            self.assertEqual(r.returncode, 0, r.stdout)
            r = self.run_need("full", d, NIX=f"{sys.executable} -c pass", NONOS_MIN_FREE_GB="999999999", PATH=path)
            # A note of this machine's memory may stand between the two.
            lines = r.stdout.splitlines()
            disk = [i for i, l in enumerate(lines) if l.endswith("make full fills up to 999999999 GB")]
            self.assertEqual(len(disk), 1, r.stdout)
            self.assertEqual(lines[-1], "make full: NONOS_MIN_FREE_GB=0 starts it all the same", r.stdout)
            self.assertLess(disk[0], len(lines) - 1)
            self.assertEqual(r.returncode, 2)

    def test_a_checkout_is_what_git_answers_for(self):
        with tempfile.TemporaryDirectory() as d:
            for code in (0, 1):
                path = self.stand_ins(d, "git", code=code) + os.pathsep + os.environ["PATH"]
                with mock.patch.dict(os.environ, PATH=path):
                    f = gather(d, os.path.join(d, "cfg"))
                self.assertEqual((f.checkout, f.clean), (code == 0, True))
            with mock.patch.dict(os.environ, PATH="/nowhere"):
                self.assertFalse(gather(d, os.path.join(d, "cfg")).checkout)

    def stand_ins(self, d, *tools, code=0):
        """A directory below `d` of programs that only exit with `code`."""
        bin_dir = os.path.join(d, "bin")
        os.makedirs(bin_dir, exist_ok=True)
        for tool in tools:
            path = os.path.join(bin_dir, tool)
            with open(path, "w") as f:
                f.write(f"#!/bin/sh\nexit {code}\n")
            os.chmod(path, 0o755)
        return bin_dir

    def run_need(self, target, cwd, **env):
        e = dict(os.environ, **env)
        return subprocess.run([sys.executable, os.path.join(ROOT, "tools/nonos-need"), target], cwd=cwd,
                              env=e, capture_output=True, text=True, timeout=60)

    def test_the_command_names_each_line_and_exits_two_on_a_missing_one(self):
        with tempfile.TemporaryDirectory() as d:
            r = self.run_need("image", d, NONOS_CONFIG_FILE="nowhere.cfg")
            self.assertEqual(r.returncode, 2)
            self.assertIn("make image: missing nowhere.cfg", r.stdout)
            open(os.path.join(d, "here.cfg"), "w").close()
            r = self.run_need("image", d, NONOS_CONFIG_FILE="here.cfg")
            self.assertNotIn("missing here.cfg", r.stdout)
            r = self.run_need("gate", d, NONOS_GATE_MIN_FREE_GB="999999999", KVM_DEV=os.path.join(d, "here.cfg"))
            self.assertIn("the gate needs 999999999 GB", r.stdout)
            self.assertEqual(r.returncode, 2)

    def test_a_note_alone_lets_the_target_run(self):
        with tempfile.TemporaryDirectory() as d:
            bin_dir = self.stand_ins(d, "nix", "git")
            os.makedirs(os.path.dirname(os.path.join(d, FULL_IMAGE)))
            open(os.path.join(d, FULL_IMAGE), "w").close()
            r = self.run_need("boot-full", d, PATH=bin_dir + os.pathsep + os.environ["PATH"],
                              KVM_DEV=os.path.join(d, "no-kvm"))
            self.assertRegex(r.stdout.splitlines()[0], "make boot-full: note .*: the boot runs under TCG, many times slower")
            self.assertEqual(r.returncode, 0)

    def test_a_target_it_has_no_rules_for_is_a_usage_error(self):
        self.assertEqual(self.run_need("polish", ROOT).returncode, 64)


if __name__ == "__main__":
    unittest.main()
