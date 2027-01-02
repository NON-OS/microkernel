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

"""make image, full, boot-full and gate say what is missing on this machine
(tools/nonos-need) and stop, or else hand over to what does the work. Nix and
git are stand-ins on PATH, the files they check are pointed at files that do
or do not exist, and the work itself is an echo in every case (MAKE, GATE,
NIX), so nothing here builds, boots or runs the gate, even when a target is
wrong."""

import atexit
import fcntl
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from nonos_config import boots  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HANDED = "handed over:"
FULL_IMAGE = "target/dev/tree/target/release/standard-dev/nonos.img"
TEST_STAMP = "target/dev/test-image.json"
# Every target that builds or boots and asks tools/nonos-need first.
ASKING = ("build", "check", "image", "dev-image", "full", "test-image", "twice", "selftest", "selftest-linux", "boot",
          "dev-boot", "boot-full", "boot-image", "test-rows", "gate")


def stand_ins(tools=("nix", "git")):
    """A directory of programs that do nothing, named `tools`."""
    d = tempfile.mkdtemp()
    for tool in tools:
        path = os.path.join(d, tool)
        with open(path, "w") as f:
            f.write("#!/bin/sh\nexit 0\n")
        os.chmod(path, 0o755)
    return d


def configure(path, *args):
    """A saved choice at `path`, by the tool that writes them."""
    subprocess.run([sys.executable, os.path.join(ROOT, "tools/nonos-config"), *args], check=True, timeout=60,
                   env=dict(os.environ, NONOS_CONFIG_FILE=path), stdout=subprocess.DEVNULL)


# Where the records and facts of the images the stand-ins "build" go.
IMAGES = tempfile.mkdtemp(prefix="nonos-images-")
atexit.register(shutil.rmtree, IMAGES, True)


def make(*args, path=None):
    env = dict(os.environ)
    env.pop("NONOS_IN_FLAKE", None)
    env["NONOS_MIN_FREE_GB"] = "0"      # the disk of the machine the tests run on is its own
    env["NONOS_IMAGES"] = IMAGES        # the records of what a test "built" stay out of target/
    if path is not None:
        env["PATH"] = path
    cmd = ["make", "--no-print-directory", f"MAKE=echo {HANDED} make", f"GATE=echo {HANDED} gate",
           f"NIX=echo {HANDED} nix", f"ROWS=echo {HANDED} rows", f"OWN=echo {HANDED} own", *args]
    return subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=60)


@unittest.skipUnless(shutil.which("make"), "the targets are read by make")
class Targets(unittest.TestCase):
    def setUp(self):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        self.missing = os.path.join(d, "missing")
        self.there = os.path.join(d, "there")
        configure(self.there, "--seed", "minimal")
        bins = stand_ins()
        self.addCleanup(shutil.rmtree, bins)
        self.path = bins + os.pathsep + os.environ["PATH"]
        bare = stand_ins(("git",))
        self.addCleanup(shutil.rmtree, bare)
        # python3, make and a shell, linked one by one: their own directories
        # may hold a nix too.
        for tool in ("python3", "make", "sh", "uname", "mkdir", "tr", "wc", "grep", "sed"):
            os.symlink(shutil.which(tool), os.path.join(bare, tool))
        self.no_nix = bare

    def test_image_without_a_saved_choice_builds_the_desktop_and_says_why(self):
        r = make("image", f"NONOS_CONFIG_FILE={self.missing}", path=self.path)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn(f"make image: the Desktop goal of make menu, since FOR= names none and {self.missing} "
                      "is not there; make menu saves one", r.stderr)
        self.assertEqual([l for l in r.stdout.splitlines() if l.startswith(HANDED)],
                         [f"{HANDED} make --no-print-directory image NONOS_CONFIG_FILE=target/choices/desktop.config "
                          "FOR= NONOS_CHOSEN=1"])
        r = make("image", "FOR=nowhere", f"NONOS_CONFIG_FILE={self.missing}", path=self.path)
        self.assertEqual((r.returncode, HANDED in r.stdout), (2, False))
        self.assertIn("make image: FOR=nowhere is no goal, profile or saved choice; make image FOR=desktop", r.stderr)
        r = make("image", "FOR=everything", path=self.path)
        self.assertEqual([l for l in r.stdout.splitlines() if l.startswith(HANDED)],
                         [f"{HANDED} make --no-print-directory full NONOS_WORD=image"])

    def test_image_with_a_config_checks_builds_and_proves_it_in_that_order(self):
        r = make("image", f"NONOS_CONFIG_FILE={self.there}", path=self.path)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual([l for l in r.stdout.splitlines() if l.startswith(HANDED)],
                         [f"{HANDED} own check --config {self.there}",
                          f"{HANDED} make --no-print-directory nonos-mk-own-image",
                          f"{HANDED} own prove --config {self.there}"])

    def test_two_images_are_never_built_at_once(self):
        there = os.path.join(ROOT, "target/make-image.lock")
        os.makedirs(os.path.dirname(there), exist_ok=True)
        args = ("image", f"NONOS_CONFIG_FILE={self.there}")
        with open(there, "w", encoding="utf-8") as f:
            fcntl.flock(f, fcntl.LOCK_EX)
            r = make(*args, path=self.path)
            self.assertEqual((r.returncode, HANDED in r.stdout), (2, False), r.stdout)
            self.assertIn("another one builds in this checkout", r.stdout)
            with mock.patch.dict(os.environ, NONOS_IMAGE_LOCK="held"):
                self.assertEqual(make(*args, path=self.path).returncode, 0, "a menu that holds it for this make")
        # The recipe holds the lock to its end, and the make under it does not
        # pass it on to a server that stays.
        probe = "import fcntl,os,sys; f=open(sys.argv[1]); fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB)"
        r = make(*args, f"OWN=python3 -c '{probe}' {there} #", path=self.path)
        self.assertIn("BlockingIOError", r.stderr)
        r = make(*args, "MAKE=sh -c ': >&9' x", path=self.path)
        self.assertNotEqual(r.returncode, 0, "descriptor 9 is open below")
        self.assertEqual(make(*args, path=self.path).returncode, 0, "and gone with the one that failed")

    def test_image_the_kernel_would_refuse_is_never_built(self):
        refused = os.path.join(os.path.dirname(self.there), "refused")
        configure(refused, "--seed", "minimal", "--add", "net-raw")
        for tools in ((), ("CONFIG_TOOL=true", "OWN=python3 tools/nonos-own-image")):
            r = make("image", f"NONOS_CONFIG_FILE={refused}", *tools, path=self.path)
            self.assertNotEqual(r.returncode, 0, tools)
            self.assertIn("refused: nonos-lab-raw-net lets a capsule put hand-built packets on the wire", r.stdout)
            self.assertNotIn(HANDED, r.stdout)
        r = make("image", f"NONOS_CONFIG_FILE={self.there}", "OWN=false", path=self.path)
        self.assertNotIn(HANDED, r.stdout, "a check that fails stops the build")

    def test_a_setting_the_file_does_not_have_stops_the_build(self):
        with open(self.there, "a") as f:
            f.write("NONOS_ATTES := 0\n")
        r = make("image", f"NONOS_CONFIG_FILE={self.there}", path=self.path)
        self.assertNotEqual(r.returncode, 0)
        self.assertRegex(r.stderr, r"is not read: line \d+ is no plain setting\. tools/nonos-config --check says more")
        self.assertNotIn(HANDED, r.stdout)

    def test_each_target_without_nix_names_it_and_stops(self):
        for target in ASKING:
            r = make(target, f"NONOS_CONFIG_FILE={self.there}", f"KVM_DEV={self.there}", "NIX=nix", path=self.no_nix)
            asked = "selftest" if target == "selftest-linux" else target
            self.assertIn(f"make {asked}: missing nix", r.stdout, target)
            self.assertNotIn(HANDED, r.stdout, target)
            self.assertNotEqual(r.returncode, 0, target)

    def test_need_looks_for_the_nix_make_was_told_to_run(self):
        r = make("full", "NIX=/no/such/nix", path=self.path)
        self.assertIn("make full: missing nix", r.stdout)
        self.assertNotEqual(r.returncode, 0)
        r = make("full", f"NIX={sys.executable} -c pass", path=self.no_nix)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertNotIn("missing nix", r.stdout, "a stand-in for nix needs no nix on the PATH")

    def test_need_reads_a_nix_the_makefiles_set_and_not_only_the_command_line(self):
        fake = stand_ins(("nix",))
        self.addCleanup(shutil.rmtree, fake)
        env = dict(os.environ, PATH=fake + os.pathsep + self.path)
        env.pop("NIX", None)
        env.pop("NONOS_IN_FLAKE", None)
        # A file read first, not --eval: the make macOS ships has no --eval.
        first = os.path.join(fake, "first.mk")
        with open(first, "w") as f:
            f.write("NIX := /no/such/nix\n")
        r = subprocess.run(["make", "--no-print-directory", "-f", first, "-f", "Makefile", f"MAKE=echo {HANDED} make",
                            "full"], cwd=ROOT, env=env, capture_output=True, text=True, timeout=60)
        self.assertIn("make full: missing nix", r.stdout)
        self.assertNotIn(HANDED, r.stdout)

    def test_every_nix_has_flakes_on_and_keeps_the_config_it_was_given(self):
        seen = os.path.join(os.path.dirname(self.there), "seen")
        nix = os.path.join(self.path.split(os.pathsep)[0], "nix")
        with open(nix, "w") as f:
            f.write(f'#!/bin/sh\nprintf "%s" "$NIX_CONFIG" > "{seen}"\n')
        for given in ("", "max-jobs = 1"):
            env = dict(os.environ, PATH=self.path, NIX_CONFIG=given)
            env.pop("NONOS_IN_FLAKE", None)
            subprocess.run(["make", "--no-print-directory", "shell"], cwd=ROOT, env=env, check=True,
                           capture_output=True, timeout=60)
            with open(seen) as f:
                lines = f.read().splitlines()
            self.assertEqual(lines[:2], [given, "extra-experimental-features = nix-command flakes"])
            self.assertEqual([l for l in lines[2:] if l], [])
            subprocess.run(["make", "--no-print-directory", "shell", "JOBS=1"], cwd=ROOT, env=env, check=True,
                           capture_output=True, timeout=60)
            with open(seen) as f:
                self.assertEqual(f.read().splitlines()[-1], "max-jobs = 1", "the last word is that of JOBS")

    def test_jobs_reaches_the_check_as_its_own_flag(self):
        self.assertIn("run .#check-report -- --jobs 1\n", make("check", "NEED=true", "JOBS=1").stdout)
        self.assertIn("run .#check-report\n", make("check", "NEED=true").stdout)

    def test_a_dry_run_and_a_named_image_ask_for_nothing(self):
        for args in (("selftest", "SELFTEST_ARGS=--dry-run"), ("selftest-linux", "SELFTEST_ARGS=--dry-run"),
                     ("boot", "QEMU_ARGS=--image x.img")):
            r = make(*args, "NEED=false", path=self.path)
            self.assertEqual(r.returncode, 0, args)
            self.assertIn(HANDED, r.stdout, args)

    def test_a_lane_runs_under_the_make_of_the_flake(self):
        r = make("nonos-mk-core", path=self.path)
        self.assertEqual(r.stdout, f"{HANDED} nix develop --command make --no-print-directory nonos-mk-core\n")

    def test_boot_image_boots_the_image_of_your_own_in_a_window(self):
        r = make("boot-image", "NEED=true", "SMP=2", path=self.path)
        self.assertIn(f"{HANDED} make --no-print-directory nonos-mk-run-own-image WINDOW=1", r.stdout)
        bad = make("boot-image", "NEED=echo asked", "SMP=0", path=self.path)
        self.assertEqual((bad.returncode != 0, bad.stdout), (True, "SMP=0: 1 to 256, the MAX_CPUS of the kernel\n"))

    def own_boot(self, *args):
        """The line that starts an image of your own, from inside the shell of the flake."""
        d = os.path.join(os.path.dirname(self.there), "target")
        os.makedirs(os.path.join(d, "esp/EFI/nonos"), exist_ok=True)
        open(os.path.join(d, "esp/EFI/nonos/kernel.bin"), "w").close()
        r = subprocess.run(["make", "--no-print-directory", "nonos-mk-run-from-config", "-n", "-o", os.path.join(d, "qemu-virtio-blk.img"),
                            "-o", os.path.join(d, "qemu-virtio-blk.img.store.stamp"), f"TARGET_DIR={d}", f"ESP_DIR={d}/esp",
                            f"NONOS_CONFIG_FILE={self.there}", *args], cwd=ROOT, env=dict(os.environ, NONOS_IN_FLAKE="1"),
                           capture_output=True, text=True, timeout=120)
        lines = r.stdout.replace("\\\n", " ").splitlines()
        return " ".join(next((l for l in lines if "tools/nonos-qemu --esp" in l), r.stdout + r.stderr).split())

    def test_an_image_of_your_own_starts_on_the_machine_that_was_chosen(self):
        configure(self.there, "--seed", "minimal", "--boot-iommu", "intel", "--boot-smp", "3")
        line = self.own_boot()
        self.assertIn("--tpm --smp 3 --lane iommu=intel", line)
        self.assertIn("/own-machine", line, "a TPM of its own, which no other image is refused by")
        self.assertIn("--headless --serial", line)
        self.assertNotIn("--headless", self.own_boot("WINDOW=1"))
        self.assertIn("--lane iommu=amd", self.own_boot("IOMMU=amd"))

    def read(self, words, *args):
        """What the lanes make of a variable for the choice of self.there."""
        r = subprocess.run(["make", "-s", "--no-print-directory", "--eval", f"tell: ; @echo '{words}'", "tell",
                            f"NONOS_CONFIG_FILE={self.there}", *args], cwd=ROOT, env=dict(os.environ, NONOS_IN_FLAKE="1"),
                           capture_output=True, text=True, timeout=120)
        self.assertEqual(r.returncode, 0, r.stderr)
        return r.stdout.splitlines()[-1]

    def test_an_image_of_your_own_enrols_the_development_capsules_it_names(self):
        configure(self.there, "--seed", "minimal", "--add", "tide")
        self.assertEqual(self.read("$(filter $(NONOS_DEV_CAPSULES),$(NONOS_ENROLLED_CAPSULES))", "NONOS_OWN_KEYS=1"), "tide")
        release = ("NONOS_CUSTOM_FEATURES=microkernel-core,nonos-release", "NONOS_CUSTOM_SLUGS=tide vfs")
        self.assertEqual(self.read("$(filter $(NONOS_DEV_CAPSULES),$(NONOS_ENROLLED_CAPSULES))", "NONOS_OWN_KEYS=1", *release), "", "never beside a release")

    def test_an_image_of_your_own_reads_no_key_and_writes_no_file_of_the_release(self):
        configure(self.there, "--seed", "minimal")
        words = "$(SIGNING_KEY) $(KERNEL_MLDSA65_KEY) $(DEVICE_POLICY_KEY) $(NONOS_TA_ED25519_SEED) $(MARKET_OPERATOR_SEED) $(vfs_KEY_ED_SEED) " \
                "$(NONOS_ENROLL_KEY) $(vfs_CERT) $(ZK_CAPSULE_ROOT) $(KERNEL_ATTEST_ROOT_BIN) $(BOOT_ROOT_APPROVAL)"
        own = self.read(words, "NONOS_OWN_KEYS=1").replace(ROOT + "/", "").split()
        self.assertEqual({p.split("/")[0] for p in own}, {".nonos-keys", "target"})
        plain = self.read(words).split()
        self.assertFalse([p for p in plain if ".nonos-keys" in p or "own-trust" in p])

    def test_a_lane_that_is_not_of_an_own_image_enrols_no_development_capsule(self):
        """The set of the release is the same whatever a saved choice names."""
        configure(self.there, "--seed", "minimal", "--add", "tide,city")
        words = "$(filter $(NONOS_DEV_CAPSULES),$(NONOS_ENROLLED_CAPSULES)) end"
        for args in ((), ("NONOS_OWN_KEYS=0",), ("NONOS_OWN_KEYS=",)):
            self.assertEqual(self.read(words, *args).strip(), "end", args)
        self.assertIn("tide_publisher_ed25519", self.read("$(OWN_KEY_NAMES)").split(), "its key is made all the same")

    def test_the_own_keys_have_those_of_a_driver_only_the_arm_desktop_carries(self):
        names = self.read("$(OWN_KEY_NAMES)").split()
        for kind in ("ed25519", "mldsa65"):
            self.assertEqual(names.count(f"driver_apple_hid_publisher_{kind}"), 1, kind)

    def test_the_store_takes_the_python_of_its_own_architecture(self):
        """Each architecture builds CPython in a folder of its own."""
        zips = "$(filter /usr/lib/python314.zip=%,$(NONOS_STORE_ENTRIES))"
        self.assertIn("=target/upstream-cpython/", self.read(zips))
        self.assertIn("=target/upstream-cpython-aarch64/", self.read(zips, "NONOS_USER_TARGET=aarch64-nonos-user"))

    def test_doctor_passes_on_what_it_is_asked(self):
        r = make("doctor", "HOST_PY=echo", "FOR=build usb", "JSON=1")
        self.assertEqual(r.stdout, "tools/nonos-doctor --json build usb\n")
        self.assertEqual(make("doctor", "HOST_PY=echo").stdout, "tools/nonos-doctor\n")

    def test_full_hands_over_to_the_build_of_every_app(self):
        r = make("full", path=self.path)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn(f"{HANDED} nix develop --command python3 tools/nonos-full", r.stdout)
        self.assertNotIn("--with-feature", r.stdout, "the opt-ins never reach a kernel with nonos-production")

    def test_boot_full_without_the_image_says_to_build_it(self):
        if os.path.exists(os.path.join(ROOT, FULL_IMAGE)):
            self.skipTest("this checkout holds a full image")
        r = make("boot-full", path=self.path)
        self.assertIn(f"make boot-full: missing {FULL_IMAGE}: run make full first", r.stdout)
        self.assertNotIn(HANDED, r.stdout)

    def test_boot_full_boots_that_image_with_the_machine_asked(self):
        r = make("boot-full", "NEED=echo asked", "SMP=8", "IOMMU=intel", path=self.path)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("asked boot-full", r.stdout)
        self.assertIn(f"{HANDED} nix run .#qemu -- --image {FULL_IMAGE} --tpm --smp 8 --lane iommu=intel", r.stdout)
        self.assertIn("SMP=0", make("boot-full", "NEED=echo asked", "SMP=0", path=self.path).stdout,
                      "a machine no boot takes is refused before anything is asked")

    def test_the_test_image_is_built_by_its_own_tool_in_the_flake(self):
        r = make("test-image", "NEED=echo asked", path=self.path)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(r.stdout.splitlines()[:2],
                         ["asked test-image", f"{HANDED} nix develop --command python3 tools/nonos-test-image"])

    def test_the_rows_without_the_stamp_say_to_build_the_test_image(self):
        if os.path.exists(os.path.join(ROOT, TEST_STAMP)):
            self.skipTest("this checkout holds a test image stamp")
        r = make("test-rows", path=self.path)
        self.assertIn(f"make test-rows: missing {TEST_STAMP}: run make test-image first", r.stdout)
        self.assertNotIn(HANDED, r.stdout)

    def test_the_rows_are_walked_into_the_folder_asked(self):
        r = make("test-rows", "NEED=echo asked", "ROWS_OUT=out/here", path=self.path)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(r.stdout.splitlines()[:2], ["asked test-rows", f"{HANDED} rows --out out/here"])
        self.assertIn(f"{HANDED} rows --out target/rows", make("test-rows", "NEED=echo asked", path=self.path).stdout)

    def test_twice_builds_the_profile_asked_twice_in_the_flake(self):
        r = make("twice", "NEED=echo asked", "PROFILE=city", path=self.path)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(r.stdout.splitlines()[:2],
                         ["asked twice", f"{HANDED} nix develop --command python3 tools/nonos-image-twice --profile city"])
        self.assertIn(f"{HANDED} nix develop --command python3 tools/nonos-image-twice\n",
                      make("twice", "NEED=echo asked", "PROFILE=", path=self.path).stdout + "\n")

    def test_gate_off_a_kvm_host_names_the_device(self):
        r = make("gate", f"KVM_DEV={self.missing}", path=self.path)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn(f"make gate: missing {self.missing} (readable and writable)", r.stdout)
        self.assertNotIn(HANDED, r.stdout)

    def test_gate_asks_first_then_runs_the_gate_of_the_commit(self):
        r = make("gate", "NEED=echo asked", "COMMIT=abc123", path=self.path)
        self.assertEqual(r.returncode, 0)
        self.assertEqual(r.stdout.splitlines()[:2], ["asked gate", f"{HANDED} gate abc123"])

    def test_inspect_without_a_name_says_so_in_one_line_and_asks_nothing(self):
        for args in ((), ("PROGRAM=",)):
            r = make("inspect", *args, "NEED=echo asked", f"SCOPE=echo {HANDED} scope")
            self.assertEqual(r.returncode, 2, args)
            self.assertEqual(r.stderr.splitlines()[0],
                             "make inspect: name the program, as PROGRAM=terminal; make menu shows them all")
            self.assertEqual(r.stdout, "", "neither llvm-objdump is asked for nor the listing opened")

    def test_inspect_asks_for_llvm_objdump_then_opens_the_listing_of_the_program(self):
        r = make("inspect", "PROGRAM=terminal", "NEED=echo asked", f"SCOPE=echo {HANDED} scope")
        self.assertEqual((r.returncode, r.stdout), (0, f"asked inspect\n{HANDED} scope listing terminal\n"), r.stderr)
        r = make("inspect", "PROGRAM=terminal", "NEED=false", f"SCOPE=echo {HANDED} scope")
        self.assertEqual(r.returncode, 2)
        self.assertNotIn(HANDED, r.stdout)

    def test_inspect_of_a_program_the_tree_has_not_names_it_and_fails(self):
        r = make("inspect", "PROGRAM=nosuch", "NEED=true")
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual(r.stderr.splitlines()[0], "nonos-scope: no program nosuch")

    def test_a_refusal_never_falls_through_to_the_work(self):
        for target in ASKING:
            r = make(target, "NEED=false", path=self.path)
            self.assertNotEqual(r.returncode, 0, target)
            self.assertNotIn(HANDED, r.stdout, target)


@unittest.skipUnless(shutil.which("make"), "the targets are read by make")
class SavedChoice(unittest.TestCase):
    """make runs what an included file says, so a choice from somebody else
    is read before it is included."""

    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.dir)
        self.path, self.mark = os.path.join(self.dir, "choice"), os.path.join(self.dir, "ran")

    def with_file(self, data, target="boot-image", *args):
        with open(self.path, "wb") as f:
            f.write(data)
        return make(target, f"NONOS_CONFIG_FILE={self.path}", "NEED=true", "CONFIG_TOOL=true", *args)

    def test_nothing_in_the_file_is_run(self):
        ran = f"touch {self.mark}".encode()
        bad = (b"NONOS_BOOT_SMP := $(shell " + ran + b")\n", b"$(shell " + ran + b")\n", b"NONOS_BOOT_GPU := `" + ran + b"`\n",
               b"NONOS_BOOT_MEM := 8G; " + ran + b"\n", b"NONOS_BOOT_MEM := \\\n$(shell " + ran + b")\n",
               b"# a comment that goes on \\\nNONOS_BOOT_MEM := 8G\n", b"define NONOS_BOOT_MEM\n8G\nendef\n",
               b"include " + self.path.encode() + b"\n", b"-include /dev/null\n", b"NONOS_BOOT_MEM += 8G\n",
               b"boot-image:\n\t" + ran + b"\n", b"\t" + ran + b"\n", b"NONOS_BOOT_MEM := 8G\0\n", b"NONOS_BOOT_MEM != " + ran + b"\n",
               b"SHELL := /bin/false\n", b"NIX := true\n", b"HOST_PY := true\n", b"NONOS_OWN_KEYS := 1\n", b"NONOS_KEYS_DIR := x\n",
               b"export NONOS_BOOT_MEM := 8G\n", b"NONOS_BOOT_MEM := 8G\r\n", b"NONOS_BOOT_PACKAGE_DRIVE := a.img --install-target\n",
               b"NONOS_CUSTOM_FEATURES := core --config x.toml\n", b"NONOS_BOOT_MEM := --help\n", b"NONOS_CUSTOM_SLUGS := vfs --x\n",
               b"NONOS_BOOT_MEM := 8G # $(shell " + ran + b")\n", b"NONOS_BOOT_MEM ::= 8G\n", b"override NONOS_BOOT_MEM := 8G\n")
        for i, data in enumerate(bad):
            for target in ("boot-image", "image", "boot")[:3 if i < 3 else 1]:
                r = self.with_file(data, target)
                self.assertEqual(r.returncode, 2, (data, target, r.stdout, r.stderr))
                self.assertIn("is not read: ", r.stderr, data)
                self.assertNotIn(HANDED, r.stdout, data)
        self.assertFalse(os.path.exists(self.mark))

    def test_the_line_is_named_and_the_menu_still_opens(self):
        data = b"# mine\nNONOS_BOOT_SMP := 4\nNONOS_BOOT_GPU := $(shell id)\n"
        self.assertIn("line 3 is no plain setting", self.with_file(data).stderr)
        for target in ("menu", "doctor"):
            r = self.with_file(data, target, "HOST_PY=echo ran", "NIX=echo ran")
            self.assertEqual((r.returncode, "ran" in r.stdout), (0, True), (target, r.stderr))
        r = self.with_file(data, "menu", "image", "HOST_PY=echo ran")
        self.assertEqual(r.returncode, 2, "not beside a target that builds")

    def test_every_file_the_tool_writes_is_taken(self):
        from nonos_config import catalogue
        from nonos_config import file as saved
        from nonos_config.choice import of_seed
        cat = catalogue.read(ROOT)
        for c in (of_seed(cat, "full").but(name="My laptop-2.1 - b", packages="~/a_b+c/p.img", models="../m.img", mem="8G", screen="1280x800",
                                           blank="16", dev=frozenset({"unconfined-dma", "unremapped-interrupts"})), of_seed(cat, "minimal")):
            r = self.with_file(saved.render(c, cat).encode())
            self.assertEqual(r.returncode, 0, r.stderr)
        keys = subprocess.run(["sh", "mk/top/choice.sh", self.path], cwd=ROOT, capture_output=True, text=True, check=True).stdout
        self.assertEqual(keys, "")
        for key in saved.KEYS:
            with open(self.path, "w") as f:
                f.write(f"{key} := 1\n{key}=1\n{key}?= 1")
            self.assertEqual(subprocess.run(["sh", "mk/top/choice.sh", self.path], cwd=ROOT, capture_output=True, text=True).stdout, "", key)

    def test_the_file_is_read_whole_before_the_image_starts(self):
        r = self.with_file(b"NONOS_BOOT_SMP := 4\n", "boot-image", "CONFIG_TOOL=false")
        self.assertNotEqual(r.returncode, 0)
        self.assertNotIn(HANDED, r.stdout)

    def test_no_value_of_a_start_is_run_by_the_shell(self):
        touch = f"touch {self.mark}"
        forms = (f"'; {touch}; '", f"`{touch}`", f"$$({touch})", f'"; {touch}; "')
        for i, v in enumerate(("SMP", "IOMMU", "GPU", "MEM", "TPM", "NET", "CAPTURE", "DATA", "BLANK", "SCREEN",
                               "PACKAGE_DRIVE", "MODEL_DRIVE")):
            for bad in forms[:1 if i else 4]:
                r = self.with_file(b"", "boot", f"{v}={bad}")
                self.assertNotEqual(r.returncode, 0, (v, bad))
                self.assertNotIn(HANDED, r.stdout, (v, bad))
        self.assertFalse(os.path.exists(self.mark))

    def test_a_variable_of_the_environment_is_no_setting(self):
        with mock.patch.dict(os.environ, {"DATA": "/home", "NET": "eth0", "MEM": "12", "SCREEN": "x"}):
            r = self.with_file(b"NONOS_BOOT_MEM := 9G\n", "boot")
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertIn("--mem 9G", r.stdout)
            self.assertIn("--mem 5G", self.with_file(b"NONOS_BOOT_MEM := 9G\n", "boot", "MEM=5G").stdout)


@unittest.skipUnless(shutil.which("make"), "the targets are read by make")
class BootHardware(unittest.TestCase):
    """SMP, IOMMU and GPU reach nonos-qemu as its own flags on every boot
    target, and a value it cannot boot is refused before QEMU."""

    def setUp(self):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        self.config = os.path.join(d, "nonos-config")

    def boot(self, target, *args):
        # No .nonos-config of the checkout reaches these unless one is given.
        return make(target, f"NIX=echo {HANDED} nix", f"NONOS_CONFIG_FILE={self.config}", "NEED=true", *args)

    def test_the_fields_make_menu_saved_are_the_defaults(self):
        with open(self.config, "w") as f:
            f.write("NONOS_BOOT_SMP := 4\nNONOS_BOOT_IOMMU := amd\nNONOS_BOOT_GPU := gop\n")
        self.assertIn("--smp 4 --lane iommu=amd --lane gpu=gop-only", self.boot("boot").stdout)
        over = self.boot("boot", "SMP=2", "IOMMU=off").stdout
        self.assertIn("--smp 2", over)
        self.assertNotIn("iommu", over)

    def test_dev_image_takes_the_two_dev_opt_ins_and_nothing_else(self):
        with open(self.config, "w") as f:
            f.write("NONOS_DEV_FEATURES := nonos-release nonos-dev-unconfined-dma nonos-dev-unremapped-interrupts\n")
        r = self.boot("dev-image")
        self.assertIn("--with-feature nonos-dev-unconfined-dma --with-feature nonos-dev-unremapped-interrupts", r.stdout)
        self.assertNotIn("nonos-release", r.stdout)

    def test_cpus_and_an_intel_iommu_reach_qemu(self):
        for target in ("boot", "qemu", "dev-boot"):
            r = self.boot(target, "SMP=8", "IOMMU=intel")
            self.assertEqual(r.returncode, 0, r.stdout)
            self.assertIn("--smp 8 --lane iommu=intel", r.stdout)

    def test_an_amd_iommu_and_each_display(self):
        r = self.boot("boot", "IOMMU=amd", "GPU=bga")
        self.assertIn("--lane iommu=amd --lane gpu=bga", r.stdout)
        self.assertIn("--lane gpu=gop-only", self.boot("boot", "GPU=gop").stdout)
        plain = self.boot("boot", "IOMMU=off", "GPU=virtio-gpu").stdout
        self.assertNotIn("--lane", plain)
        self.assertNotIn("--smp", plain)

    def test_a_value_no_boot_takes_is_refused_before_qemu(self):
        for bad in ("SMP=0", "SMP=257", "SMP=eight", "IOMMU=arm", "GPU=vga", "MEM=8", "MEM=G", "MEM=08G", "TPM=2", "NET=on", "CAPTURE=1",
                    "DATA=usb", "BLANK=0", "BLANK=2", "BLANK=2049", "BLANK=16G", "SCREEN=1280", "SCREEN=1x2x3", "SCREEN=axb"):
            r = self.boot("boot", bad)
            self.assertEqual(r.returncode, 2, bad)
            self.assertIn(bad.split("=")[0] + "=", r.stdout)
            self.assertNotIn(HANDED, r.stdout, bad)

    def test_the_rest_of_the_machine(self):
        for asked, want in ((["MEM=4G", "NET=isolated"], "--tpm --mem 4G --net isolated"),
                            (["CAPTURE=on"], "--tpm --capture target/boot-net.pcap"), (["CAPTURE=on", "NET=off"], "--tpm --net off"),
                            (["TPM=tis"], "--tpm --lane tpm-tis"), (["DATA=ahci"], "--lane data=ahci"), (["SCREEN=1280x800"], "--size 1280x800"),
                            (["BLANK=16"], "--install-target 16"), (["PACKAGE_DRIVE=a.img", "MODEL_DRIVE=b/c.img"], "--package-drive a.img --model-drive b/c.img")):
            for target in ("boot", "dev-boot"):
                r = self.boot(target, *asked)
                self.assertEqual(r.returncode, 0, r.stdout)
                self.assertTrue(" ".join(r.stdout.split()).endswith(want), (asked, r.stdout))
        self.assertNotIn("--tpm", self.boot("boot", "TPM=none").stdout)
        plain = self.boot("boot", "TPM=crb", "NET=nat", "CAPTURE=off", "DATA=virtio").stdout
        self.assertTrue(" ".join(plain.split()).endswith("-- --tpm"), plain)

    def test_a_drive_path_no_shell_takes_as_written_is_refused(self):
        r = self.boot("boot", "PACKAGE_DRIVE=a b;.img")
        self.assertEqual(r.returncode, 2)
        self.assertNotIn(HANDED, r.stdout)

    def test_every_field_make_menu_saves_reaches_a_boot(self):
        values = {"SMP": "4", "IOMMU": "amd", "GPU": "gop", "MEM": "4G", "TPM": "tis", "NET": "isolated", "CAPTURE": "on", "DATA": "nvme",
                  "BLANK": "16", "SCREEN": "1280x800", "PACKAGE_DRIVE": "a.img", "MODEL_DRIVE": "b.img"}
        self.assertEqual(set(values), {f.make for f in boots.FIELDS})
        plain = self.boot("boot").stdout
        for f in boots.FIELDS:
            value = values[f.make]
            self.assertTrue(f.takes(value), f.name)
            with open(self.config, "w") as out:
                out.write(f"{f.config} := {value}\n")
            self.assertNotEqual(self.boot("boot").stdout, plain, f.name)

    def test_the_blank_disk_stays_out_of_a_boot_that_names_its_own(self):
        for target in ("boot-install", "boot-installed"):
            r = make(target, "BLANK=16", "MAKE=make NIX='echo nix' NEED=true", f"NONOS_CONFIG_FILE={self.config}")
            self.assertNotIn("--install-target 16", r.stdout, target)

    def test_the_most_cpus_the_kernel_starts_is_taken(self):
        self.assertIn("--smp 256", self.boot("boot", "SMP=256").stdout)


@unittest.skipUnless(shutil.which("make"), "the targets are read by make")
class Usb(unittest.TestCase):
    """The one target that writes a disk: a stand-in sudo says what would be
    written, and it is reached only by typing the path of the disk a second time."""

    def setUp(self):
        self.bin = stand_ins(("diskutil", "sync"))
        self.addCleanup(shutil.rmtree, self.bin)
        sudo = os.path.join(self.bin, "sudo")
        with open(sudo, "w") as f:
            f.write(f'#!/bin/sh\necho "{HANDED} $*"\n')
        os.chmod(sudo, 0o755)

    def usb(self, *args, typed=""):
        env = dict(os.environ, PATH=self.bin + os.pathsep + os.environ["PATH"])
        env.pop("NONOS_IN_FLAKE", None)
        return subprocess.run(["make", "--no-print-directory", "usb", "NEED=echo needs", *args], cwd=ROOT, env=env,
                              input=typed, capture_output=True, text=True, timeout=60)

    def test_only_the_same_path_typed_again_writes(self):
        r = self.usb("USB_IMG=x.img", "DISK=/dev/null", typed="/dev/null\n")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn(f"{HANDED} dd if=x.img of=/dev/null", r.stdout)
        for typed in ("", "\n", "y\n", "yes\n", "/dev/nul\n", " /dev/zero\n"):
            r = self.usb("USB_IMG=x.img", "DISK=/dev/null", typed=typed)
            self.assertEqual(r.returncode, 2, repr(typed))
            self.assertIn("Mismatch; not writing.", r.stdout)
            self.assertNotIn(HANDED, r.stdout, repr(typed))

    def test_what_is_no_disk_is_refused_before_the_question(self):
        for disk in ("/dev/no-such-disk", ROOT, os.path.join(ROOT, "Makefile")):
            r = self.usb("USB_IMG=x.img", f"DISK={disk}", typed=disk + "\n")
            self.assertEqual(r.returncode, 2, disk)
            self.assertIn("is no disk of this machine", r.stdout)
            self.assertNotIn(HANDED, r.stdout)

    def test_without_an_image_it_says_what_makes_one_and_without_a_disk_nothing_is_written(self):
        r = self.usb("USB_IMG=", "FOR=release", "DISK=/dev/null", typed="/dev/null\n")
        self.assertEqual((r.returncode, r.stdout), (2, ""))
        self.assertIn("make usb: no release image is here; make release builds it", r.stderr)
        r = self.usb("USB_IMG=x.img", typed="/dev/null\n")
        self.assertEqual((r.returncode, r.stdout), (2, "Image: x.img. Write it with: make usb DISK=/dev/...\n"))


if __name__ == "__main__":
    unittest.main()
