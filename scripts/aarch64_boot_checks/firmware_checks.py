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
"""Judge loader handoff, userspace entry and capsule boot markers."""

from .core import CORE_MARKERS, NEVER, STOP, judge_core


# Booted through the NONOS loader under edk2, the kernel must say it took the
# loader handoff with its signature verified before anything core prints,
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
USER_NEVER = ["[TRAP]", "KERNEL FATAL TRAP", "[BOOT] refused", ") is left out: ", "KERNEL PANIC", "[FATAL]",
              "bootloader refused", STOP]
# The init capsules, in the order init starts them (src/userspace/init).
CAPSULES_SPAWNED = [f"[{name}] capsule spawned" for name in ("RAMFS", "KEYRING", "ENTROPY", "CRYPTO", "VFS")]
# proof_io, which init starts last in an image with capsule-serial-debug:
# a clock read in a loop, then refusals at the syscall boundary
# (userland/capsule_proof_io).
SYSCALL_PROOF = "[SYSCALL-PROOF] PASS time-loop invalid-number invalid-pointer invalid-size retired-enosys"
# Then SME at EL0 (capsule_proof_io/src/sme_el0.rs): offered to tasks, its
# ZA, Z0, P0 and TPIDR2_EL0 kept across yields, none of it refused.
SME_TRY = "[SME-EL0] trying SME at EL0"
SME_REFUSED = "[SME] refused: EL0 SME instruction"
SME_PASS = "[SME-EL0] PASS za, z0, p0 and tpidr2 kept across yields"
# The kernel line at its first SME open (fpu/sme_open.rs): the granted
# vector length, EZT0 as SMCR_EL1 holds it, and SMFR0.SMEver.
SME_GRANTED = "[SME] svl="
# Tide classes at EL0 (capsule_proof_io/src/tide_class.rs): dot and SME
# declared from the kernel hwcap words, the engine ranking dot first until
# hardware measures SME; then SME tiles against dot tiles, bit for bit where
# SMOPA matches the architecture, or said to wait for hardware where
# it lacks the feature, as in QEMU 8.2. Never FAIL.
TIDE_BEST = "[TIDE-CLASS] declared dot sme, best dot"
TIDE_PASS = "[TIDE-CLASS] sme against dot: "
# What an EL0 task sees a system call and a yield cost (capsule_proof_io/
# src/el0_bench.rs), the baseline for figures from the M5.
BENCH_EL0 = "[BENCH-EL0] syscall "
CAPSULE_MARKERS = USER_MARKERS[:-1] + CAPSULES_SPAWNED + [USER_DONE, SYSCALL_PROOF, SME_TRY, SME_GRANTED, SME_PASS,
                                                          TIDE_BEST, TIDE_PASS, BENCH_EL0]
CAPSULE_NEVER = USER_NEVER + ["not built into this kernel", "kernel stack overflow", "[SYSCALL-PROOF] FAIL",
                              SME_REFUSED, "[SME-EL0] FAIL", "[TIDE-CLASS] FAIL"]

# The U-Boot banner, which it prints before it looks for anything to boot. edk2
# never prints it, so a boot that has it used U-Boot. The ESP and the claims
# match the esp-userspace cell, including the stop condition.
UBOOT = "U-Boot 20"
UBOOT_MARKERS = [UBOOT] + USER_MARKERS

def judge_esp(lines, elf):
    return judge_core(lines, elf, ESP_MARKERS, ESP_NEVER)


def judge_userspace(lines, elf):
    return judge_core(lines, elf, USER_MARKERS, USER_NEVER)


def judge_capsules(lines, elf):
    return judge_core(lines, elf, CAPSULE_MARKERS, CAPSULE_NEVER)

def judge_uboot(lines, elf):
    """Match the U-Boot banner, then the esp-userspace markers."""
    failed = judge_core(lines, elf, UBOOT_MARKERS, USER_NEVER)
    if not any(line.startswith(UBOOT) for line in lines):
        failed.append(f"no line starts with U-Boot's banner, {UBOOT!r}")
    return failed
