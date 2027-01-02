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

import re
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


def store_head(*entries):
    """The header and table of contents of a store whose entries are
    (offset on the disk, length), as the seal lays them."""
    head = bytearray(kernel_fit.STORE_HEAD)
    head[:8] = kernel_fit.STORE_MAGIC
    struct.pack_into("<I", head, 12, len(entries))
    for i, (offset, length) in enumerate(entries):
        struct.pack_into("<QQ", head, 32 + i * 128 + 96, offset, length)
    return bytes(head)


# The boots of the test image at 53a67dd4d8 the figure was counted from:
# acpi-small on 832 MiB, which came up with nothing (row group
# m1-smp-1-mem-least), and the main group on 8 GiB, its lines from the
# allocator to Tide sizing its heap after the desktop and a Terminal.
LEAST_BOOT = """[MEM] 17 MiB free to allocate, in a span of 0x0000000000100000..0x0000000033E45000
[HEAP] no second region: the bootstrap heap alone
"""
MAIN_BOOT = """[MEM] 6641 MiB free to allocate, in a span of 0x0000000000100000..0x0000000280000000
[DMA] display pool pages=8192
[HEAP] second region 256 MiB
[APP] Terminal: first frame at 1556x899
[TIDE] tier 4g: heap 1514 MiB of 5611 MiB free, backed
"""
# Its kernel file, the span of its segments, its loader and its store copy.
CI_KERNEL, CI_SPAN, CI_LOADER, CI_STORE = 333790807, 444458032, 15307264, 116801536


def free_at_handoff(serial):
    return int(re.search(r"\[MEM\] (\d+) MiB free to allocate", serial).group(1))


def taken_after_handoff(serial):
    """What the system took from the allocator to Tide sizing its heap, less
    the heap's second region, counted apart since it grows with memory."""
    free_later = int(re.search(r"\[TIDE\] tier \S+: heap \d+ MiB of (\d+) MiB free", serial).group(1))
    heap = int(re.search(r"\[HEAP\] second region (\d+) MiB", serial).group(1))
    return free_at_handoff(serial) - free_later - heap


class KernelFit(unittest.TestCase):
    def setUp(self):
        # The stack measure reads a built ELF (test_kernel_stack.py); here
        # the kernel is a stand-in, so the measure is one that passes.
        for name, value in (("read", None), ("stack_of", 64 * 1024), ("say", []), ("refusal", None)):
            patcher = mock.patch.object(kernel_fit.kernel_stack, name, return_value=value)
            patcher.start()
            self.addCleanup(patcher.stop)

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

    def test_the_loader_heap_bounds_are_those_of_the_kernel(self):
        constants = (ROOT / kernel_fit.HEAP_SOURCE).read_text()
        _, heap_min, heap_max = kernel_fit.need(ROOT)
        self.assertIn(f"SECOND_REGION_MIN: usize = {heap_min} * 1024 * 1024;", constants)
        self.assertIn(f"SECOND_REGION_MAX: usize = {heap_max} * 1024 * 1024;", constants)
        self.assertEqual(kernel_fit.boot_heap(ROOT), heap_min * MIB)

    def test_the_store_copy_runs_to_the_end_of_the_last_entry_in_whole_pages(self):
        self.assertEqual(kernel_fit.store_copy(store_head((kernel_fit.STORE_AT + 70000, 5000))), 77824)
        far = store_head((kernel_fit.STORE_AT + 70000, 5000), (kernel_fit.STORE_AT + 100 * MIB, 1))
        self.assertEqual(kernel_fit.store_copy(far), 100 * MIB + 4096)
        self.assertEqual(kernel_fit.store_copy(store_head()), 69632, "the header and its table alone")

    def test_a_head_the_loader_takes_no_store_from_copies_nothing(self):
        self.assertEqual(kernel_fit.store_copy(bytes(kernel_fit.STORE_HEAD)), 0)
        self.assertEqual(kernel_fit.store_copy(store_head((kernel_fit.STORE_AT - 1, 10))), 0)
        self.assertEqual(kernel_fit.store_copy(store_head((kernel_fit.PLAN_AT - 5, 10))), 0)
        self.assertEqual(kernel_fit.store_copy(store_head()[:100]), 0)

    def test_what_is_held_is_the_firmware_the_kernel_its_segments_and_both_copies(self):
        kernel = elf((0, 0x100000, 100 * MIB))
        head = store_head((kernel_fit.STORE_AT, 10 * MIB))
        self.assertEqual(kernel_fit.held(kernel, b"L" * 1000, head),
                         73 * MIB + len(kernel) + 100 * MIB + 1000 + 10 * MIB)

    def test_the_least_memory_holds_what_is_held_the_services_and_the_heap(self):
        least = kernel_fit.least_memory(942 * MIB, 774, 32, 256)
        self.assertEqual(least, 1961)
        self.assertGreaterEqual(least - 942, 774 + least // 8)
        self.assertLess(least - 1 - 942, 774 + (least - 1) // 8, "the least, not more")
        self.assertEqual(kernel_fit.least_memory(10 * MIB, 100, 32, 256), 142, "the heap at its floor")
        self.assertEqual(kernel_fit.least_memory(2000 * MIB, 774, 32, 256), 3030, "the heap at its cap")

    def test_the_figure_is_not_below_what_the_boots_of_the_test_image_took(self):
        system, heap_min, heap_max = kernel_fit.need(ROOT)
        self.assertGreaterEqual(system, taken_after_handoff(MAIN_BOOT))
        firmware = 832 - free_at_handoff(LEAST_BOOT) - (CI_KERNEL + CI_SPAN) / MIB
        self.assertGreaterEqual(kernel_fit.FIRMWARE_MIB, firmware)
        held = kernel_fit.FIRMWARE_MIB * MIB + CI_KERNEL + CI_SPAN + CI_LOADER + CI_STORE
        least = kernel_fit.least_memory(held, system, heap_min, heap_max)
        self.assertEqual(least, 1961)
        self.assertGreater(least, 832, "acpi-small came up with nothing on 832 MiB")

    def test_the_requirements_page_reads_its_memory_figure_from_here(self):
        page = (ROOT / "docs/install/requirements.md").read_text()
        self.assertIn('(../../tools/nonos_dev_image/kernel_fit.py#L', page)
        self.assertIn('"least_memory")', page)
        self.assertIn('"SYSTEM_MIB")', page)
        self.assertIn('"hold_or_stop")', page)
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

    def test_a_kernel_in_a_store_of_the_callers_own_is_read_there(self):
        for config, where in (("store = /own", "/own/nix/store/x"), ("cores = 2\nstore=/b", "/b/nix/store/x"),
                              ("store = daemon", "/nix/store/x"), ("", "/nix/store/x")):
            with mock.patch.dict("os.environ", {"NIX_CONFIG": config}):
                self.assertEqual(str(kernel_fit.paths.on_disk("/nix/store/x")), where)

    def test_a_kernel_short_of_stack_stops_the_build(self):
        sh, limit, read = self.built(elf((0, 0x100000, 400 * MIB)))
        with sh, limit, read, mock.patch.object(kernel_fit.kernel_stack, "refusal", return_value="short"):
            self.assertRaises(SystemExit, kernel_fit.check, "qemu-dev")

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
