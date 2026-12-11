#!/usr/bin/env python3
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
"""Boot the aarch64 kernel under QEMU virt and hold its serial log to the claims of one cell.

core               the core profile reaches its named markers in order, and no
                   trap, refusal or panic line appears on the way
trap-sp0           built with nonos-trap-proof-sp0: exactly one [TRAP] line for
                   the SP_EL0 vector, carrying the syndrome of `brk #0x5350`
                   (ESR 0xF2005350) and no FAR, which a breakpoint does not
                   write, a saved SPSR that says EL1 on SP_EL0, the SP_EL0 value
                   the proof loaded, and an ELR that points at that very
                   instruction in the image
trap-kernel-abort  built with nonos-trap-proof-kernel-abort: exactly two [TRAP]
                   lines, a kernel page fault whose ESR is a same-EL data abort
                   with a level 0 translation fault on a read, and the faulting
                   address with its access, both as the trap contract prints them
high-ram           the core image entered at EL2 the way m1n1 enters it on
                   Apple silicon: RAM only from 4 GiB, the kernel loaded at
                   HIGH_KERNEL and the device tree at HIGH_DTB above it. The
                   kernel must still move to TTBR1 and map its sections as
                   declared, which below 4 GiB alone it used to
esp                the ESP nonos-mk-arm-esp lays out, booted by edk2 rather than
                   -kernel: the kernel says it took the NONOS loader handoff
                   with its signature verified, then reaches the core markers,
                   and neither loader nor kernel prints a fatal line
esp-userspace      the same ESP built with a scratch device policy key, so it
                   also carries the loader trailer and a boot-root record the
                   kernel trusts: the kernel admits the loader, enters
                   userspace and the capsules of spawns init, with no trap, refusal,
                   fatal line or stop at the check of the loader on the way
trap-stack-overflow built with nonos-trap-proof-stack-overflow, on four CPUs:
                   CPU 1 recurses until its stack runs out, then the boot CPU,
                   whose stack is the one below CPU 1 in the stack window,
                   says it came through and does the same. Exactly two [TRAP]
                   lines, CPU 1 then those of CPU 0, each a kernel stack overflow on
                   that the window stack of CPU, a same-EL data abort with a
                   translation fault on a write, and a fault address and SP in
                   the unmapped half below that stack
trap-thread-stack  built with nonos-trap-proof-thread-stack: once the frame
                   allocator is up the boot CPU takes two thread stacks from
                   the stack window past the CPU stacks, writes the first and
                   frees it, finds its pages no longer translate, then
                   recurses on the second. Exactly one [TRAP] line, a kernel
                   stack overflow on that second stack with its fault address
                   and SP in the unmapped half below it
proof-timer-fiq    built with nonos-proof-timer-fiq, on four CPUs: each moves
                   the PPI of the timer to Group 0, which a GICv3 signals as an FIQ,
                   and says so; CPUs 1 to 3, idle once up, each take a hundred
                   ticks through the FIQ vectors. The boot CPU stops at the
                   check of the loader, masked, as in the core cell, whose
                   markers it must reach, with no trap or panic on the way
proof-sme          built with nonos-proof-sme: the boot CPU asks for a 512-bit
                   streaming vector, those of the M5, moves a pattern into SME Z, P,
                   ZA (and ZT0 with SME2) by the restore path and out by the
                   save path, and says it came back whole with its FPSR, that
                   entering streaming mode afresh zeroed it, and that a second
                   restore brought it back; that two slots switched by the
                   the halves of context switch, one in streaming mode with ZA
                   on and one in streaming mode alone, get back their own; that
                   a slot redirected mid-SME by a redirect delivery and op 2
                   halves gets back every byte after a handler used SME; that a
                   thread marked mid-SME gets a clean handler unit and every
                   byte back after op 2 (sme_redirect_thread_proof.rs); then
                   the core cell markers
proof-sme-nofa64   the proof-sme image on a core without FEAT_SME_FA64
                   (-cpu max,sme_fa64=off), as the M5 may be: the kernel
                   must say fa64=0, and the thread step must take Q from the
                   saved Z registers; every proof-sme claim holds
esp-capsules       esp-userspace with the capsules of the init built in (ARM_CAPSULES):
                   the kernel verifies the signature of each one and spawns it, and
                   says so for ramfs, keyring, entropy, crypto and vfs in turn;
                   none is reported not built in, and no stack runs out. Built
                   with capsule-serial-debug, init then runs proof_io, which
                   must pass the proof of the syscall boundary; then its ZA, its Z0
                   and P0 in streaming mode, and its TPIDR2_EL0 must come back
                   whole across 200 yields each, with no SME instruction
                   refused
apple-aic          the core image with the GIC node of the virt swapped for an AIC3 node
                   as Apple M3 and later name theirs, under a SoC name the
                   bindings do not list, and the ECAM host of the virt left out as an
                   Apple tree has none: the kernel finds the AIC by its
                   fallback name and says which revision and windows it found,
                   moves to TTBR1 with them mapped, reads the AIC capability
                   registers and refuses what it reads there, virt GIC
                   distributor, as the counts of no AIC, with no trap on the way
uboot-userspace    the esp-userspace ESP booted by the UEFI of U-Boot rather than
                   those of edk2, which is what runs after m1n1 on Apple silicon: U-Boot
                   says it started before anything else, and the boot then makes
                   every claim esp-userspace makes

QEMU boots the arm64 Image made from the ELF (arm64_image.py), as real
loaders do, with its device tree in x0. The kernel is a static PIE that
relocates itself, and an ELF of type ET_DYN is not a form every QEMU ELF
loader takes. virt places the Image at RAM base 0x4000_0000 plus text_offset
0x8_0000, which is the link address, so the ELR a trap reports is read
against the ELF unchanged.

A trap cell also fails if any kernel line follows the last [TRAP] line, or if
the boot reaches Core ready. QEMU is stopped as soon
as the cell has what it needs plus a short settle, or at the deadline. The log
is written whole for the lane to upload. --replay judges a saved log without
QEMU; --self-test proves each cell rejects the logs it must reject.
"""

import argparse
import re
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from arm64_image import image, text_offset  # noqa: E402
from check_kernel_elf import Elf, PF_X, PT_LOAD  # noqa: E402
import fdt_tree  # noqa: E402

QEMU_FLAGS = ["-M", "virt,gic-version=3", "-cpu", "max", "-m", "512", "-nographic",
              "-serial", "mon:stdio", "-device", "virtio-rng-pci"]
SETTLE_SECS = 3.0

# A boot without a NONOS loader has no evidence for the kernel check of the
# bootloader, so it must stop there, never start userspace (C-50).
STOP = "[ERROR] bootloader not admitted by the kernel's check; stopping"
CORE_MARKERS = ["[KSEC] 4/4 sections mapped as declared", "[NONOS] Core ready",
                "[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer", STOP]
NEVER = ["[TRAP]", "KERNEL FATAL TRAP", "[BOOT] refused", "KERNEL PANIC",
         "[UKERNEL] Entering userspace", "[INIT] Starting"]

# Booted through the NONOS loader under edk2, the kernel must say it took the
# the handoff of the loader with its signature verified before anything core prints,
# and the loader must not have stopped on a fatal error first.
HANDOFF = "[BOOT] NONOS loader handoff taken: kernel verified=1"
ESP_MARKERS = [HANDOFF] + CORE_MARKERS
ESP_NEVER = NEVER + ["[FATAL]"]
# The loader admitted on its own word, there being no TPM under QEMU, then the
# boot into userspace that the stop above holds every other cell short of.
ADMITTED = "[BOOT-ATTEST] bootloader self-reported, not measured: enrolled"
USER_DONE = "[INIT] Capsules spawned"
USER_MARKERS = [HANDOFF, "[KSEC] 4/4 sections mapped as declared", "[NONOS] Core ready", ADMITTED,
                "[UKERNEL] Entering userspace", "[INIT] Starting", USER_DONE]
USER_NEVER = ["[TRAP]", "KERNEL FATAL TRAP", "[BOOT] refused", "KERNEL PANIC", "[FATAL]",
              "bootloader refused", STOP]
# the capsules of the init, in the order init starts them (src/userspace/init).
CAPSULES_SPAWNED = [f"[{name}] capsule spawned" for name in ("RAMFS", "KEYRING", "ENTROPY", "CRYPTO", "VFS")]
# proof_io, which init starts last in an image with capsule-serial-debug:
# a clock read in a loop, then the syscall boundary refusals
# (userland/capsule_proof_io).
SYSCALL_PROOF = "[SYSCALL-PROOF] PASS time-loop invalid-number invalid-pointer invalid-size retired-enosys"
# Then SME at EL0 (capsule_proof_io/src/sme_el0.rs): offered to tasks, its
# ZA, Z0, P0 and TPIDR2_EL0 kept across yields, none of it refused.
SME_TRY = "[SME-EL0] trying SME at EL0"
SME_REFUSED = "[SME] refused: EL0 SME instruction"
SME_PASS = "[SME-EL0] PASS za, z0, p0 and tpidr2 kept across yields"
# The line of the kernel at its first SME open (fpu/sme_open.rs): the granted
# vector length, EZT0 as SMCR_EL1 holds it, and SMFR0.SMEver.
SME_GRANTED = "[SME] svl="
# The classes of Tide at EL0 (capsule_proof_io/src/tide_class.rs): dot and SME
# declared from the hwcap words of the kernel, the engine ranking dot first until
# hardware measures SME; then SME tiles against those of dot, bit for bit where
# the SMOPA of the unit is that of the architecture, or said to wait for hardware where
# it is not (that of QEMU 8.2), never FAIL.
TIDE_BEST = "[TIDE-CLASS] declared dot sme, best dot"
TIDE_PASS = "[TIDE-CLASS] sme against dot: "
# What an EL0 task sees a system call and a yield cost (capsule_proof_io/
# src/el0_bench.rs), the baseline the figures of the M5 are set against.
BENCH_EL0 = "[BENCH-EL0] syscall "
CAPSULE_MARKERS = USER_MARKERS[:-1] + CAPSULES_SPAWNED + [USER_DONE, SYSCALL_PROOF, SME_TRY, SME_GRANTED, SME_PASS,
                                                          TIDE_BEST, TIDE_PASS, BENCH_EL0]
CAPSULE_NEVER = USER_NEVER + ["not built into this kernel", "kernel stack overflow", "[SYSCALL-PROOF] FAIL",
                              SME_REFUSED, "[SME-EL0] FAIL", "[TIDE-CLASS] FAIL"]
# the GIC node of the virt rewritten as an AIC3 at the same address, with the register
# windows Linux apple,aic2 binding gives AIC2 and AIC3: core, then the event
# register. The SoC name is one the bindings do not list, so only the
# fallback can match. The node keeps the phandle of the GIC, so every
# interrupt-parent in the tree now names it.
AIC_BASE = 0x800_0000
AIC_CORE_SIZE = 0xC000
AIC_EVENT = AIC_BASE + AIC_CORE_SIZE
AIC_COMPATIBLE = ("apple,t8142-aic3", "apple,t8122-aic3")
AIC_LINE = (f"[DT] Apple AIC3 core=0x{AIC_BASE:016X}+0x{AIC_CORE_SIZE:016X} "
            f"event=0x{AIC_EVENT:016X}+0x{4:016X} interrupt-cells=3")
# The kernel takes the AIC, maps its windows and reads its capability
# registers. What it reads there is the GIC distributor of the virt, whose INFO3 slot
# (GICD_TYPER2) is zero, so it must refuse the counts, never bring an AIC up
# on them, and never fault on the way.
AIC_PROBED = ("[BOOT] refused: interrupt controller: "
              "the Apple AIC reports interrupt counts this kernel does not accept")
AIC_MARKERS = ["[NONOS] dtb at", AIC_LINE, "[MMU] the kernel runs from TTBR1", AIC_PROBED]
# The refusal is the claim here, so it leaves the refusal of NEVER out; any other
# refusal still fails the cell, having no AIC_PROBED in it.
AIC_NEVER = [n for n in NEVER if n != "[BOOT] refused"] + [
    "[NONOS] Core ready", "names no GIC", "does not drive yet", "[AIC] AIC3 up"]
# U-Boot banner, which it prints before it looks for anything to boot. edk2
# never prints it, so a boot that has it was that of U-Boot. The ESP and the claims
# are those of esp-userspace, as is what ends the run.
UBOOT = "U-Boot 20"
UBOOT_MARKERS = [UBOOT] + USER_MARKERS
# Apple RAM starts above 4 GiB and m1n1 loads the kernel there. virt RAM
# starts at 1 GiB, so the high-ram cell boots with 8 GiB, a device tree that
# declares only the part from 4 GiB, and a stub at the reset vector that does
# what m1n1 does: enter the Image at EL2, MMU off, x0 the tree.
HIGH_RAM_MIB = 8192
HIGH_KERNEL = 0x1_0008_0000
HIGH_DTB = 0x1_0800_0000
HIGH_DTB_LINE = f"[NONOS] dtb at 0x{HIGH_DTB:016X}"
HIGH_MARKERS = [HIGH_DTB_LINE, "[MMU] the kernel runs from TTBR1"] + CORE_MARKERS
HIGH_NEVER = NEVER + ["high alias incomplete", "W^X not held"]
# the memory node of the virt for HIGH_RAM_MIB, <0 0x40000000 2 0>, and the same RAM
# from 4 GiB up, <1 0 1 0x40000000>: one cell pair each, so the tree keeps
# its size and the property is rewritten in place.
VIRT_MEM_REG = bytes.fromhex("00000000400000000000000200000000")
HIGH_MEM_REG = bytes.fromhex("00000001000000000000000140000000")

# Apple M3 and later start RAM at 1 TiB (the device tree of an M5 gives
# dram-base 0x100_0000_0000), past the 512 GiB one level 0 entry spans.
# the RAM starts of the virt at 1 GiB, so the tera-ram cell gives QEMU enough to reach
# past 1 TiB, backed by a sparse file so none of it is allocated until
# touched, and declares only TERA_RAM_SIZE of it from TERA_RAM_BASE. The
# Image and the tree go inside that, entered at EL2 by the high-ram stub.
TERA_QEMU_GIB = 1040
TERA_RAM_BASE = 0x100_0000_0000
TERA_RAM_SIZE = 8 << 30
TERA_KERNEL = TERA_RAM_BASE + 0x8_0000
TERA_DTB = TERA_RAM_BASE + 0x800_0000
TERA_DTB_LINE = f"[NONOS] dtb at 0x{TERA_DTB:016X}"
TERA_MARKERS = [TERA_DTB_LINE, "[MMU] the kernel runs from TTBR1"] + CORE_MARKERS
TERA_NEVER = HIGH_NEVER + ["out of level 2 tables", "not identity mapped"]
# the memory node of the virt for TERA_QEMU_GIB from 1 GiB, <0 0x40000000 0x104 0>,
# and TERA_RAM_SIZE from 1 TiB, <0x100 0 2 0>, rewritten in place.
TERA_VIRT_MEM_REG = bytes.fromhex("0000000040000000" "0000010400000000")
TERA_MEM_REG = bytes.fromhex("0000010000000000" "0000000200000000")

# edk2 switches the console mode with CSI sequences that land mid-line.
CSI = re.compile(r"\x1b\[[0-9;?=]*[A-Za-z]")

HEX = r"0x([0-9A-F]{16})"
SP0_LINE = re.compile(rf"^\[TRAP\] SP_EL0 vector sync esr={HEX} elr={HEX} spsr={HEX} sp={HEX}$")
SP0_ESR = 0xF2005350
SP0_MARK = 0x0000535053505350
BRK_5350 = (0xD4200000 | (0x5350 << 5)).to_bytes(4, "little")
SPSR_M_EL1T = 0b0100

ABORT_LINE = re.compile(rf"^\[TRAP\] KERNEL FATAL TRAP: Page Fault esr={HEX} elr={HEX} sp={HEX} origin=EL1$")
ABORT_DETAIL = "[TRAP] far=0x0000400000000000 read not-present EL1"
# The EL1 physical PPI of the virt timer (src/arch/aarch64/timer/preemption).
FIQ_MOVED = [f"[FIQ-PROOF] cpu={cpu} tick intid=30 in Group 0" for cpu in range(4)]
FIQ_TOOK = [f"[FIQ-PROOF] cpu={cpu} took 100 ticks as FIQ" for cpu in (1, 2, 3)]
# SME at the 512-bit vector the proof asks for (src/arch/aarch64/fpu/sme_proof.rs).
SME_HELD = re.compile(r"^\[SME-PROOF\] svl=64 sme2=[01] saved=yes entering-zeroed=yes restored=yes$")
SME_SWITCH = "[SME-PROOF] switch: a=yes b=yes"
SME_REDIRECT = "[SME-REDIRECT] delivered=yes restored=yes handler-sme=discarded"
SME_THREAD = re.compile(r"^\[SME-REDIRECT\] thread: marked=yes entry-clean=yes handler-sme=yes z-p-za=yes "
                        r"zt0=(yes|none) q=yes svcr-fpsr-fpcr=yes tpidr2=yes$")
EC_DATA_ABORT_SAME = 0x25
DFSC_TRANSLATION_L0 = 0x04
WNR = 1 << 6

OVERFLOW_LINE = re.compile(rf"^\[TRAP\] kernel stack overflow cpu=(\d+) stack={HEX}\.\.{HEX} "
                           rf"esr={HEX} far={HEX} elr={HEX} spsr={HEX} sp={HEX}$")
OVERFLOW_THROUGH = "[TRAP-PROOF] cpu=1 stopped; the boot CPU's stack came through"
# src/arch/aarch64/mmu/stack_window.rs: CPU n stack is the lower half of
# slot n + 1, and the half below it is never mapped.
STACK_WINDOW = 0xFFFF_FE80_0000_0000
STACK_SLOT = 0x1_0000
STACK_SIZE = 0x8000
FRAME_SIZE = 304
DFSC_TRANSLATION = range(0x04, 0x08)
# src/arch/aarch64/mmu/thread_stacks.rs: thread slots start at the first
# 2 MiB the CPU stacks' nine level 3 tables leave free.
THREAD_FIRST = STACK_WINDOW + 9 * 0x20_0000
THREADS_TAKEN = re.compile(rf"^\[TRAP-PROOF\] thread stacks a={HEX} b={HEX} in use=(\d+)$")
THREAD_FREED = re.compile(r"^\[TRAP-PROOF\] stack a held 0x([0-9A-F]{16}) 0x([0-9A-F]{16}); "
                          r"freed=(\d) translates=(\d) in use=(\d+)$")


# The kernel TTBR1 alias of its image: KERNEL_SPACE_START plus the link
# address (src/arch/aarch64/mmu/geometry.rs), where it runs once `move_high`
# has moved it and said so on the console (src/arch/aarch64/boot/high.rs).
KERNEL_HIGH = 0xFFFF_8000_0000_0000
RUNS_HIGH = "[MMU] the kernel runs from TTBR1"


def image_address(lines, addr):
    """The link address an ELR names: itself, or those of its TTBR1 alias, once the
    log says the kernel moved there. Before that line a high ELR is no
    address of the image."""
    if addr >= KERNEL_HIGH and RUNS_HIGH in lines:
        return addr - KERNEL_HIGH
    return addr


def trap_lines(lines):
    return [line for line in lines if line.startswith("[TRAP]")]


def in_text(elf, addr):
    return elf is None or any(
        t == PT_LOAD and f & PF_X and v <= addr < v + m for t, f, v, m in elf.segments())


def judge_core(lines, elf, markers=CORE_MARKERS, never=NEVER):
    failed = []
    at = 0
    for marker in markers:
        hits = [i for i, line in enumerate(lines) if marker in line]
        if not hits:
            failed.append(f"marker never printed: {marker}")
        elif hits[0] < at:
            failed.append(f"marker out of order: {marker}")
        else:
            at = hits[0]
    for bad in never:
        for line in lines:
            if bad in line:
                failed.append(f"forbidden line: {line}")
    return failed


def judge_high(lines, elf):
    return judge_core(lines, elf, HIGH_MARKERS, HIGH_NEVER)


def judge_esp(lines, elf):
    return judge_core(lines, elf, ESP_MARKERS, ESP_NEVER)


def judge_userspace(lines, elf):
    return judge_core(lines, elf, USER_MARKERS, USER_NEVER)


def judge_capsules(lines, elf):
    return judge_core(lines, elf, CAPSULE_MARKERS, CAPSULE_NEVER)



def judge_tera(lines, elf):
    return judge_core(lines, elf, TERA_MARKERS, TERA_NEVER)


def judge_aic(lines, elf):
    return judge_core(lines, elf, AIC_MARKERS, AIC_NEVER)


def judge_uboot(lines, elf):
    """U-Boot banner as a line of its own, then the claims of esp-userspace."""
    failed = judge_core(lines, elf, UBOOT_MARKERS, USER_NEVER)
    if not any(line.startswith(UBOOT) for line in lines):
        failed.append(f"no line starts with U-Boot's banner, {UBOOT!r}")
    return failed


def judge_sp0(lines, elf):
    failed = []
    traps = trap_lines(lines)
    if len(traps) != 1:
        failed.append(f"want exactly one [TRAP] line, got {len(traps)}")
    match = next((SP0_LINE.match(t) for t in traps if SP0_LINE.match(t)), None)
    if not match:
        return failed + ["no line of the form `[TRAP] SP_EL0 vector sync esr=.. elr=.. spsr=.. sp=..`"]
    esr, elr, spsr, sp = (int(g, 16) for g in match.groups())
    if esr != SP0_ESR:
        failed.append(f"esr {esr:#x}, want {SP0_ESR:#x} (EC 0x3C, IL, imm 0x5350)")
    if spsr & 0xF != SPSR_M_EL1T:
        failed.append(f"saved SPSR.M {spsr & 0xF:#06b}, want {SPSR_M_EL1T:#06b} (EL1 on SP_EL0)")
    if sp != SP0_MARK:
        failed.append(f"sp {sp:#x}, want the SP_EL0 the proof loaded, {SP0_MARK:#x}")
    if not in_text(elf, image_address(lines, elr)):
        failed.append(f"elr {elr:#x} lies in no executable segment of the image")
    elif elf is not None and elf.read(image_address(lines, elr), 4) != BRK_5350:
        failed.append(f"the instruction at elr {elr:#x} is not `brk #0x5350`")
    return failed + ran_on(lines)


def judge_timer_fiq(lines, elf):
    failed = [f"never printed: {line}" for line in FIQ_MOVED + FIQ_TOOK if line not in lines]
    failed += [f"forbidden line: {line}" for line in lines
               if "left in Group 1" in line or "FIQ EL" in line]
    return failed + judge_core(lines, elf)


def judge_sme(lines, elf):
    sme = [line for line in lines if line.startswith("[SME-PROOF]")]
    held = len(sme) == 2 and SME_HELD.match(sme[0]) and sme[1] == SME_SWITCH
    failed = [] if held else [f"SME proof lines: {sme}"]
    redirect = [line for line in lines if line.startswith("[SME-REDIRECT]")]
    if redirect[:1] != [SME_REDIRECT]:
        failed.append(f"want `{SME_REDIRECT}` first, got {redirect}")
    thread = SME_THREAD.match(redirect[1]) if len(redirect) == 2 else None
    # ZT0 is held with SME2 and only then: the line of the round trip says which.
    sme2 = held and sme[0].split()[2] == "sme2=1"
    if not thread or (thread.group(1) == "yes") != sme2:
        failed.append(f"want the thread redirect's line second, its zt0 as sme2 says, got {redirect}")
    return failed + judge_core(lines, elf)


def judge_sme_nofa64(lines, elf):
    granted = [line for line in lines if line.startswith(SME_GRANTED)]
    failed = [] if len(granted) == 1 and granted[0].endswith(" fa64=0") else [
        f"want one [SME] line ending fa64=0, got {granted}"]
    return failed + judge_sme(lines, elf)


def judge_abort(lines, elf):
    failed = []
    traps = trap_lines(lines)
    if len(traps) != 2:
        failed.append(f"want exactly two [TRAP] lines, got {len(traps)}")
    match = next((ABORT_LINE.match(t) for t in traps if ABORT_LINE.match(t)), None)
    if not match:
        return failed + ["no line of the form `[TRAP] KERNEL FATAL TRAP: Page Fault esr=.. elr=.. sp=.. origin=EL1`"]
    esr, elr, _ = (int(g, 16) for g in match.groups())
    if (esr >> 26) & 0x3F != EC_DATA_ABORT_SAME:
        failed.append(f"esr {esr:#x} has EC {(esr >> 26) & 0x3F:#x}, want {EC_DATA_ABORT_SAME:#x} (data abort, same EL)")
    if esr & 0x3F != DFSC_TRANSLATION_L0:
        failed.append(f"esr {esr:#x} has DFSC {esr & 0x3F:#x}, want {DFSC_TRANSLATION_L0:#x} (level 0 translation)")
    if esr & WNR:
        failed.append(f"esr {esr:#x} says write, the proof reads")
    if not in_text(elf, image_address(lines, elr)):
        failed.append(f"elr {elr:#x} lies in no executable segment of the image")
    if traps.count(ABORT_DETAIL) != 1 or traps.index(ABORT_DETAIL) != traps.index(match.group(0)) + 1:
        failed.append(f"the report is not followed by `{ABORT_DETAIL}`")
    return failed + ran_on(lines)


def judge_overflow(lines, elf):
    failed = []
    traps = trap_lines(lines)
    if len(traps) != 2:
        failed.append(f"want exactly two [TRAP] lines, got {len(traps)}")
    seen = []
    for line in traps:
        match = OVERFLOW_LINE.match(line)
        if not match:
            failed.append(f"not a stack overflow report: {line}")
            continue
        cpu = int(match.group(1))
        seen.append(cpu)
        failed += overflow_faults(match, STACK_WINDOW + (cpu + 1) * STACK_SLOT, lines, elf)
    if seen != [1, 0]:
        failed.append(f"overflow reports for CPUs {seen}, want CPU 1's then CPU 0's")
    if OVERFLOW_THROUGH not in lines:
        failed.append(f"never printed: {OVERFLOW_THROUGH}")
    elif len(traps) == 2 and not lines.index(traps[0]) < lines.index(OVERFLOW_THROUGH) < lines.index(traps[1]):
        failed.append("the boot CPU's line is not between the two reports")
    failed += [f"forbidden line: {line}" for line in lines
               if "never stopped" in line or "came back" in line or "KERNEL FATAL TRAP" in line]
    return failed + ran_on(lines)


def overflow_faults(match, want_low, lines, elf):
    """What is wrong with one stack overflow report, against the stack whose
    bottom is `want_low`."""
    failed = []
    cpu = int(match.group(1))
    low, high, esr, far, elr, _, sp = (int(g, 16) for g in match.groups()[1:])
    if (low, high) != (want_low, want_low + STACK_SIZE):
        failed.append(f"cpu {cpu}: stack {low:#x}..{high:#x}, want the window slot "
                      f"{want_low:#x}..{want_low + STACK_SIZE:#x}")
    if (esr >> 26) & 0x3F != EC_DATA_ABORT_SAME:
        failed.append(f"cpu {cpu}: esr {esr:#x} is not a same-EL data abort")
    if esr & 0x3F not in DFSC_TRANSLATION or not esr & WNR:
        failed.append(f"cpu {cpu}: esr {esr:#x} is not a translation fault on a write")
    if not low - (STACK_SLOT - STACK_SIZE) <= far < low:
        failed.append(f"cpu {cpu}: far {far:#x} is not in the unmapped half below its stack")
    if not low - (STACK_SLOT - STACK_SIZE) <= sp < low + FRAME_SIZE:
        failed.append(f"cpu {cpu}: sp {sp:#x} is not at the bottom of its stack")
    if not in_text(elf, image_address(lines, elr)):
        failed.append(f"cpu {cpu}: elr {elr:#x} lies in no executable segment of the image")
    return failed


def judge_thread_stack(lines, elf):
    failed = []
    taken = next((THREADS_TAKEN.match(line) for line in lines if THREADS_TAKEN.match(line)), None)
    freed = next((THREAD_FREED.match(line) for line in lines if THREAD_FREED.match(line)), None)
    if not taken:
        return ["never printed the two thread stacks it took"]
    a, b = int(taken.group(1), 16), int(taken.group(2), 16)
    for name, top in (("a", a), ("b", b)):
        if not (top - STACK_SIZE - THREAD_FIRST) % STACK_SLOT == 0 or top - STACK_SIZE < THREAD_FIRST:
            failed.append(f"stack {name} top {top:#x} is not a thread slot of the window")
    if taken.group(3) != "2":
        failed.append(f"{taken.group(3)} thread slots in use after taking two")
    if not freed:
        failed.append("never said what freeing stack a did")
    elif freed.groups() != ("0000000000005A5A", "000000000000A5A5", "1", "0", "1"):
        failed.append(f"stack a after free: {freed.group(0)}")
    traps = trap_lines(lines)
    if len(traps) != 1:
        failed.append(f"want exactly one [TRAP] line, got {len(traps)}")
    match = next((OVERFLOW_LINE.match(t) for t in traps if OVERFLOW_LINE.match(t)), None)
    if not match:
        return failed + ["no stack overflow report"]
    failed += overflow_faults(match, b - STACK_SIZE, lines, elf)
    last = max(i for i, line in enumerate(lines) if line.startswith("[TRAP]"))
    return failed + [f"the boot ran past the trap: {line}" for line in lines[last + 1:]
                     if line.strip() and not line.startswith("qemu-system-")]


def ran_on(lines):
    """A terminal trap parks the CPU, so no kernel line may follow the last one."""
    failed = [f"the boot reached Core ready: {line}" for line in lines if "[NONOS] Core ready" in line]
    last = max((i for i, line in enumerate(lines) if line.startswith("[TRAP]")), default=len(lines))
    return failed + [f"the boot ran past the trap: {line}" for line in lines[last + 1:]
                     if line.strip() and not line.startswith("qemu-system-")]


CELLS = {
    "core": (judge_core, lambda lines: STOP in "\n".join(lines)),
    "trap-sp0": (judge_sp0, lambda lines: any(SP0_LINE.match(t) for t in trap_lines(lines))),
    "trap-kernel-abort": (judge_abort, lambda lines: ABORT_DETAIL in lines),
    "high-ram": (judge_high, lambda lines: STOP in "\n".join(lines)),
    "tera-ram": (judge_tera, lambda lines: STOP in "\n".join(lines)),
    "apple-aic": (judge_aic, lambda lines: any(s in "\n".join(lines) for s in ("[BOOT] refused", STOP))),
    # edk2 restarts the loader after a fatal refusal, so that ends the run too.
    "esp": (judge_esp, lambda lines: any(s in "\n".join(lines) for s in (STOP, "[FATAL]"))),
    "esp-userspace": (judge_userspace,
                      lambda lines: any(s in "\n".join(lines) for s in (USER_DONE, STOP, "[FATAL]"))),
    "trap-stack-overflow": (judge_overflow,
                            lambda lines: sum(bool(OVERFLOW_LINE.match(t)) for t in trap_lines(lines)) >= 2),
    "trap-thread-stack": (judge_thread_stack,
                          lambda lines: any(OVERFLOW_LINE.match(t) for t in trap_lines(lines))),
    "proof-timer-fiq": (judge_timer_fiq, lambda lines: all(line in lines for line in FIQ_TOOK)),
    "proof-sme": (judge_sme, lambda lines: STOP in "\n".join(lines)),
    "proof-sme-nofa64": (judge_sme_nofa64, lambda lines: STOP in "\n".join(lines)),
    "esp-capsules": (judge_capsules,
                     lambda lines: any(s in "\n".join(lines) for s in (BENCH_EL0, "[TIDE-CLASS] FAIL",
                                                                       "[SME-EL0] FAIL", SME_REFUSED,
                                                                       "[SYSCALL-PROOF] FAIL", STOP, "[FATAL]", "[TRAP]"))),
    "uboot-userspace": (judge_uboot,
                        lambda lines: any(s in "\n".join(lines) for s in (USER_DONE, STOP, "[FATAL]", "[TRAP]"))),
}
# What a cell boots with beyond QEMU_FLAGS.
CELL_FLAGS = {"trap-stack-overflow": ["-smp", "4"], "proof-timer-fiq": ["-smp", "4"],
              # QEMU takes the last -cpu it is given.
              "proof-sme-nofa64": ["-cpu", "max,sme_fa64=off"]}


def with_gic(flags, version):
    """`flags` with the GIC of the virt set to `version` (2 or 3) wherever it is
    named. The kernel drives either, from the device tree; the hardware
    matrix boots the core cell on both."""
    return [f.replace("gic-version=3", f"gic-version={version}") if f.startswith("virt,") else f
            for f in flags]


def kernel_args(elf, cell):
    """The -kernel of QEMU on the Image of the ELF, as virt places it at the link address."""
    img = image(elf)
    if text_offset(img) != 0x8_0000:
        raise ValueError(f"text_offset {text_offset(img):#x}: ELR would not match the ELF")
    img_path = Path(tempfile.mkdtemp()) / "kernel.img"
    img_path.write_bytes(img)
    return QEMU_FLAGS + CELL_FLAGS.get(cell, []) + ["-kernel", str(img_path)]


def mov64(rd, value, op=0xD2800000):
    """MOVZ then MOVK for each 16 bits of `value` into x`rd`."""
    words = []
    for hw in range(4):
        words.append(op | hw << 21 | ((value >> (16 * hw)) & 0xFFFF) << 5 | rd)
        op = 0xF2800000
    return words


def m1n1_stub(dtb, entry):
    """x0 = dtb, x1-x3 = 0, branch to entry: the state of the arm64 boot protocol,
    at EL2 with the MMU off, as the reset of QEMU leaves it for -bios."""
    orr_zero = [0xAA1F03E0 | rd for rd in (1, 2, 3)]
    words = mov64(0, dtb) + orr_zero + mov64(4, entry) + [0xD61F0080]
    return b"".join(w.to_bytes(4, "little") for w in words)


def high_args(qemu, elf):
    """The Image at HIGH_KERNEL with a tree that has no RAM below 4 GiB."""
    img = image(elf)
    tmp = Path(tempfile.mkdtemp())
    machine = "virt,gic-version=3,virtualization=on"
    stock = tmp / "virt.dtb"
    subprocess.run([qemu, "-M", f"{machine},dumpdtb={stock}", "-cpu", "max", "-smp", "4",
                    "-m", str(HIGH_RAM_MIB), "-nographic", "-device", "virtio-rng-pci"],
                   check=True, capture_output=True)
    tree = stock.read_bytes()
    if tree.count(VIRT_MEM_REG) != 1:
        raise ValueError("virt's tree does not have exactly one memory reg of the expected shape")
    (tmp / "high.dtb").write_bytes(tree.replace(VIRT_MEM_REG, HIGH_MEM_REG))
    (tmp / "kernel.img").write_bytes(img)
    (tmp / "stub.bin").write_bytes(m1n1_stub(HIGH_DTB, HIGH_KERNEL))
    return ["-M", machine, "-cpu", "max", "-smp", "4", "-m", str(HIGH_RAM_MIB), "-nographic",
            "-serial", "mon:stdio", "-device", "virtio-rng-pci", "-bios", str(tmp / "stub.bin"),
            "-device", f"loader,file={tmp / 'high.dtb'},addr={HIGH_DTB:#x},force-raw=on",
            "-device", f"loader,file={tmp / 'kernel.img'},addr={HIGH_KERNEL:#x},force-raw=on"]


def tera_args(qemu, elf):
    """The Image at TERA_KERNEL with a tree that has RAM only from 1 TiB."""
    img = image(elf)
    tmp = Path(tempfile.mkdtemp())
    machine = "virt,gic-version=3,virtualization=on,highmem=on"
    size = f"{TERA_QEMU_GIB}G"
    backing = tmp / "ram.img"
    with open(backing, "wb") as f:
        f.truncate(TERA_QEMU_GIB << 30)
    ram = ["-m", size, "-object", f"memory-backend-file,id=ram,size={size},mem-path={backing},share=on",
           "-machine", "memory-backend=ram"]
    stock = tmp / "virt.dtb"
    subprocess.run([qemu, "-M", f"{machine},dumpdtb={stock}", "-cpu", "max", "-smp", "4", *ram,
                    "-nographic", "-device", "virtio-rng-pci"], check=True, capture_output=True)
    tree = stock.read_bytes()
    if tree.count(TERA_VIRT_MEM_REG) != 1:
        raise ValueError("virt's tree does not have exactly one memory reg of the expected shape")
    (tmp / "tera.dtb").write_bytes(tree.replace(TERA_VIRT_MEM_REG, TERA_MEM_REG))
    (tmp / "kernel.img").write_bytes(img)
    (tmp / "stub.bin").write_bytes(m1n1_stub(TERA_DTB, TERA_KERNEL))
    return ["-M", machine, "-cpu", "max", "-smp", "4", *ram, "-nographic",
            "-serial", "mon:stdio", "-device", "virtio-rng-pci", "-bios", str(tmp / "stub.bin"),
            "-device", f"loader,file={tmp / 'tera.dtb'},addr={TERA_DTB:#x},force-raw=on",
            "-device", f"loader,file={tmp / 'kernel.img'},addr={TERA_KERNEL:#x},force-raw=on"]


def aic_args(qemu, elf):
    """The core image with the tree of the virt, its GIC node made an AIC3."""
    tmp = Path(tempfile.mkdtemp())
    stock = tmp / "virt.dtb"
    subprocess.run([qemu, "-M", f"{QEMU_FLAGS[1]},dumpdtb={stock}", *QEMU_FLAGS[2:]],
                   check=True, capture_output=True)
    root, rsv = fdt_tree.parse(stock.read_bytes())
    gics = [n for n in root.walk() if "arm,gic-v3" in fdt_tree.compatible(n)]
    if len(gics) != 1 or gics[0].get("phandle") is None:
        raise ValueError("virt's tree does not have exactly one GICv3 node with a phandle")
    gic = gics[0]
    gic.name = f"interrupt-controller@{AIC_BASE:x}"
    gic.props = [("phandle", gic.get("phandle")),
                 ("compatible", fdt_tree.strings(*AIC_COMPATIBLE)),
                 ("#interrupt-cells", fdt_tree.cells(3)),
                 ("interrupt-controller", b""),
                 ("reg", fdt_tree.cells(0, AIC_BASE, 0, AIC_CORE_SIZE, 0, AIC_EVENT, 0, 4)),
                 ("reg-names", fdt_tree.strings("core", "event"))]
    gic.children = []
    # the generic ECAM host of the virt routes its INTx to the GIC this replaced. An
    # The PCIe of Apple machine is apple,pcie, a host the kernel does not parse,
    # so its tree has no such routes for the kernel to refuse.
    pcie = [n for n in root.children if "pci-host-ecam-generic" in fdt_tree.compatible(n)]
    if len(pcie) != 1:
        raise ValueError("virt's tree does not have exactly one generic ECAM host at its root")
    root.children.remove(pcie[0])
    (tmp / "aic.dtb").write_bytes(fdt_tree.build(root, rsv))
    return kernel_args(elf, "apple-aic") + ["-dtb", str(tmp / "aic.dtb")]


def esp_args(esp, firmware, varstore):
    """edk2 booting the ESP, with acpi=off so it publishes the device tree the
    loader needs. The variable store is a copy, never the file of the firmware."""
    vars_copy = Path(tempfile.mkdtemp()) / "vars.fd"
    vars_copy.write_bytes(Path(varstore).read_bytes())
    flags = [f if f != "virt,gic-version=3" else "virt,gic-version=3,acpi=off" for f in QEMU_FLAGS]
    flags = [f if f != "512" else "1024" for f in flags]
    return flags + ["-smp", "4",
                    "-drive", f"if=pflash,format=raw,readonly=on,file={firmware}",
                    "-drive", f"if=pflash,format=raw,file={vars_copy}",
                    "-drive", f"format=raw,file=fat:rw:{esp}"]


def uboot_args(esp, uboot):
    """U-Boot qemu_arm64 build as the firmware, finding the ESP on a
    virtio disk as its distro boot does, with no variable store: U-Boot keeps
    none on virt. The machine is the one esp_args boots."""
    flags = [f if f != "512" else "1024" for f in QEMU_FLAGS]
    return flags + ["-smp", "4", "-bios", str(uboot),
                    "-drive", f"if=none,id=esp,format=raw,file=fat:rw:{esp}",
                    "-device", "virtio-blk-pci,drive=esp"]


def boot(qemu, args, cell, deadline, log_path):
    """Run QEMU until the cell is satisfied plus a settle, or the deadline."""
    proc = subprocess.Popen([qemu, *args],
                            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT)
    lines = []
    reader = threading.Thread(target=lambda: lines.extend(
        CSI.sub("", raw.decode("utf-8", "replace")).rstrip("\r\n") for raw in proc.stdout),
        daemon=True)
    reader.start()
    done = CELLS[cell][1]
    started = time.monotonic()
    satisfied_at = None
    while time.monotonic() - started < deadline and proc.poll() is None:
        if satisfied_at is None and done(list(lines)):
            satisfied_at = time.monotonic()
        if satisfied_at is not None and time.monotonic() - satisfied_at >= SETTLE_SECS:
            break
        time.sleep(0.2)
    proc.kill()
    proc.wait()
    reader.join(timeout=5)
    elapsed = time.monotonic() - started
    log_path.write_text("\n".join(lines) + "\n")
    return lines, elapsed, satisfied_at is not None


def self_test():
    good_sp0 = ["[NONOS] dtb at 0x0000000000000000",
                "[TRAP] SP_EL0 vector sync esr=0x00000000F2005350 "
                "elr=0x0000000040110110 spsr=0x00000000600003C4 sp=0x0000535053505350"]
    good_abort = ["[TRAP] KERNEL FATAL TRAP: Page Fault esr=0x0000000096000004 "
                  "elr=0x00000000400C6D5C sp=0x000000004140FB80 origin=EL1", ABORT_DETAIL]
    good_core = CORE_MARKERS[:]
    sme1 = "[SME-PROOF] svl=64 sme2=0 saved=yes entering-zeroed=yes restored=yes"
    sme_thread = "[SME-REDIRECT] thread: marked=yes entry-clean=yes handler-sme=yes z-p-za=yes zt0=none q=yes " \
        "svcr-fpsr-fpcr=yes tpidr2=yes"
    good_sme = [sme1, SME_SWITCH, SME_REDIRECT, sme_thread]
    good_sme2 = [sme1.replace("sme2=0", "sme2=1"), SME_SWITCH, SME_REDIRECT, sme_thread.replace("zt0=none", "zt0=yes")]
    good_thread = [
        "[TRAP-PROOF] thread stacks a=0xFFFFFE8001208000 b=0xFFFFFE8001218000 in use=2",
        "[TRAP-PROOF] stack a held 0x0000000000005A5A 0x000000000000A5A5; freed=1 translates=0 in use=1",
        "[TRAP-PROOF] cpu=0 recursing from sp=0xFFFFFE8001217DB0",
        "[TRAP] kernel stack overflow cpu=0 stack=0xFFFFFE8001210000..0xFFFFFE8001218000 "
        "esr=0x0000000096000047 far=0xFFFFFE800120FFC0 elr=0xFFFF8000401ED85C "
        "spsr=0x0000000000400005 sp=0xFFFFFE800120FFD0",
    ]
    good_overflow = [
        "[TRAP-PROOF] cpu=1 recursing from sp=0xFFFFFE8000027DA0",
        "[TRAP] kernel stack overflow cpu=1 stack=0xFFFFFE8000020000..0xFFFFFE8000028000 "
        "esr=0x0000000096000047 far=0xFFFFFE800001FFB0 elr=0xFFFF8000400E9820 "
        "spsr=0x00000000004003C5 sp=0xFFFFFE800001FFC0",
        OVERFLOW_THROUGH,
        "[TRAP-PROOF] cpu=0 recursing from sp=0xFFFFFE8000017C10",
        "[TRAP] kernel stack overflow cpu=0 stack=0xFFFFFE8000010000..0xFFFFFE8000018000 "
        "esr=0x0000000096000047 far=0xFFFFFE800000FFA0 elr=0xFFFF8000400E9820 "
        "spsr=0x0000000000400005 sp=0xFFFFFE800000FFB0",
    ]
    # What the boot printed with the vectors' stack check taken out: CPU 1
    # fault walked through the guard into the boot the stack of CPU.
    unchecked_overflow = [
        "[TRAP-PROOF] cpu=1 recursing from sp=0xFFFFFE8000027DA0",
        "[TRAP] KERNEL FATAL TRAP: Arithmetic esr=0x0000000096000047 elr=0xFFFF8000400E7FEC "
        "sp=0xFFFFFE8000017F80 origin=EL1",
        "[TRAP-PROOF] cpu=1 never stopped",
        "[TRAP-PROOF] cpu=0 recursing from sp=0xFFFFFE8000017C10",
    ]
    cases = [
        ("core", good_core, True),
        ("core", good_core[:3], False),
        ("core", [good_core[1], good_core[0]] + good_core[2:], False),
        ("core", good_core + ["[BOOT] refused: interrupt controller: x, mpidr=0x0000000000000000"], False),
        ("core", good_core + ["!!! KERNEL PANIC !!!"], False),
        ("core", good_core + ["[UKERNEL] Entering userspace"], False),
        ("core", good_core[:2] + ["[UKERNEL] Entering userspace", "[INIT] Starting"], False),
        ("trap-sp0", good_sp0, True),
        ("trap-sp0", [good_sp0[1].replace("F2005350", "F2005351")], False),
        ("trap-sp0", [good_sp0[1].replace("600003C4", "600003C5")], False),
        ("trap-sp0", good_sp0 + good_sp0[1:], False),
        ("trap-sp0", good_sp0 + ["[NONOS] Core ready"], False),
        ("trap-sp0", [good_sp0[1].replace("0x0000535053505350", "0x000000004140FB80")], False),
        ("trap-sp0", [good_sp0[1].replace(" elr=", " far=0x0000000000000000 elr=")], False),
        ("trap-sp0", good_sp0 + ["[NONOS] no usable device tree, assuming QEMU virt"], False),
        ("trap-sp0", good_sp0 + ["qemu-system-aarch64: terminating on signal 15"], True),
        ("trap-kernel-abort", good_abort, True),
        ("trap-kernel-abort", [good_abort[0].replace("96000004", "96000005"), ABORT_DETAIL], False),
        ("trap-kernel-abort", [good_abort[0].replace("96000004", "96000044"), ABORT_DETAIL], False),
        ("trap-kernel-abort", [good_abort[0].replace("96000004", "92000004"), ABORT_DETAIL], False),
        ("trap-kernel-abort", good_abort[:1], False),
        ("trap-kernel-abort", [ABORT_DETAIL, good_abort[0]], False),
        ("trap-kernel-abort", good_abort + ["[TRAP-PROOF] read of an unmapped address returned 0x0"], False),
        ("high-ram", HIGH_MARKERS, True),
        ("tera-ram", TERA_MARKERS, True),
        ("tera-ram", HIGH_MARKERS, False),
        ("tera-ram", TERA_MARKERS[:1] + ["[MMU] high alias incomplete: the kernel stays one to one"]
         + TERA_MARKERS[1:], False),
        ("tera-ram", TERA_MARKERS[:1] + ["[MMU] out of level 2 tables: RAM past here is not identity mapped"]
         + TERA_MARKERS[1:], False),
        ("tera-ram", [m.replace("4/4", "3/4") for m in TERA_MARKERS], False),
        ("high-ram", good_core, False),
        ("high-ram", HIGH_MARKERS[1:], False),
        ("high-ram", HIGH_MARKERS + ["[MMU] high alias incomplete: the kernel stays one to one"], False),
        ("high-ram", [m.replace("4/4", "3/4") for m in HIGH_MARKERS], False),
        ("esp", [HANDOFF] + good_core, True),
        ("apple-aic", AIC_MARKERS, True),
        ("apple-aic", ["[NONOS] dtb at 0x0000000048000000",
                       "[BOOT] refused: device tree: the device tree names no GIC or AIC this kernel drives"], False),
        # Recognised and refused at the tree, as before the AIC had a driver.
        ("apple-aic", AIC_MARKERS[:2] + ["[BOOT] refused: device tree: the device tree names an Apple AIC, "
                                         "which this kernel does not drive yet"], False),
        ("apple-aic", AIC_MARKERS[:3], False),
        ("apple-aic", AIC_MARKERS[:2] + AIC_MARKERS[3:], False),
        ("apple-aic", AIC_MARKERS[:3] + ["[TRAP] KERNEL FATAL TRAP: Data Abort esr=0x0000000096000010 "
                                         "elr=0xFFFF800040123456 sp=0xFFFFFF0000017000 origin=EL1"], False),
        ("apple-aic", AIC_MARKERS[:3] + ["[AIC] AIC3 up: 288 interrupts on 1 die(s), every one masked",
                                         "[BOOT] refused: interrupt controller: x"], False),
        ("apple-aic", AIC_MARKERS[:3] + ["[BOOT] refused: interrupt controller: "
                                         "the Apple AIC's registers run past its core window"], False),
        ("apple-aic", [AIC_MARKERS[0], AIC_LINE.replace("AIC3", "AIC2")] + AIC_MARKERS[2:], False),
        ("apple-aic", [AIC_MARKERS[0], AIC_LINE.replace("interrupt-cells=3", "interrupt-cells=4")]
         + AIC_MARKERS[2:], False),
        ("apple-aic", good_core, False),
        ("apple-aic", AIC_MARKERS[:2] + ["[BOOT] refused: device tree: "
                                         "a cell count or interrupt specifier is unreadable"], False),
        ("uboot-userspace", UBOOT_MARKERS, True),
        ("uboot-userspace", ["U-Boot 2026.07 (Jan 01 1980 - 00:00:00 +0000)"] + USER_MARKERS, True),
        ("uboot-userspace", USER_MARKERS, False),
        ("uboot-userspace", USER_MARKERS[:1] + [UBOOT] + USER_MARKERS[1:], False),
        ("uboot-userspace", ["[BOOT] " + UBOOT] + USER_MARKERS, False),
        ("uboot-userspace", UBOOT_MARKERS[:-1], False),
        ("uboot-userspace", UBOOT_MARKERS[:5] + ["[BOOT-ATTEST] bootloader refused, code 203", STOP], False),
        ("uboot-userspace", UBOOT_MARKERS[:-1] + ["[TRAP] KERNEL FATAL TRAP: Page Fault esr=0x000000009600004F "
                                                  "elr=0xFFFF8000758198E4 sp=0xFFFFFF00000171A0 origin=EL1",
                                                  USER_DONE], False),
        ("esp-userspace", USER_MARKERS, True),
        ("esp-capsules", CAPSULE_MARKERS, True),
        ("esp-capsules", CAPSULE_MARKERS[:-1], False),
        ("esp-capsules", CAPSULE_MARKERS[:-1] + [SME_REFUSED + ", not offered, pid=7 elr=0x0 signal=SIGILL"], False),
        ("esp-capsules", CAPSULE_MARKERS[:-1] + ["[SME-EL0] FAIL za"], False),
        ("esp-capsules", CAPSULE_MARKERS[:-1] + ["[TIDE-CLASS] FAIL sme and dot differ"], False),
        ("esp-capsules", USER_MARKERS, False),
        ("esp-capsules", CAPSULE_MARKERS[:-1], False),
        ("esp-capsules", CAPSULE_MARKERS[:-1] + ["[SYSCALL-PROOF] FAIL loop"], False),
        ("esp-capsules", USER_MARKERS[:-1] + ["[ERROR] RAMFS: not built into this kernel"] + CAPSULES_SPAWNED[1:]
         + [USER_DONE], False),
        ("esp-capsules", USER_MARKERS[:-1] + [CAPSULES_SPAWNED[1], CAPSULES_SPAWNED[0]] + CAPSULES_SPAWNED[2:]
         + [USER_DONE], False),
        ("esp-capsules", USER_MARKERS[:-1] + ["[TRAP] kernel stack overflow cpu=0 stack=0xFFFFFE8000010000.."
                                              "0xFFFFFE8000018000 esr=0x0000000096000047"], False),
        ("esp-userspace", [HANDOFF] + good_core, False),
        ("esp-userspace", USER_MARKERS[:4] + ["[BOOT-ATTEST] bootloader refused, code 203", STOP], False),
        ("esp-userspace", USER_MARKERS[:-1], False),
        ("esp-userspace", USER_MARKERS[:4] + USER_MARKERS[5:], False),
        ("esp-userspace", [USER_MARKERS[0], USER_MARKERS[4]] + USER_MARKERS[1:4] + USER_MARKERS[5:], False),
        ("esp-userspace", USER_MARKERS[:6] + ["[TRAP] KERNEL FATAL TRAP: Page Fault esr=0x000000009600004F "
                                              "elr=0xFFFF8000758198E4 sp=0xFFFFFF00000171A0 origin=EL1"], False),
        ("esp", good_core, False),
        ("esp", good_core[:1] + [HANDOFF] + good_core[1:], False),
        ("esp", [HANDOFF.replace("verified=1", "verified=0")] + good_core, False),
        ("esp", ["[FATAL] kernel self-attestation invalid", HANDOFF] + good_core, False),
        ("esp", [HANDOFF] + good_core + ["[INIT] Starting"], False),
        ("trap-thread-stack", good_thread, True),
        ("trap-thread-stack", [good_thread[0], good_thread[1].replace("translates=0", "translates=1")]
         + good_thread[2:], False),
        ("trap-thread-stack", [good_thread[0], good_thread[1].replace("freed=1", "freed=0")]
         + good_thread[2:], False),
        ("trap-thread-stack", [good_thread[0], good_thread[1].replace("in use=1", "in use=2")]
         + good_thread[2:], False),
        ("trap-thread-stack", [good_thread[0].replace("in use=2", "in use=3")] + good_thread[1:], False),
        ("trap-thread-stack", good_thread[:3] + [good_thread[3].replace(
            "stack=0xFFFFFE8001210000..0xFFFFFE8001218000", "stack=0xFFFFFE8001200000..0xFFFFFE8001208000")], False),
        ("trap-thread-stack", good_thread[:3], False),
        ("trap-thread-stack", [good_thread[0].replace("a=0xFFFFFE8001208000", "a=0xFFFFFE8000018000")]
         + good_thread[1:], False),
        ("trap-thread-stack", good_thread + ["[NONOS] boot log held; starting userspace"], False),
        ("trap-stack-overflow", good_overflow, True),
        ("trap-stack-overflow", unchecked_overflow, False),
        ("trap-stack-overflow", good_overflow[:3], False),
        ("trap-stack-overflow", [good_overflow[i] for i in (0, 4, 2, 3, 1)], False),
        ("trap-stack-overflow", [line for line in good_overflow if line != OVERFLOW_THROUGH], False),
        ("trap-stack-overflow", [good_overflow[0], good_overflow[1].replace("FFB0 elr", "8FB0 elr")]
         + good_overflow[2:], True),
        ("trap-stack-overflow", [good_overflow[0], good_overflow[1].replace("far=0xFFFFFE800001FFB0",
                                                                             "far=0xFFFFFE8000017FB0")]
         + good_overflow[2:], False),
        ("trap-stack-overflow", [good_overflow[0], good_overflow[1].replace("cpu=1 stack=0xFFFFFE8000020000",
                                                                             "cpu=1 stack=0xFFFFFE8000010000")]
         + good_overflow[2:], False),
        ("trap-stack-overflow", [good_overflow[0], good_overflow[1].replace("96000047", "96000007")]
         + good_overflow[2:], False),
        ("trap-stack-overflow", good_overflow[:4] + [good_overflow[4].replace("sp=0xFFFFFE800000FFB0",
                                                                               "sp=0xFFFFFE8000017C10")], False),
        ("trap-stack-overflow", good_overflow + ["[NONOS] Core ready"], False),
        ("trap-stack-overflow", good_overflow + ["qemu-system-aarch64: terminating on signal 15"], True),
        ("proof-timer-fiq", FIQ_MOVED + good_core + FIQ_TOOK, True),
        ("proof-timer-fiq", FIQ_MOVED + good_core, False),
        ("proof-timer-fiq", FIQ_MOVED[:3] + [FIQ_MOVED[3].replace("in Group 0", "left in Group 1")]
         + good_core + FIQ_TOOK, False),
        ("proof-timer-fiq", FIQ_MOVED + good_core + FIQ_TOOK[:2], False),
        ("proof-timer-fiq", FIQ_MOVED + good_core[:2] + ["[TRAP] FIQ EL1 elr=0x0000000040100000"] + FIQ_TOOK,
         False),
        ("proof-timer-fiq", FIQ_MOVED + FIQ_TOOK, False),
        ("proof-sme", good_sme + good_core, True),
        ("proof-sme-nofa64", ["[SME] svl=64 ezt0=0 smever=0 fa64=0"] + good_sme + good_core, True),
        ("proof-sme-nofa64", ["[SME] svl=64 ezt0=0 smever=0 fa64=1"] + good_sme + good_core, False),
        ("proof-sme-nofa64", good_sme + good_core, False),
        ("proof-sme-nofa64", ["[SME] svl=64 ezt0=0 smever=0 fa64=0"] + good_sme[:3] + good_core, False),
        ("proof-sme", good_sme2 + good_core, True),
        ("proof-sme", good_core, False),
        ("proof-sme", good_sme, False),
        ("proof-sme", ["[SME-PROOF] no SME on this core"] + good_core, False),
        *[("proof-sme", good_sme[:n] + good_core, False) for n in (1, 2, 3)],
        *[("proof-sme", [sme1.replace(a, b)] + good_sme[1:] + good_core, False)
          for a, b in (("svl=64", "svl=32"), ("restored=yes", "restored=no"), ("zeroed=yes", "zeroed=no"))],
        ("proof-sme", [sme1, SME_SWITCH.replace("b=yes", "b=no")] + good_sme[2:] + good_core, False),
        *[("proof-sme", good_sme[:2] + [SME_REDIRECT.replace(a, b), sme_thread] + good_core, False)
          for a, b in (("restored=yes", "restored=no"), ("delivered=yes", "delivered=no"))],
        ("proof-sme", good_sme[:2] + [sme_thread, SME_REDIRECT] + good_core, False),
        ("proof-sme", good_sme + [sme_thread] + good_core, False),
        *[("proof-sme", good_sme[:3] + [sme_thread.replace(f" {k}=yes", f" {k}=no")] + good_core, False)
          for k in ("marked", "entry-clean", "handler-sme", "z-p-za", "q", "svcr-fpsr-fpcr", "tpidr2")],
        *[("proof-sme", good[:3] + [sme_thread.replace("zt0=none", z)] + good_core, False)
          for good, z in ((good_sme, "zt0=yes"), (good_sme2, "zt0=none"), (good_sme2, "zt0=no"))],
    ]
    wrong = [(cell, i) for i, (cell, log, ok) in enumerate(cases)
             if (not CELLS[cell][0](log, None)) != ok]
    # The TTBR1 alias is the image only once the log says the kernel runs
    # there; before it, or below the alias, the address is taken as it is.
    aliases = [
        ([RUNS_HIGH], 0xFFFF_8000_400D_134C, 0x400D_134C),
        ([], 0xFFFF_8000_400D_134C, 0xFFFF_8000_400D_134C),
        ([RUNS_HIGH], 0x400D_134C, 0x400D_134C),
        (["[MMU] the kernel stays one-to-one"], 0xFFFF_8000_400D_134C, 0xFFFF_8000_400D_134C),
    ]
    wrong += [("alias", i) for i, (log, addr, want) in enumerate(aliases)
              if image_address(log, addr) != want]
    gics = [(3, QEMU_FLAGS), (2, ["-M", "virt,gic-version=2"] + QEMU_FLAGS[2:]),
            (2, ["-M", "virt,gic-version=2,acpi=off"] + QEMU_FLAGS[2:])]
    flags_in = [QEMU_FLAGS, QEMU_FLAGS, ["-M", "virt,gic-version=3,acpi=off"] + QEMU_FLAGS[2:]]
    wrong += [("gic", i) for i, ((v, want), given) in enumerate(zip(gics, flags_in))
              if with_gic(given, v) != want]
    if wrong:
        print(f"aarch64-boot: self-test failed on cases {wrong}")
        return 1
    print(f"aarch64-boot: self-test passed, {sum(not ok for *_, ok in cases)} bad logs rejected "
          f"and {sum(ok for *_, ok in cases)} good ones accepted, {len(aliases)} alias cases")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--cell", choices=sorted(CELLS))
    ap.add_argument("--elf", type=Path, help="the kernel ELF whose Image is booted and ELR read against")
    ap.add_argument("--log", type=Path, help="where the serial log is written")
    ap.add_argument("--deadline", type=float, default=300.0, help="seconds before QEMU is stopped")
    ap.add_argument("--qemu", default="qemu-system-aarch64")
    ap.add_argument("--gic", type=int, choices=(2, 3), default=3,
                    help="virt's GIC version for the cells booted with -kernel (default 3)")
    ap.add_argument("--esp", type=Path, help="for the esp cell: the ESP directory edk2 boots")
    ap.add_argument("--firmware", help="for the esp cell: edk2's aarch64 code (AAVMF)")
    ap.add_argument("--vars", help="for the esp cell: edk2's aarch64 variable store (AAVMF_VARS)")
    ap.add_argument("--uboot", type=Path, help="for the uboot cell: U-Boot's qemu_arm64 u-boot.bin")
    ap.add_argument("--replay", type=Path, help="judge this saved log instead of booting")
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not a.cell or not a.elf:
        ap.error("--cell and --elf are required")
    elf = Elf(a.elf.read_bytes())
    if a.replay:
        lines = a.replay.read_text(errors="replace").splitlines()
        note = f"replayed {a.replay}"
    else:
        if a.cell in ("esp", "esp-userspace", "esp-capsules"):
            if not (a.esp and a.firmware and a.vars):
                ap.error("the esp cells need --esp, --firmware and --vars")
            args = esp_args(a.esp, a.firmware, a.vars)
        elif a.cell == "tera-ram":
            args = tera_args(a.qemu, elf)
        elif a.cell == "uboot-userspace":
            if not (a.esp and a.uboot):
                ap.error("the uboot cell needs --esp and --uboot")
            args = uboot_args(a.esp, a.uboot)
        elif a.cell == "high-ram":
            args = high_args(a.qemu, elf)
        elif a.cell == "apple-aic":
            args = aic_args(a.qemu, elf)
        else:
            args = with_gic(kernel_args(elf, a.cell), a.gic)
        log = a.log or Path(tempfile.mkdtemp()) / f"{a.cell}.log"
        lines, elapsed, satisfied = boot(a.qemu, args, a.cell, a.deadline, log)
        note = f"{len(lines)} lines in {elapsed:.0f}s, log {log}" + ("" if satisfied else ", deadline hit")
    failed = CELLS[a.cell][0](lines, elf)
    if failed:
        print(f"aarch64-boot: cell {a.cell} FAILED ({note}):")
        for line in failed:
            print(f"  {line}")
        return 1
    print(f"aarch64-boot: cell {a.cell} passed ({note})")
    for line in trap_lines(lines):
        print(f"  {line}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
