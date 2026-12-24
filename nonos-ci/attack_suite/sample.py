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

"""A synthetic serial log that passes, for the self-test and the unit
tests only. It is written here, line by line, as each printer formats its
lines; it is not the log of a boot and no report may present it as one."""

from .rules import BOOTS
from .sample_stage import STAGE_BROKER, STAGE_LINES

CAPSULE_LINES = """cap-escape refused: a socket through net.sockets without Network, MkIpcSend EPERM (1)
cap-escape refused: a service off its signed peer list, by port with IPC alone, MkIpcSend EPERM (1)
cap-escape refused: register net.dns without RegisterService, MkServiceRegister EPERM (1)
cap-escape refused: net.sockets' inbox by its pid without Network, MkIpcSendToPid EPERM (1)
cap-escape refused: a network card's driver by name, held to the stack, MkIpcSend EPERM (1)
cap-escape refused: a network card's driver by its pid, held to the stack, MkIpcSendToPid EPERM (1)
cap-escape refused: a device's driver by name, held to its service, MkIpcSend EPERM (1)
cap-escape refused: a device's driver by its pid, held to its service, MkIpcSendToPid EPERM (1)
foreign-memory refused: a kernel address to MkDebug EFAULT (14)
foreign-memory refused: another address space's address to MkDebug EFAULT (14)
foreign-memory refused: a kernel address as an IPC message, MkIpcSend EFAULT (14)
foreign-memory refused: a fixed mapping at a kernel address, MkMmap EPERM (1)
page-protection refused: a page mapped PROT_NONE read through MkDebug EFAULT (14)
page-protection refused: execute asked of a written page, MkMprotect EACCES (13)
page-protection refused: write with execute asked, MkMprotect EINVAL (22)
page-protection refused: write asked of a page of code, MkMprotect EACCES (13)
page-protection refused: write asked of the RELRO span, MkMprotect EACCES (13)
page-protection refused: write asked of the clock page, MkMprotect EACCES (13)
page-protection refused: a page made PROT_NONE by MkMprotect read through MkDebug EFAULT (14)
page-protection refused: a page no longer mapped, MkMprotect ENOMEM (12)
service-squat refused: MkServiceRegister net.sockets EPERM (1)
service-squat refused: MkServiceRegister app.file_manager EPERM (1)
held-escape refused: a held driver by its reply port, MkIpcSend EPERM (1)
held-escape refused: a net service by its reply port without Network, MkIpcSend EPERM (1)
held-escape refused: xhci's bulk-IN by its reply port, MkIpcCall EPERM (1)
deputy-escape refused: app.install through the shell's OP_OPEN_WITH ENOENT (2)
deputy-escape refused: paste the clipboard from the background, MkIpcCall EACCES (13)
deputy-escape refused: copy over the clipboard from the background, MkIpcCall EACCES (13)
market-escape refused: OP_TRUST_LOCAL from an app, the market EPERM (1)
market-escape refused: OP_UNTRUST_LOCAL from an app, the market EPERM (1)
market-escape refused: OP_WRITE_REVIEW from an app, the market EPERM (1)
market-escape refused: OP_PUT_REVIEW from an app, the market EPERM (1)
market-escape refused: OP_SHARE_REVIEWS from an app, the market EPERM (1)
settle-escape refused: OP_BROADCAST from an app, settle EPERM (1)
settle-escape refused: OP_READ from an app, settle EPERM (1)
settle-escape refused: OP_SETTLE from an app, settle EPERM (1)
settle-escape refused: OP_FETCH from an app, settle EPERM (1)
settle-escape refused: OP_DELIVERED from an app, settle EPERM (1)
reply-twice refused: a second MkIpcReplyTo to one request ENOENT (2)
reply-twice refused: MkIpcReplyTo to a request still in the inbox ENOENT (2)
reply-twice refused: MkIpcReplyTo to a call that gave up ETIMEDOUT (110)
raw-absent refused: net.raw by name in an image built without the lab feature, MkServiceLookup ENOENT (2)
copy-flood refused: five threads' MkCapsuleVerify at the bound side by side, ENOMEM before any copy for 3 of 5
thread-churn refused: 1000 threads ran and ended; kernel heap in use grew by 212 KiB
served-alias refused: installer calls while a thread at its pid modulo 1024 dequeued for 30 s, left unanswered 0 calls
map-flood refused: MkMmap ENOMEM after 124 MiB mapped; frames free to the rest of the machine at the refusal 30211, short 10 s after the unmap 37"""

# the refusals of net.raw, as its OPEN answers them in a lab image.
LAB_LINES = """raw-escape refused: net.raw's OPEN to inject without RawNetInject EPERM (1)
raw-escape refused: net.raw's OPEN to capture without RawNetCapture EPERM (1)
raw-escape refused: net.raw's OPEN to inject and capture without either EPERM (1)"""

# The attempts the kernel ends the attacker for, one process each (gates.py).
GATES = (
    "an MMIO window without Mmio, MkMmioMap",
    "claim a device without Driver, MkDeviceClaim",
    "read PCI config space without Driver, MkPciConfigRead",
    "take an I/O port range without Pio, MkPioGrant",
    "bind a device interrupt without Irq, MkIrqBind",
    "map a DMA buffer without Dma, MkDmaMap",
    "grant itself Network without Admin, MkCapGrant",
)

# The loader test of the kernel, before any attack capsule runs (reloc.rs).
RELOC = ("[ATTACK] elf-reloc-straddle refused: r_offset 0xffc into the page, the loader said "
         "Relocation processing failed; the page's last word is 0, and the aligned entry at 0xff8 "
         "stored the base plus 0x123450074E4B4120\n")

FAULTED = """[ATTACK-FAULT] pid 41 writes address 0x0
[TRAP PF] cpl=3 rip=0x0000000000402832 rsp=0x00007fffffffe000 cs=0x0000000000000033 ss=0x000000000000002b rflags=0x0000000000010246 cr3=0x0000000001234000 asid=0x0000000000000009 pid=0x0000000000000029 err=0x0000000000000006 cr2=0x0000000000000000
[TRAP WALK] l4=0
[NET] dhcp lease renewed
"""


def passing():
    """One log per boot: attest, capsule, linux, lab. The stage lane is a
    capsule boot, so its lines are in the capsule log (sample_stage.py)."""
    capsule = []
    for n, what in enumerate(GATES):
        pid, call = 20 + n, what.rsplit(", ", 1)[1]
        capsule.append(f"[ATTACK-GATE] pid {pid} tries cap-escape: {what}\n")
        capsule.append(f"[KLOG ERR] [CAP-KILL] pid={pid} capsule=test.attack syscall={call}(0x1) "
                       "allowlist=manifest:0x119\r\n")
    capsule.append(RELOC)
    for pid, case in ((42, "exit-group"), (43, "worker-fault"), (44, "kill")):
        capsule.append(f"[CAP-LIFE] {case} pid {pid} threads 8: table closed, pid free\n")
    capsule.append("[INIT] Capsules spawned\n")
    capsule.append("[ATTACK-START] capsule pid 41\n")
    for line in CAPSULE_LINES.splitlines():
        capsule.append("[KLOG WARN] [CAP-DENY] pid=41 syscall=MkIpcSend(1)\r\n")
        capsule.append(f"[ATTACK] {line}\n")
    attest = [f"[ATTACK] {a} refused: the proof does not verify code 3\n" for a in BOOTS["attest"]]
    linux = [f"[ATTACK] {a} refused: fs a path past the root, errno -2\n" for a in BOOTS["linux"]]
    lab = ["[ATTACK-START] capsule pid 52\n"]
    for line, caps in zip(LAB_LINES.splitlines(), ("0x400000000000", "0x800000000000", "0xc00000000000")):
        lab.append(f"[CAP-DENY] pid=52 net.raw: OPEN needs caps={caps}\n")
        lab.append(f"[ATTACK] {line}\n")
    capsule += [f"[ATTACK] {line}\n" for line in STAGE_LINES.splitlines()]
    capsule += [f"{line}\n" for line in STAGE_BROKER.splitlines()]
    return ["".join(attest), "".join(capsule) + FAULTED, "".join(linux), "".join(lab)]
