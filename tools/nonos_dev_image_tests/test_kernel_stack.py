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

"""A fed import begun over a stream it put down sealed that stream's last
blocks under its begin, and the kernel stack of the task ran into its guard
page: the begin held some 18 KiB of its own. The deepest path of every
syscall, with the deepest interrupt on top, is measured from the kernel ELF
and held to the stack with 4 KiB left; here on a small kernel of named
frames, on a stack of 32 KiB."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_dev_image import kernel_stack as ks  # noqa: E402

K = "_RNvNtCs1_12nonos_kernel"
ENTRY = "syscall_entry_asm"
HANDLER = "syscall_handler"
FEED = K + "7syscall4data19sys_data_feed_begin"
BEGIN = K + "14blockfs_volume12stream_begin"
PAUSE = K + "14blockfs_volume5pause"
WRITE = K + "2fs7blockfs10write_file"
OTHER = K + "7syscall4time12sys_time_get"
LOOSE = K + "7syscall3cap13sys_cap_check"
ROUND = K + "4time5round"
BACK = K + "4time4back"
TIMER = "timer_trampoline"
TICK = K + "5timer4tick"
EXIT = K + "7process4exit8teardown"
FAULT = "page_fault_trampoline"
PANIC = K + "4boot5panic3end"

# Each function: its frame by its prologue, and its direct callees.
FRAMES = {
    ENTRY: (0x10, [HANDLER]),
    HANDLER: (0x20, [FEED, OTHER]),
    LOOSE: (0x10, []),
    FEED: (0x40, [BEGIN]),
    BEGIN: (0x7000, [PAUSE]),
    PAUSE: (0x100, [WRITE]),
    WRITE: (0x1000, [PANIC]),
    OTHER: (0x10, ["*", ROUND]),
    ROUND: (0x10, [BACK]),
    BACK: (0x10, [ROUND]),
    TIMER: (0x210, [TICK]),
    TICK: (0x300, [EXIT]),
    EXIT: (0x9000, []),
    FAULT: (0x8000, []),
    PANIC: (0x9000, []),
}


def kernel(frames, llvm=False):
    """`nm -S -n` and `objdump -d` text of a kernel of `frames`: each
    function two pushes, its sub from rsp in pages and a rest as stack
    probes, then its calls."""
    nm, dis, at = [], [], 0xFFFFFFFF80000000
    places = {}
    for name in frames:
        places[name] = at
        at += 0x1000
    for name, (frame, callees) in frames.items():
        a = places[name]
        nm.append(f"{a:016x} 0000000000000100 t {name}")
        dis.append(f"{a:016x} <{name}>:")
        body = ["push %rbp", "push %rbx"]
        rest = frame
        while rest > 0x1000:
            body += ["sub $0x1000,%rsp", "movq $0x0,(%rsp)"]
            rest -= 0x1000
        body.append(f"sub ${rest:#x},%rsp")
        body += ["call *%rax" if c == "*" else f"call {places[c]:x} <{c}>" for c in callees]
        body += ["add $0x8,%rsp", "pop %rbx", "pop %rbp", "ret"]
        for i, ins in enumerate(body):
            op, _, args = ins.partition(" ")
            if llvm:
                op = {"push": "pushq", "sub": "subq", "call": "callq", "ret": "retq"}.get(op, op)
                args = args.replace(",", ", ")
                if op == "callq" and not args.startswith("*"):
                    args = "0x" + args
                dis.append(f"{a + i * 4:x}:      \t{op}\t{args}  # comment")
            else:
                dis.append(f"{a + i * 4:x}:\t{op}  {args}")
    return "\n".join(nm), "\n".join(dis)


def measured(frames, llvm=False):
    nm, dis = kernel(frames, llvm)
    starts, names = ks.symbols(nm)
    return ks.graph(starts, names, dis)


def frame(size):
    return 8 + 2 * 8 + size


STACK = 32 * 1024
CHAIN = [ENTRY, HANDLER, FEED, BEGIN, PAUSE, WRITE]


class KernelStack(unittest.TestCase):
    def test_a_frame_is_its_prologue_with_its_probes(self):
        k = measured(FRAMES)
        self.assertEqual(k.own[BEGIN], frame(0x7000))
        self.assertEqual(k.own[HANDLER], frame(0x20))
        self.assertEqual(k.calls[HANDLER], {FEED, OTHER})
        self.assertEqual(k.blind, {OTHER})

    def test_llvm_and_binutils_read_the_same(self):
        a, b = measured(FRAMES), measured(FRAMES, llvm=True)
        self.assertEqual((a.own, a.calls, a.blind), (b.own, b.calls, b.blind))

    def test_every_syscall_has_its_deepest_path(self):
        k = measured(FRAMES)
        rows, unreached, _ = ks.measure(k, STACK)
        self.assertEqual([r[2] for r in rows], [FEED, OTHER])
        self.assertEqual(rows[0][1], sum(k.own[f] for f in CHAIN), "the panic end is not followed")
        self.assertEqual(rows[0][3], CHAIN)
        self.assertEqual(unreached, [LOOSE])
        extra, _ = ks.reserve(k)
        self.assertEqual(rows[0][0], STACK - rows[0][1] - extra, "what is left has the interrupt taken off")

    def test_the_reserve_is_the_deepest_gate_on_the_task_stack(self):
        k = measured(FRAMES)
        extra, gate = ks.reserve(k)
        self.assertEqual(gate, TIMER, "the page fault gate has a stack of its own")
        self.assertEqual(extra, ks.HW_FRAME + k.own[TIMER] + k.own[TICK], "a process end is from user mode")

    def test_a_begin_that_holds_its_stream_runs_off_the_stack(self):
        why = ks.refusal(measured(FRAMES), STACK)
        self.assertIsNotNone(why)
        self.assertIn(FEED, why)
        self.assertIn(TIMER, why)

    def test_a_begin_that_holds_a_pointer_fits(self):
        k = measured(dict(FRAMES, **{BEGIN: (0x100, [PAUSE])}))
        self.assertIsNone(ks.refusal(k, STACK))
        self.assertIsNotNone(ks.refusal(k, STACK // 4), "the stack is the one given")

    def test_four_kib_must_be_left_with_the_interrupt_on_top(self):
        fits = dict(FRAMES, **{BEGIN: (0x100, [PAUSE])})
        k = measured(fits)
        rows, _, (extra, _) = ks.measure(k, STACK)
        # The begin grown until 64 bytes fewer than LEFT are left.
        grown = dict(fits, **{BEGIN: (0x100 + rows[0][0] - ks.LEFT + 0x40, [PAUSE])})
        k = measured(grown)
        rows, _, (extra, _) = ks.measure(k, STACK)
        self.assertGreater(STACK - rows[0][1] - extra, 0, "the stack itself still holds it")
        self.assertIsNotNone(ks.refusal(k, STACK), "but not with 4 KiB left")

    def test_what_a_path_cannot_see_is_said_by_name(self):
        k = measured(dict(FRAMES, **{BEGIN: (0x100, [PAUSE])}))
        lines = ks.say(k, STACK)
        self.assertIn(f"kernel stack {STACK} bytes", lines[0])
        self.assertTrue(lines[1].startswith(f"deepest {FEED}: "), lines)
        self.assertIn(f"unbounded {LOOSE}: no direct call reaches it", lines)
        self.assertIn(f"unbounded {OTHER}: an indirect call in {OTHER}", lines)
        self.assertIn(f"unbounded {OTHER}: recursion through {ROUND}", lines)
        self.assertFalse([line for line in lines if FEED in line and "unbounded" in line])

    def test_the_stack_is_the_trees_x86_64_value(self):
        text = (ROOT / ks.CONSTANTS).read_text()
        self.assertIn('if cfg!(target_arch = "aarch64") { 32 * 1024 } else { 64 * 1024 };', text)
        self.assertEqual(ks.stack_of(ROOT), 64 * 1024)

    def test_a_tree_of_one_value_says_it(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / ks.CONSTANTS
            path.parent.mkdir(parents=True)
            path.write_text("pub const KERNEL_STACK_SIZE: usize = 32 * 1024;\n")
            self.assertEqual(ks.stack_of(d), 32 * 1024)
            path.write_text("pub const USER_STACK_SIZE: usize = 4096;\n")
            self.assertRaises(LookupError, ks.stack_of, d)

    def test_the_spin_window_is_the_same_stack(self):
        text = (ROOT / "src/smp/spin_watch.rs").read_text()
        self.assertIn('if cfg!(target_arch = "aarch64") { 32 * 1024 } else { 64 * 1024 };', text)

    def test_the_vmap_window_holds_every_tasks_stack(self):
        text = (ROOT / "src/kernel_core/process_spawn/kernel_stack.rs").read_text()
        self.assertIn("crate::process::core::table::MAX_TASKS * block <= crate::memory::layout::VMAP_SIZE as usize", text)
        self.assertIn("pub const VMAP_SIZE: u64 = 0x0000_0000_2000_0000;",
                      (ROOT / "src/memory/layout/constants/mmio.rs").read_text())

    def test_the_ist_gates_are_those_the_idt_gives_their_own_stack(self):
        text = (ROOT / "src/arch/x86_64/idt/ops/init_exceptions.rs").read_text()
        for vector, ist in ((2, "IST_NMI"), (8, "IST_DOUBLE_FAULT"), (13, "IST_GP"),
                            (14, "IST_PAGE_FAULT"), (18, "IST_MACHINE_CHECK"), (1, "IST_DEBUG")):
            self.assertRegex(text, rf"entries\[{vector}\] = IdtEntry::interrupt_gate\(isr_{vector}, KERNEL_CS, {ist},")
        irqs = (ROOT / "src/arch/x86_64/idt/ops/init_irqs.rs").read_text()
        self.assertIn("idt.entries[32] = IdtEntry::interrupt_gate(isr_32, KERNEL_CS, 0, DPL_KERNEL);", irqs)

    def test_a_live_stream_holds_its_writer_on_the_heap(self):
        feed = ROOT / "src/fs/blockfs_volume/import_feed"
        live = (feed / "live.rs").read_text()
        self.assertIn("    pub(super) stream: Box<FileStream>,\n", live)
        resume = (feed / "resume.rs").read_text()
        self.assertIn("#[inline(never)]\npub(super) fn resume(", resume)
        self.assertIn("FileStream::new_boxed().ok_or(VolumeError::NoMemory)?", resume)
        codec = (feed / "mark_codec.rs").read_text()
        self.assertIn("#[inline(never)]\npub(super) fn decode(", codec)
        self.assertIn("Some((hash, stream.boxed()?))", codec)
        one = (ROOT / "src/fs/blockfs_volume/import_one.rs").read_text()
        self.assertIn("FileStream::new_boxed().ok_or(VolumeError::NoMemory)?", one)

    def test_a_writer_is_boxed_out_of_line_and_never_by_panic(self):
        text = (ROOT / "src/fs/blockfs/file_stream.rs").read_text()
        self.assertIn("    #[inline(never)]\n    pub fn boxed(self)", text)
        self.assertIn("    #[inline(never)]\n    pub fn new_boxed()", text)
        self.assertIn("        if p.is_null() {\n            return None;\n        }", text)
        self.assertNotIn("Box::new(", text)

    def test_a_file_is_closed_and_sealed_in_place(self):
        close = (ROOT / "src/fs/blockfs/file_close.rs").read_text()
        self.assertIn("    tree: &mut TreeWriter,\n", close)
        seal = (ROOT / "src/fs/blockfs/file_stream_seal.rs").read_text()
        self.assertIn("    pub fn finish(\n        &mut self,", seal)
        self.assertIn("close_file(key, mount, node_lba, node, &mut self.tree, self.size)", seal)

    def test_the_image_build_holds_the_kernel_to_it(self):
        text = (ROOT / "tools/nonos_dev_image/kernel_fit.py").read_text()
        self.assertIn("why = kernel_stack.refusal(kernel, stack)", text)
        self.assertIn("kernel_stack.stack_of(paths.TREE)", text)


if __name__ == "__main__":
    unittest.main()
