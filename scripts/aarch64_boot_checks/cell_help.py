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
"""Boot the aarch64 kernel under QEMU virt and check the serial evidence for one cell.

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
                   -kernel: the kernel says it received the handoff from the NONOS loader
                   with its signature verified, then reaches the core markers,
                   and neither loader nor kernel prints a fatal line
esp-desktop        the ESP nonos-mk-arm-gui-esp lays out, with a framebuffer
                   in RAM and no GPU, input device, network card or disk the
                   kernel drives: every capsule spawns, the compositor draws
                   on that framebuffer, the shell comes up, and the screen
                   shows more than one colour (a saved log has no picture to
                   judge)
esp-tools          esp-desktop built with nonos-tool-selftest and every tool in
                   ARM_TOOL_SLUGS, libc-test and cpython too: each tool of
                   the self-test is attested, runs and ends with exit 0
esp-userspace      the same ESP built with a scratch device policy key, so it
                   also carries the trailer from the loader and a boot-root record the
                   kernel trusts: the kernel admits the loader, enters
                   userspace and spawns the capsules in init, with no trap, refusal,
                   fatal line or stop at the check of the loader on the way
trap-stack-overflow built with nonos-trap-proof-stack-overflow, on four CPUs:
                   CPU 1 recurses until its stack runs out, then the boot CPU,
                   whose stack lies below that of CPU 1 in the stack window,
                   says it came through and does the same. Exactly two [TRAP]
                   lines, first for CPU 1 and then CPU 0, each a kernel stack overflow on
                   the window stack of that CPU, a same-EL data abort with a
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
                   the PPI for the timer to Group 0, which a GICv3 signals as an FIQ,
                   and says so; CPUs 1 to 3, idle once up, each take a hundred
                   ticks through the FIQ vectors. The boot CPU stops at the
                   check of the loader, masked, as in the core cell, whose
                   markers it must reach, with no trap or panic on the way
proof-sme          built with nonos-proof-sme: the boot CPU asks for a 512-bit
                   streaming vector used on the M5, moves a pattern into the SME Z, P,
                   ZA (and ZT0 with SME2) by the restore path and out by the
                   save path, and says it came back whole with its FPSR, that
                   entering streaming mode afresh zeroed it, and that a second
                   restore brought it back; that two slots switched by the
                   two halves of the context switch, one in streaming mode with ZA
                   on and one in streaming mode alone, get back their own; that
                   a slot redirected mid-SME by delivery of a redirect and op 2
                   halves gets back every byte after a handler used SME; that a
                   thread marked mid-SME gets a clean handler unit and every
                   byte back after op 2 (sme_redirect_thread_proof.rs); then
                   the markers for the core cell
proof-sme-nofa64   the proof-sme image on a core without FEAT_SME_FA64
                   (-cpu max,sme_fa64=off): the kernel
                   must say fa64=0, and the thread step must take Q from the
                   saved Z registers; every proof-sme claim holds
esp-capsules       esp-userspace with the init capsules built in (ARM_CAPSULES):
                   the kernel verifies each capsule signature and spawns it, and
                   says so for ramfs, keyring, entropy, crypto and vfs in turn;
                   none is reported not built in, and no stack runs out. Built
                   with capsule-serial-debug, init then runs proof_io, which
                   must pass the proof of the syscall boundary; then its ZA, its Z0
                   and P0 in streaming mode, and its TPIDR2_EL0 must come back
                   whole across 200 yields each, with no SME instruction
                   refused
apple-aic          the core image with the virt GIC node swapped for an AIC3 node
                   as named on the Apple M3 and newer, under a SoC name the
                   bindings do not list, and the virt ECAM host left out as an
                   Apple tree has none: the kernel finds the AIC by its
                   fallback name and says which revision and windows it found,
                   moves to TTBR1 with them mapped, reads the AIC capability
                   registers and refuses what it reads there, the virt GIC
                   distributor, as invalid AIC counts, with no trap on the way
uboot-userspace    the esp-userspace ESP booted by U-Boot UEFI rather than
                   edk2, as on Apple silicon after m1n1: U-Boot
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
