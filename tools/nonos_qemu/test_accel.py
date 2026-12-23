# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The accelerator of an x86_64 guest on each host: KVM and the macOS
hypervisor framework only where the host CPU is x86_64 too, by this tool, by
the boot matrix and by mk/10-qemu.mk alike."""

import os
import sys
import unittest
from types import SimpleNamespace
from unittest import mock

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path[:0] = [os.path.join(ROOT, "tools"), os.path.join(ROOT, "scripts")]

from bootmatrix import qemu as matrix  # noqa: E402
from nonos_qemu import machine  # noqa: E402

# system, CPU, whether /dev/kvm opens, the accelerator of an x86_64 guest.
HOSTS = (("Linux", "x86_64", True, "kvm"), ("Linux", "x86_64", False, "tcg"),
         ("Linux", "aarch64", True, "tcg"), ("Linux", "aarch64", False, "tcg"),
         ("Darwin", "x86_64", False, "hvf"), ("Darwin", "arm64", False, "tcg"))


class Accel(unittest.TestCase):
    def test_an_x86_64_guest_is_virtualized_on_an_x86_64_host_alone(self):
        cell = SimpleNamespace(iommu=None, name="cell")
        for system, cpu, kvm, want in HOSTS:
            with mock.patch("platform.system", return_value=system), \
                    mock.patch("platform.machine", return_value=cpu), \
                    mock.patch("os.access", return_value=kvm):
                self.assertEqual(machine.accel()[1].split(",")[0], want, (system, cpu, kvm))
                self.assertEqual(matrix.accelerator(cell, "auto"), want, (system, cpu, kvm))

    def test_the_make_lanes_ask_for_the_cpu_before_the_device(self):
        with open(os.path.join(ROOT, "mk/10-qemu.mk"), encoding="utf-8") as f:
            self.assertIn("[ $(UNAME_M) = x86_64 ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]", f.read())


if __name__ == "__main__":
    unittest.main()
