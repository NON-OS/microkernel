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

"""make image and make gate refuse in one line where they cannot run, and
otherwise hand over to what does the work. The paths they check are pointed
at files that do or do not exist, and the work itself is an echo in every
case (MAKE and GATE), so nothing here builds, boots or runs the gate, even
when a target is wrong."""

import os
import shutil
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HANDED = "handed over:"


def make(*args):
    env = dict(os.environ)
    env.pop("NONOS_IN_FLAKE", None)
    cmd = ["make", "--no-print-directory", f"MAKE=echo {HANDED} make", f"GATE=echo {HANDED} gate", *args]
    return subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, text=True, timeout=60)


@unittest.skipUnless(shutil.which("make"), "the targets are read by make")
class Targets(unittest.TestCase):
    def setUp(self):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        self.missing = os.path.join(d, "missing")
        self.there = os.path.join(d, "there")
        with open(self.there, "w") as f:
            f.write("NONOS_PROFILE := custom\n")

    def test_image_without_a_config_says_to_run_the_menu(self):
        r = make("image", f"NONOS_CONFIG_FILE={self.missing}")
        self.assertEqual(r.returncode, 2)
        self.assertIn("run make menu first", r.stdout)
        self.assertNotIn(HANDED, r.stdout)

    def test_image_with_a_config_builds_it_through_the_from_config_lane(self):
        r = make("image", f"NONOS_CONFIG_FILE={self.there}")
        self.assertEqual(r.returncode, 0)
        self.assertIn(f"{HANDED} make --no-print-directory nonos-mk-from-config", r.stdout)

    def test_gate_off_a_kvm_host_refuses_in_one_line(self):
        r = make("gate", f"KVM_DEV={self.missing}")
        self.assertEqual(r.returncode, 2)
        self.assertIn("runs on a KVM host", r.stdout)
        self.assertNotIn(HANDED, r.stdout)

    def test_gate_on_a_kvm_host_runs_the_gate_of_the_commit(self):
        r = make("gate", f"KVM_DEV={self.there}", "COMMIT=abc123")
        self.assertEqual(r.returncode, 0)
        self.assertIn(f"{HANDED} gate abc123", r.stdout)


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
        return make(target, f"NIX=echo {HANDED} nix", f"NONOS_CONFIG_FILE={self.config}", *args)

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
        for bad in ("SMP=0", "SMP=257", "SMP=eight", "IOMMU=arm", "GPU=vga"):
            r = self.boot("boot", bad)
            self.assertEqual(r.returncode, 2, bad)
            self.assertIn(bad.split("=")[0] + "=", r.stdout)
            self.assertNotIn(HANDED, r.stdout, bad)

    def test_the_most_cpus_the_kernel_starts_is_taken(self):
        self.assertIn("--smp 256", self.boot("boot", "SMP=256").stdout)


if __name__ == "__main__":
    unittest.main()
