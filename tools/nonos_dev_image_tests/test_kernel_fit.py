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

"""An image of too many capsules built for an hour and then stopped at
boot: the loader refused a kernel whose PT_LOAD targets spanned past
512 MiB. nonos-dev-image now measures the kernel as the loader does. It
measures the kernel the throwaway seal built: before the seal the copy has
no trust set for a capsule the last release seal did not carry, and the
kernel does not build."""

import struct
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_dev_image import kernel_fit  # noqa: E402

MIB = 1024 * 1024


def elf(*loads, kind=kernel_fit.PT_LOAD):
    """A 64-bit little-endian ELF whose program headers are `loads`, each
    (p_vaddr, p_paddr, p_memsz)."""
    head = bytearray(64)
    head[:6] = b"\x7fELF\x02\x01"
    struct.pack_into("<Q", head, 0x20, 64)
    struct.pack_into("<HH", head, 0x36, 56, len(loads))
    for vaddr, paddr, memsz in loads:
        head += struct.pack("<IIQQQQQQ", kind, 4, 0, vaddr, paddr, 0, memsz, 0x1000)
    return bytes(head)


class KernelFit(unittest.TestCase):
    def test_the_limit_is_the_one_of_the_bootloader(self):
        self.assertEqual(kernel_fit.loader_limit(ROOT), 512 * MIB)

    def test_a_kernel_under_the_limit_passes(self):
        self.assertIsNone(kernel_fit.refusal(elf((0, 0x100000, 400 * MIB)), 512 * MIB))

    def test_a_span_past_the_limit_is_refused(self):
        far = elf((0, 0x100000, 300 * MIB), (0, 0x100000 + 300 * MIB, 250 * MIB))
        self.assertIn("loads 576716800 bytes", kernel_fit.refusal(far, 512 * MIB))

    def test_the_span_runs_from_the_lowest_target_to_the_highest_end(self):
        gap = elf((0, 0x100000 + 500 * MIB, 10 * MIB), (0, 0x100000, 1 * MIB))
        self.assertEqual(kernel_fit.span(gap), 510 * MIB)

    def test_the_target_is_paddr_and_vaddr_only_without_one(self):
        both = elf((0xffffffff80000000, 0x100000, MIB), (0x200000, 0, MIB))
        self.assertEqual(kernel_fit.span(both), 0x200000)

    def test_only_load_segments_count(self):
        self.assertRaises(SystemExit, kernel_fit.span, elf((0, 0x100000, MIB), kind=2))

    def test_a_file_past_the_limit_is_refused(self):
        self.assertIn("file is", kernel_fit.refusal(elf((0, 0x100000, MIB)) + bytes(600), 600))

    def test_headers_past_the_file_are_refused(self):
        cut = elf((0, 0x100000, MIB))[:80]
        self.assertRaises(SystemExit, kernel_fit.span, cut)

    def test_the_boot_heap_is_the_least_second_region_of_the_kernel(self):
        self.assertEqual(kernel_fit.boot_heap(ROOT), 32 * MIB)

    def test_the_bootstrap_heap_is_a_static_inside_the_loaded_segments(self):
        globals_rs = (ROOT / "src/memory/heap/manager/globals.rs").read_text()
        self.assertIn("static mut BOOTSTRAP_HEAP_MEMORY: BootstrapHeap", globals_rs)

    def test_the_least_memory_holds_the_file_the_segments_and_the_heap(self):
        kernel = elf((0, 0x100000, 100 * MIB))
        self.assertEqual(kernel_fit.least_memory(kernel, 32 * MIB), 133)
        self.assertEqual(kernel_fit.least_memory(kernel + bytes(MIB), 32 * MIB), 134)

    def test_the_requirements_page_reads_its_memory_figure_from_here(self):
        page = (ROOT / "docs/install/requirements.md").read_text()
        self.assertIn('(../../tools/nonos_dev_image/kernel_fit.py#L', page)
        self.assertIn('"least_memory")', page)
        self.assertIn('"SECOND_REGION_MIN")', page)
        self.assertNotIn("no set minimum", page)

    def built(self, kernel):
        return (mock.patch.object(kernel_fit.paths, "sh", return_value="/nix/store/x"),
                mock.patch.object(kernel_fit, "loader_limit", return_value=512 * MIB),
                mock.patch.object(Path, "read_bytes", return_value=kernel))

    def test_the_check_stops_the_build(self):
        sh, limit, read = self.built(elf((0, 0x100000, 600 * MIB)))
        with sh, limit, read:
            self.assertRaises(SystemExit, kernel_fit.check, "qemu-dev")

    def test_the_check_lets_a_kernel_that_fits_through(self):
        sh, limit, read = self.built(elf((0, 0x100000, 400 * MIB)))
        with sh as build, limit, read:
            kernel_fit.check("qemu-dev")
        build.assert_called_once_with("nix", "build", ".#qemu-dev.kernel", "--out-link",
                                      kernel_fit.paths.gcroot("qemu-dev.kernel"),
                                      "--print-out-paths", capture=True)

    def test_the_seal_runs_before_the_kernel_is_measured(self):
        sh, limit, read = self.built(elf((0, 0x100000, 400 * MIB)))
        with sh as run, limit, read:
            kernel_fit.sealed("selftest-dev", "/copy/.keys/signing_key_v1.bin")
        self.assertEqual(run.call_args_list, [
            mock.call("nix", "run", ".#seal", "--", "--profile", "selftest-dev",
                      env={"SIGNING_KEY": "/copy/.keys/signing_key_v1.bin"}),
            mock.call("nix", "build", ".#selftest-dev.kernel", "--out-link",
                      kernel_fit.paths.gcroot("selftest-dev.kernel"), "--print-out-paths", capture=True),
        ])

    def test_the_tool_seals_through_the_fit_check(self):
        text = (ROOT / "tools/nonos-dev-image").read_text()
        self.assertIn("kernel_fit.sealed(attr,", text)
        self.assertNotIn('".#seal"', text)


if __name__ == "__main__":
    unittest.main()
