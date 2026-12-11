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

"""decide() over every combination of what a runner can lack, for every
row in the table: the cross product is small enough to enumerate."""

import itertools
import unittest

from hwmatrix import feasible, tcg
from hwmatrix.feasible import MISSING_TOOL, NEEDS_KVM, RUN, RUNNER_LIMIT, Runner, decide, needs_kvm
from hwmatrix.row import ARCHES, IMAGE_FEATURES, vary
from hwmatrix.rows import BASELINE, ROWS

AVX512 = ("pcid", "avx512f", "x2apic")
PLAIN = ("pcid", "x2apic")


def oracle(row, r):
    """The rule, written out case by case."""
    if not r.emulators[row.arch]:
        return MISSING_TOOL
    if not r.firmware[row.firmware]:
        return MISSING_TOOL
    if row.image not in r.images:
        return MISSING_TOOL
    if row.tpm and not r.swtpm:
        return MISSING_TOOL
    if row.mem_gb > r.mem_gb and row.mem_gb > r.disk_gb:
        return RUNNER_LIMIT
    if not r.kvm and any(f.startswith(("avx512", "amx-")) for f in r.dropped.get(row.cpu, ())):
        return NEEDS_KVM
    return RUN


class Decide(unittest.TestCase):
    def test_every_runner_every_row(self):
        firmware_names = sorted({r.firmware for r in ROWS})
        cpus = sorted({r.cpu for r in ROWS})
        cases = 0
        image_sets = (frozenset(), frozenset({"selftest"}), frozenset(IMAGE_FEATURES))
        for kvm, mem, disk, emu, fw, swtpm, drops, images in itertools.product(
                (False, True), (1, 2, 15, 64), (0, 16, 26, 100), (False, True), (False, True), (False, True),
                (PLAIN, AVX512, ()), image_sets):
            runner = Runner(kvm, mem, disk, {a: emu for a in ARCHES}, {f: fw for f in firmware_names},
                            swtpm, {c: drops for c in cpus}, images)
            for row in ROWS:
                kind, reason = decide(row, runner)
                self.assertEqual(kind, oracle(row, runner), (row.name, runner))
                self.assertEqual(kind == RUN, reason == "", (row.name, reason))
                cases += 1
        self.assertGreater(cases, 1000)

    def test_kinds_are_closed(self):
        r = Runner(False, 1, 0, {}, {}, False, {}, frozenset())
        self.assertIn(decide(ROWS[0], r)[0], feasible.KINDS)

    def test_backing_every_size_on_every_runner(self):
        rows = {g: vary(BASELINE, f"m{g}", "memory", mem_gb=g) for g in range(1, 70)}
        for mem in range(0, 70):
            for disk in range(0, 70):
                runner = Runner(False, mem, disk, {}, {}, False, {}, frozenset())
                for g, row in rows.items():
                    want = feasible.RAM if g <= mem else feasible.FILE if g <= disk else None
                    self.assertEqual(feasible.backing(row, runner), want, (g, mem, disk))

    def test_needs_kvm_keeps_qemu_order(self):
        self.assertEqual(needs_kvm(("pcid", "amx-tile", "avx512f", "avx-vnni")), ("amx-tile", "avx512f"))
        self.assertEqual(needs_kvm(("avx-vnni", "avx2")), ())


class Warnings(unittest.TestCase):
    STDERR = ("qemu-system-x86_64: warning: TCG doesn't support requested feature: CPUID.01H:ECX.pcid [bit 17]\n"
              "qemu-system-x86_64: warning: TCG doesn't support requested feature: CPUID.07H:EBX.avx512f [bit 16]\n"
              "qemu-system-x86_64: warning: TCG doesn't support requested feature: CPUID.07H:EBX.avx512f [bit 16]\n"
              "qemu-system-x86_64: warning: TCG doesn't support requested feature: CPUID.80000001H:ECX.osvw [bit 9]\n"
              "qemu-system-x86_64: some other warning\n")

    def test_names_once_in_order(self):
        self.assertEqual(tcg.dropped(self.STDERR), ("pcid", "avx512f", "osvw"))

    def test_nothing_from_nothing(self):
        self.assertEqual(tcg.dropped(""), ())


if __name__ == "__main__":
    unittest.main()
