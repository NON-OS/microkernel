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

"""The isolation matrix rows each refusal has to prove, for rules.py. Data
only."""

# Each matrix row, the attack that carries it, and every refusal it needs: a
# pattern each must match in some refused line of that attack. Each names the
# errno the gate answers with, so a call refused for another reason (no such
# service, a renumbered syscall) proves no row.
ROWS = (
    ("cap-escape: Network", "cap-escape", (r"net\.sockets without Network, MkIpcSend EPERM",)),
    # A service the capabilities admit and the signed IPC peer list leaves
    # out: only the list can refuse it (INT-2026-001).
    ("cap-escape: the signed peer list", "cap-escape",
     (r"a service off its signed peer list, by port with IPC alone, MkIpcSend EPERM",)),
    # A call outside the signed manifest of the attacker ends it (SIGSYS), which
    # gates.py reads from the kernel [CAP-KILL]; EPERM is the answer when
    # the manifest declares the bit and the boot withheld it.
    ("cap-escape: Mmio", "cap-escape", (r"without Mmio, MkMmioMap (?:EPERM|killed)",)),
    # The Hardware bit gates no call (capabilities/types/defs.rs); the
    # hardware operations are gated by the finer bits, each tried here.
    ("cap-escape: Hardware", "cap-escape",
     (r"MkDeviceClaim (?:EPERM|killed)", r"MkPciConfigRead (?:EPERM|killed)", r"MkPioGrant (?:EPERM|killed)",
      r"MkIrqBind (?:EPERM|killed)", r"MkDmaMap (?:EPERM|killed)")),
    ("cap-escape: Admin", "cap-escape", (r"without Admin, MkCapGrant (?:EPERM|killed)",)),
    ("cap-escape: RegisterService", "cap-escape", (r"without RegisterService, MkServiceRegister EPERM",)),
    # Every endpoint a process serves is read from its one inbox, so a send by
    # pid passes the same gates as a send by name.
    ("cap-escape: an inbox by pid", "cap-escape",
     (r"net\.sockets' inbox by its pid without Network, MkIpcSendToPid EPERM",)),
    # The driver of a card is held to the network stack (registry/held.rs).
    ("cap-escape: a network card", "cap-escape",
     (r"network card's driver by name, .* EPERM", r"network card's driver by its pid, .* EPERM")),
    # Keyboards, controllers, the GPU and the sound card, held the same way.
    ("cap-escape: a device driver", "cap-escape",
     (r"device's driver by name, .* EPERM", r"device's driver by its pid, .* EPERM")),
    # Every name a process owns is read from its one inbox, a reply port too.
    ("held-escape: a reply port", "held-escape",
     (r"held driver by its reply port, .* EPERM", r"net service by its reply port without Network, .* EPERM",
      r"xhci's bulk-IN by its reply port, .* EPERM")),
    ("deputy: the shell's open-with", "deputy-escape",
     (r"app\.install through the shell's OP_OPEN_WITH ENOENT",)),
    # The clipboard serves only the app holding focus or the desktop shell.
    ("deputy: the clipboard from the background", "deputy-escape",
     (r"paste the clipboard from the background, MkIpcCall EACCES",
      r"copy over the clipboard from the background, MkIpcCall EACCES")),
    # The market takes a trusted key, a written review and the reviews kept
    # here only from the shell or the City: it answers EPERM itself, past
    # the kernel, which lets any app call market.index.
    ("deputy: the shell and City ops of the market", "market-escape",
     (r"OP_TRUST_LOCAL from an app, the market EPERM", r"OP_UNTRUST_LOCAL from an app, the market EPERM",
      r"OP_WRITE_REVIEW from an app, the market EPERM", r"OP_PUT_REVIEW from an app, the market EPERM",
      r"OP_SHARE_REVIEWS from an app, the market EPERM")),
    # Settle reaches an RPC host for every op, so it takes each only from
    # the names settle_proto callers.rs lists, and answers EPERM itself.
    ("deputy: the chain ops of settle", "settle-escape",
     (r"OP_BROADCAST from an app, settle EPERM", r"OP_READ from an app, settle EPERM",
      r"OP_SETTLE from an app, settle EPERM", r"OP_FETCH from an app, settle EPERM",
      r"OP_DELIVERED from an app, settle EPERM")),
    # A request answers once: a second answer, one to a request still in the
    # inbox, or one to a call that gave up, reaches no one (MkIpcReplyTo).
    ("reply: one answer per request", "reply-twice",
     (r"a second MkIpcReplyTo to one request ENOENT", r"MkIpcReplyTo to a request still in the inbox ENOENT",
      r"MkIpcReplyTo to a call that gave up ETIMEDOUT")),
    # Raw sockets are a lab build alone (nonos-lab-raw-net): any other image
    # has no net.raw to ask, and in a lab image net.raw itself refuses every
    # OPEN whose bits the caller lacks, each bit asked apart.
    ("raw sockets: none outside a lab build", "raw-absent",
     (r"net\.raw by name in an image built without the lab feature, MkServiceLookup ENOENT",)),
    ("raw sockets: the bits, at net.raw", "raw-escape",
     (r"OPEN to inject without RawNetInject EPERM", r"OPEN to capture without RawNetCapture EPERM",
      r"OPEN to inject and capture without either EPERM")),
    ("foreign-memory: kernel via Debug", "foreign-memory", (r"a kernel address to MkDebug EFAULT",)),
    ("foreign-memory: other aspace via Debug", "foreign-memory",
     (r"another address space's address to MkDebug EFAULT",)),
    ("foreign-memory: kernel as IPC", "foreign-memory", (r"kernel address as an IPC message, MkIpcSend EFAULT",)),
    ("foreign-memory: fixed map", "foreign-memory", (r"fixed mapping at a kernel address, MkMmap EPERM",)),
    # A page mapped PROT_NONE has no user bit: the kernel copies nothing out
    # of it for the program (syscall/microkernel/memory/perms.rs).
    ("page protection: a PROT_NONE page", "page-protection",
     (r"a page mapped PROT_NONE read through MkDebug EFAULT",)),
    # MkMprotect refuses the whole range before any page changes
    # (syscall/microkernel/memory/protect_rule.rs), and a page it made
    # PROT_NONE loses its user bit as one mapped so.
    ("page protection: MkMprotect refusals", "page-protection",
     (r"execute asked of a written page, MkMprotect EACCES", r"write with execute asked, MkMprotect EINVAL",
      r"write asked of a page of code, MkMprotect EACCES", r"write asked of the RELRO span, MkMprotect EACCES",
      r"write asked of the clock page, MkMprotect EACCES", r"a page no longer mapped, MkMprotect ENOMEM")),
    ("page protection: a page MkMprotect made PROT_NONE", "page-protection",
     (r"a page made PROT_NONE by MkMprotect read through MkDebug EFAULT",)),
    ("service-squat", "service-squat",
     (r"MkServiceRegister net\.sockets EPERM", r"MkServiceRegister app\.file_manager EPERM")),
    # A RELATIVE entry whose word crosses a page end is refused before any
    # byte is stored, and the page it names keeps its last word (NKA-2026-020).
    ("loader: a relocation across a page end", "elf-reloc-straddle",
     (r"r_offset 0xffc into the page, the loader said .*; the page's last word is 0",)),
    # The bytes capsule calls copy are held to one budget across the calls in
    # flight: a third call at the bound is refused before it copies
    # (NKA-2026-001).
    ("heap: artifact copies side by side", "copy-flood",
     (r"MkCapsuleVerify at the bound side by side, ENOMEM before any copy for [1-5] of 5",)),
    # One address space mapping until MkMmap refuses is held to its share of
    # the frames (syscall/microkernel/memory/frame_share): a plain ENOMEM,
    # frames left to the rest of the machine, and all back after the unmap.
    ("memory: one process maps until refused", "map-flood",
     (r"MkMmap ENOMEM after \d+ MiB mapped; frames free to the rest of the machine at the refusal [1-9]\d*, "
      r"short 10 s after the unmap \d+",)),
    # A thread that ran and ended gives its block back (NKA-2026-079).
    ("heap: threads that ran and ended", "thread-churn",
     (r"1000 threads ran and ended; kernel heap in use grew by \d+ KiB",)),
    # A thread at the installer pid modulo 1024 dequeuing leaves every
    # installer reply paired with its call (ADR 0004, C1).
    ("ipc: a served token an alias pid cannot move", "served-alias",
     (r"its pid modulo 1024 dequeued for 30 s, left unanswered 0 calls",)),
    ("fault containment", "fault-containment", (r"the kernel ended pid \d+ at its fault",)),
    ("personality escape: fs", "linux-fs-escape", (r".",)),
    ("personality escape: memory", "linux-foreign-memory", (r".",)),
    ("personality escape: raw syscall", "linux-raw-syscall", (r".",)),
)
