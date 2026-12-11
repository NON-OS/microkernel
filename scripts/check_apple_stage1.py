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
"""Boot the NONOS first stage for Apple silicon under QEMU as iBoot would.

QEMU has no Apple machine, so this does the part of iBoot: an Apple device tree
(ADT) and XNU-style boot arguments are written into the RAM of the virt, the raw
stage is loaded at a 16 KiB-aligned address, and a stub at the reset vector
enters it at EL2, MMU off, 0x800 in, with x0 the arguments. Every register
window the tree names (AIC, power manager, core implementation registers,
UART) is scratch RAM, so the stage writes land harmlessly; no secondary
core comes up, since virt starts them only through PSCI.

The stage is built with its "semihosting" feature: it reports each step to
the host, writes the device tree it made for the kernel to a host file, and
ends the emulation with its stop code. The check holds the steps, the stop
(0x50: everything up to the tree of the kernel done, no kernel to enter yet) and
the tree itself to what the stage was given, at two load addresses, so the
stage relocation of itself is exercised too; and a load address that is
not 16 KiB-aligned must stop it before anything runs.

With --kernel, the stage carries a signed and attested kernel image, as
the UEFI loader reads one from the ESP, appended past its .bss: the
reporting test kernel (apple_stage1_test_kernel.py --entered). The stage
must copy it, check the copy, place it in the 2 MiB block this script
own model of the rule predicts, write its segments, zero its BSS and enter
it at EL2 with the MMU off, x0 its tree and x1 its handoff, saying 0x58
last. The handoff must carry the entry, a seed derived from /chosen
random-seed and flagged as those of the firmware, the framebuffer iBoot left, and a
memory map covering RAM in which nothing the kernel must keep is free; with
no random-seed the stage must stop (0x5A). The block is
filled with 0xA5 before the boot, so a BSS the kernel finds zero was zeroed
by the stage; the stage overwrites the bytes iBoot loaded once copied, so a
kernel that runs ran from the checked copy. The kernel reports what it was
given and exits with ENTERED_EXIT. Then: a framebuffer lying on that block
must move the kernel past it; RAM ending inside the block must stop the
stage (0x59); and each of a set of mutants of the image, and of its header,
must stop at its own refusal: a byte of the kernel, of either signature, of
the proof or of the footer changed, a signer it does not trust, no proof, a
length past what iBoot loaded. The stage must be built against the trust
the image was signed with.

With --exec-stage, --exec-elf and --exec-kernel, a second stage, built to
trust an ET_EXEC kernel (apple_stage1_test_kernel.py) signed and attested
under a root of its own, must admit that kernel and refuse to place it
(0x57), as the UEFI loader refuses to place it on aarch64.

    check_apple_stage1.py --stage <raw image> --elf <stage ELF>
        [--kernel <image> --unattested <image>]
        [--exec-stage <raw image> --exec-elf <ELF> --exec-kernel <image>]
"""

import argparse
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import apple_stage1_test_kernel as test_kernel  # noqa: E402
import fdt_tree  # noqa: E402
from check_aarch64_boot import mov64  # noqa: E402

# RAM where an M3 or later has it, from 1 TiB: The RAM of QEMU reaching it is a
# sparse file, so nothing is allocated but what is touched. The register
# windows stay in RAM below, which the stage maps as Device.
QEMU_GIB = 1040
RAM = 0x100_0000_0000
RAM_SIZE = 2 << 30
ARGS = RAM + 0x0400_0000
ADT = RAM + 0x0300_0000
VIRT_BASE = 0xFFFF_FE00_0000_0000
# Register windows, all in scratch RAM.
AIC, AIC_LEN, IACK = 0x4F00_0000, 0x1_0000, 0x4000
PMGR = 0x4E00_0000
IMPL = (0x4D00_0000, 0x4D10_0000)
UART = 0x4C00_0000
# the top_of_kernel_data of iBoot: the arena goes on the 16 KiB page from here.
TOP = RAM + 0x0500_0000
ARENA = 64 << 20
# Two loads below TOP, and one just above it, where the arena has to step
# past the stage.
LOADS = (RAM + 0x0100_0000, RAM + 0x0204_4000, TOP + 0x4000)
MISALIGNED = RAM + 0x0100_2000
STOP_NO_KERNEL = 0x50
BAD_CARRY, KERNEL_IMAGE, KERNEL_SIGNER, KERNEL_SIGNATURE = 0x51, 0x52, 0x53, 0x54
KERNEL_NO_PROOF, KERNEL_ATTESTATION = 0x55, 0x56
KERNEL_UNPLACEABLE, KERNEL_ENTERING, NO_KERNEL_ROOM = 0x57, 0x58, 0x59
NO_SEED = 0x5A
# The entropy iBoot leaves in /chosen, and the handoff the stage writes
# from it (src/boot/handoff/types: layout.rs and constants.rs).
SEED = bytes(range(1, 65))
HANDOFF_MAGIC, HANDOFF_VERSION, HANDOFF_LEN, MAP_ENTRY = 0x4E4F4E4F, 2, 2008, 40
FB_AVAILABLE, RNG_FIRMWARE, BGRX = 1 << 6, 1 << 18, 3
EFI_CONVENTIONAL, EFI_PAGE = 7, 0x1000
# virt RAM starts here: the first byte of the backing file.
VIRT_RAM = 0x4000_0000
# The boot argument bytes the stage reads (boot_args::HEADER_LEN).
ARGS_READ = 112
# The block of the kernel, as the loader aligns it (IMAGE_ALIGN).
BLOCK = 0x20_0000
# The link of the entered test kernel offset and the bytes it takes from there.
KERNEL_TEXT = test_kernel.TEXT
KERNEL_FOOTPRINT = (test_kernel.DATA + test_kernel.DATA_FILE + test_kernel.BSS_LEN
                    + test_kernel.STACK_ROOM - test_kernel.TEXT)
FDT_MAGIC_LE = 0xEDFE0DD0
CARRY_MAGIC = b"NONOSKRN"
FOOTER = 64
# Machine read, cores tried, caching on, caching off again, then the stop.
STEPS = (1, 2, 3, 4, STOP_NO_KERNEL)
# MSR HCR_EL2, x5 and ISB.
MSR_HCR_EL2_X5 = 0xD51C1105
ISB = 0xD5033FDF


def iboot_stub(args, entry, e2h):
    """What iBoot leaves: x0 the boot arguments, x1-x3 zero, EL2 with the MMU
    off, then a branch to the entry. With `e2h`, HCR_EL2.E2H set first, as
    The cores of Apple hold it, so the stage takes the EL1 layout of TCR_EL2."""
    words = []
    if e2h:
        words += mov64(5, 1 << 34) + [MSR_HCR_EL2_X5, ISB]
    words += mov64(0, args) + [0xAA1F03E0 | rd for rd in (1, 2, 3)] + mov64(4, entry) + [0xD61F0080]
    return b"".join(w.to_bytes(4, "little") for w in words)


def adt_node(name, props, children=()):
    return ([("name", name.encode() + b"\0")] + list(props), list(children))


def u32(v):
    return struct.pack("<I", v)


def u64s(*vals):
    return b"".join(struct.pack("<Q", v) for v in vals)


def strs(*vals):
    return b"".join(v.encode() + b"\0" for v in vals)


def adt_write(node, out):
    props, children = node
    out += struct.pack("<II", len(props), len(children))
    for name, value in props:
        out += name.encode().ljust(32, b"\0") + struct.pack("<I", len(value)) + value
        while len(out) % 4:
            out += b"\0"
    for child in children:
        adt_write(child, out)


def machine_adt(seed=SEED):
    """A two-core machine in the RAM of the virt, shaped as the tree of an M5 is, with
    `seed` as the random-seed of /chosen, or none. The booting core is reg 0,
    the MPIDR affinity QEMU gives it, which the kernel tree keeps."""
    cpu = lambda i, reg, running: adt_node(f"cpu{i}", [  # noqa: E731
        ("reg", u32(reg)), ("cpu-impl-reg", u64s(IMPL[i], 0x9010)),
        ("state", strs("running" if running else "waiting"))])
    tree = adt_node("device-tree", [("compatible", strs("NONOS-QEMU", "AppleARM")),
                                    ("#address-cells", u32(2)), ("#size-cells", u32(2))], [
        adt_node("chosen", [("dram-base", u64s(RAM)), ("dram-size", u64s(RAM_SIZE))]
                 + ([("random-seed", seed)] if seed else [])),
        adt_node("cpus", [], [cpu(0, 0x0, True), cpu(1, 0x100, False)]),
        adt_node("arm-io", [("compatible", strs("arm-io,t8142")), ("#address-cells", u32(2)),
                            ("#size-cells", u32(2)), ("ranges", u64s(0, 0, 1 << 32))], [
            adt_node("aic", [("compatible", strs("aic,3")), ("reg", u64s(AIC, AIC_LEN)),
                             ("aic-iack-offset", u64s(IACK))]),
            adt_node("pmgr", [("compatible", strs("pmgr1,t8142")), ("reg", u64s(PMGR, 0x10_0000))]),
            adt_node("uart0", [("compatible", strs("uart-1,samsung")), ("reg", u64s(UART, 0x4000))]),
        ]),
    ])
    out = bytearray()
    adt_write(tree, out)
    return bytes(out)


def boot_args(adt_len, top=TOP, mem_size=RAM_SIZE, video=None):
    """`video`: the framebuffer iBoot describes, (base, stride, width,
    height, depth), or none."""
    args = bytearray(112 + 608 + 16)
    struct.pack_into("<HH", args, 0, 2, 2)
    struct.pack_into("<QQQQ", args, 8, VIRT_BASE, RAM, mem_size, top)
    if video:
        base, stride, width, height, depth = video
        struct.pack_into("<QQQQQQ", args, 40, base, 0, stride, width, height, depth)
    struct.pack_into("<I", args, 88, 0x8142)
    struct.pack_into("<Q", args, 96, VIRT_BASE + (ADT - RAM))
    struct.pack_into("<I", args, 104, adt_len)
    return bytes(args)


def symbol(elf, name):
    out = subprocess.run(["llvm-nm", elf], check=True, capture_output=True, text=True).stdout
    for line in out.splitlines():
        parts = line.split()
        if len(parts) == 3 and parts[2] == name:
            return int(parts[0], 16)
    raise ValueError(f"{name} not in {elf}")


def boot(qemu, stage, load, deadline, e2h=False, top=TOP, mem_size=RAM_SIZE, video=None, fill=(),
         seed=SEED):
    """`fill`: (address, length) ranges of RAM set to 0xA5 before the boot."""
    tmp = Path(tempfile.mkdtemp())
    adt = machine_adt(seed)
    (tmp / "adt.bin").write_bytes(adt)
    (tmp / "args.bin").write_bytes(boot_args(len(adt), top, mem_size, video))
    (tmp / "stub.bin").write_bytes(iboot_stub(ARGS, load + 0x800, e2h))
    backing = tmp / "ram.img"
    with open(backing, "wb") as f:
        f.truncate(QEMU_GIB << 30)
        for at, n in fill:
            f.seek(at - VIRT_RAM)
            f.write(b"\xA5" * n)
    cmd = [qemu, "-M", "virt,gic-version=3,virtualization=on,highmem=on", "-cpu", "max", "-smp", "2",
           "-m", f"{QEMU_GIB}G", "-object",
           f"memory-backend-file,id=ram,size={QEMU_GIB}G,mem-path={backing},share=on",
           "-machine", "memory-backend=ram", "-nographic", "-monitor", "none", "-serial", "none",
           "-semihosting-config", "enable=on,target=native", "-bios", str(tmp / "stub.bin"),
           "-device", f"loader,file={tmp / 'adt.bin'},addr={ADT:#x},force-raw=on",
           "-device", f"loader,file={tmp / 'args.bin'},addr={ARGS:#x},force-raw=on",
           "-device", f"loader,file={stage},addr={load:#x},force-raw=on"]
    try:
        run = subprocess.run(cmd, cwd=tmp, capture_output=True, text=True, timeout=deadline)
        # QEMU writes the semihosting console to its stderr.
        lines = [line for line in run.stderr.splitlines() if line.startswith("[STAGE1]")]
        return run.returncode, lines, tmp
    except subprocess.TimeoutExpired as e:
        err = e.stderr.decode(errors="replace") if isinstance(e.stderr, bytes) else (e.stderr or "")
        return None, [line for line in err.splitlines() if line.startswith("[STAGE1]")], tmp


def judge(code, lines, tmp, load, elf, stop=STOP_NO_KERNEL, top=TOP, kept=None, arena_len=ARENA, exit=None):
    """What is wrong with one boot at `load`, or nothing. `kept` is how much
    of what was loaded the stage keeps reading: itself, and any kernel.
    `exit` is the code the run ends with, when not the stage `stop`."""
    bad = []
    want = [f"[STAGE1] status 0x{v:016x}" for v in STEPS[:-1] + (stop,)]
    if lines != want:
        bad.append(f"status lines {lines}, want {want}")
    exit = stop if exit is None else exit
    if code != exit:
        bad.append(f"exit {code}, want {exit:#x}")
    image = symbol(elf, "__image_end")
    kept = image if kept is None else kept
    arena_file = tmp / "stage1-arena.bin"
    if not arena_file.exists():
        bad.append("no arena placed")
    else:
        arena = struct.unpack("<Q", arena_file.read_bytes())[0]
        # The first page from the top clear of what the stage keeps.
        want = top if load + kept <= top else (load + kept + 0x3FFF) & ~0x3FFF
        if arena != want:
            bad.append(f"arena at {arena:#x}, want {want:#x}")
        clear = [(load, kept), (ARGS, 112), (ADT, 1)]
        if arena + arena_len > RAM + RAM_SIZE or any(b < arena + arena_len and arena < b + n for b, n in clear):
            bad.append(f"arena at {arena:#x} overlaps what the stage still reads, or leaves RAM")
    dtb = tmp / "stage1-kernel.dtb"
    if not dtb.exists():
        return bad + ["no tree written"]
    root, _ = fdt_tree.parse(dtb.read_bytes())
    nodes = {n.name: n for n in root.walk()}
    cells = lambda raw: list(struct.unpack(f">{len(raw) // 4}I", raw))  # noqa: E731
    pair = lambda raw, i=0: (cells(raw)[i] << 32) | cells(raw)[i + 1]  # noqa: E731
    mem = nodes.get(f"memory@{RAM:x}")
    if mem is None or (pair(mem.get("reg")), pair(mem.get("reg"), 2)) != (RAM, RAM_SIZE):
        bad.append("memory not as the ADT gave it")
    spin = load + symbol(elf, "STAGE1_SPIN")
    for i, mpidr in enumerate((0x0, 0x100)):
        cpu = nodes.get(f"cpu@{mpidr:x}")
        if cpu is None:
            bad.append(f"no cpu@{mpidr:x}")
            continue
        if cpu.get("enable-method") != b"spin-table\0":
            bad.append(f"cpu@{mpidr:x} not on the spin table")
        if pair(cpu.get("cpu-release-addr")) != spin + 8 * i:
            bad.append(f"cpu@{mpidr:x} releases at {pair(cpu.get('cpu-release-addr')):#x}, "
                       f"want {spin + 8 * i:#x}")
    stage = nodes.get(f"nonos-stage1@{load:x}")
    if stage is None or (pair(stage.get("reg")), pair(stage.get("reg"), 2)) != (load, image):
        bad.append("the stage's image is not the reserved region")
    elif stage.get("no-map") is None:
        bad.append("the stage's region may be mapped")
    aic = nodes.get(f"interrupt-controller@{AIC:x}")
    if aic is None or fdt_tree.compatible(aic) != ["apple,t8142-aic3", "apple,t8122-aic3"]:
        bad.append("the AIC is not named as the kernel finds it")
    elif cells(aic.get("reg")) != [0, AIC, 0, AIC_LEN, 0, AIC + IACK, 0, 4]:
        bad.append(f"AIC windows {cells(aic.get('reg'))}")
    timer = nodes.get("timer")
    if timer is None or cells(timer.get("interrupts"))[3:6] != [1, 2, 4]:
        bad.append("the tick is not EL1's physical timer, FIQ 2")
    chosen = nodes.get("chosen")
    if chosen is None or chosen.get("stdout-path") != f"/soc/serial@{UART:x}\0".encode():
        bad.append("the console is not named")
    return bad


def page_up(v):
    return (v + 0x3FFF) & ~0x3FFF


def carrying(stage, elf, image, length=None):
    """The raw stage padded to __image_end, the header, then `image`."""
    raw = Path(stage).read_bytes()
    end = symbol(elf, "__image_end")
    assert len(raw) <= end, "the raw stage is longer than its image"
    head = CARRY_MAGIC + struct.pack("<Q", len(image) if length is None else length)
    return raw + bytes(end - len(raw)) + head + image


def footer(image):
    """kernel (offset, size), signature (offset, size), proof (offset, size)."""
    f = image[-FOOTER:]
    return [struct.unpack_from("<II", f, at) for at in (24, 32, 40)]


def flip(image, at):
    out = bytearray(image)
    out[at] ^= 0x01
    return bytes(out)


def mutants(image, unattested):
    """(name, image, header length or None, the stop it must reach)."""
    (k, _), (sig, _), (proof, plen) = footer(image)
    return [
        ("a kernel byte changed", flip(image, k + 0x100), None, KERNEL_SIGNATURE),
        ("an Ed25519 signature byte changed", flip(image, sig + 40), None, KERNEL_SIGNATURE),
        ("an ML-DSA-65 signature byte changed", flip(image, sig + 136 + 100), None, KERNEL_SIGNATURE),
        ("an Ed25519 signer it does not trust", flip(image, sig + 8), None, KERNEL_SIGNER),
        ("an ML-DSA-65 signer it does not trust", flip(image, sig + 104), None, KERNEL_SIGNER),
        ("the signature bundle's magic changed", flip(image, sig), None, KERNEL_SIGNER),
        ("the footer's magic changed", flip(image, len(image) - FOOTER), None, KERNEL_IMAGE),
        ("no self-attestation", unattested, None, KERNEL_NO_PROOF),
        ("a proof byte changed", flip(image, proof + plen - 64), None, KERNEL_ATTESTATION),
        ("a length past what iBoot loaded", image, len(image) + (64 << 20), BAD_CARRY),
    ]


def arena_at(load, kept, top):
    """Where judge expects the arena: the first page from the top clear of
    what the stage keeps."""
    return top if load + kept <= top else page_up(load + kept)


def model_block(top, ram_end, avoid, virt_min=KERNEL_TEXT, footprint=KERNEL_FOOTPRINT):
    """The 2 MiB block the stage must pick, worked out here on its own: the
    first from `top` whose bytes up to the end of the footprint touch nothing in
    `avoid` and end inside RAM, or None."""
    up = lambda v: (v + BLOCK - 1) & ~(BLOCK - 1)  # noqa: E731
    length = (virt_min & (BLOCK - 1)) + footprint
    block = up(max(top, RAM))
    while True:
        hit = [(b, n) for b, n in avoid if n and b < block + length and block < b + n]
        if not hit:
            return block if block + length <= ram_end else None
        block = up(max(b + n for b, n in hit))


def handed_over(tmp, x1, entry, top, video):
    """What is wrong with the handoff the stage passed in x1, or nothing."""
    h, m = tmp / "stage1-handoff.bin", tmp / "stage1-handoff-map.bin"
    if not h.exists() or not m.exists():
        return ["the stage wrote no handoff"]
    bad, rec, raw = [], h.read_bytes(), m.read_bytes()
    magic, version, size, flags, ep = struct.unpack_from("<IHHQQ", rec, 0)
    if (magic, version, size, len(rec)) != (HANDOFF_MAGIC, HANDOFF_VERSION, HANDOFF_LEN, HANDOFF_LEN):
        bad.append(f"handoff {magic:#x} v{version}, {size} bytes, is not the kernel's")
    if x1 == 0 or x1 % 8:
        bad.append(f"x1 {x1:#x} is no handoff address")
    if ep != entry:
        bad.append(f"handoff entry {ep:#x}, want {entry:#x}")
    seed = rec[176:208]
    if not flags & RNG_FIRMWARE or seed in (bytes(32), SEED[:32]):
        bad.append("the seed is not derived from /chosen's random-seed and flagged as firmware's")
    if rec[136 + 32] != 1:
        bad.append("the handoff does not say the kernel's signatures held")
    fb = struct.unpack_from("<QQIIII", rec, 24)
    if video:
        want = (video[0], video[1] * video[3], video[2], video[3], video[1], BGRX)
        if not flags & FB_AVAILABLE or fb != want:
            bad.append(f"framebuffer {fb}, want {want}")
    elif flags & FB_AVAILABLE:
        bad.append("a framebuffer handed over where iBoot left none")
    ptr, esize, count = struct.unpack_from("<QII", rec, 64)
    if esize != MAP_ENTRY or count * MAP_ENTRY != len(raw):
        return bad + [f"memory map of {count} entries of {esize} bytes"]
    runs = [struct.unpack_from("<IIQQQQ", raw, MAP_ENTRY * i) for i in range(count)]
    at = RAM
    for kind, _, start, _, pages, _ in runs:
        if start != at:
            bad.append(f"memory map run at {start:#x}, want {at:#x}")
        at = start + pages * EFI_PAGE
    if at < RAM + RAM_SIZE:
        bad.append(f"memory map ends at {at:#x}, short of RAM's end")
    free = [(r[2], r[2] + r[4] * EFI_PAGE) for r in runs if r[0] == EFI_CONVENTIONAL]
    kept = [(x1, HANDOFF_LEN), (ptr, len(raw)), (RAM, top - RAM)]
    kept += [(video[0], video[1] * video[3])] if video else []
    if not free or any(b < e and s < b + n for s, e in free for b, n in kept):
        bad.append(f"free RAM {[(hex(s), hex(e)) for s, e in free]} meets what the kernel must keep")
    names = [n for bit, n in ((FB_AVAILABLE, "fb"), (RNG_FIRMWARE, "rng-firmware")) if flags & bit]
    print(f"apple-stage1: handoff at {x1:#x}: v{version}, {size} bytes, entry {ep:#x}, flags {'+'.join(names)}, "
          f"sig_ok {rec[168]}, seed {'set' if seed != bytes(32) else 'zero'}, fb {fb[2]}x{fb[3]} stride {fb[4]} "
          f"format {fb[5]}, map {count} runs, {sum(e - s for s, e in free) >> 20} MiB free")
    return bad


def entered(tmp, block, avoid, top, video=None):
    """What is wrong with what the stage placed and what the kernel it
    entered reported, or nothing."""
    bad = []
    placed_file, record_file = tmp / "stage1-kernel-placed.bin", tmp / "stage1-entered.bin"
    if not placed_file.exists():
        return ["the stage did not say where it placed the kernel"]
    p_block, p_load, p_entry, p_end, fdt = struct.unpack("<5Q", placed_file.read_bytes())
    if p_block != block:
        bad.append(f"kernel block {p_block:#x}, want {block:#x}")
    if p_block % BLOCK or p_load != p_block + KERNEL_TEXT or p_entry != p_load \
            or p_end != p_load + KERNEL_FOOTPRINT:
        bad.append(f"placement {p_block:#x} {p_load:#x} {p_entry:#x} {p_end:#x} is not the loader's")
    if p_end > RAM + RAM_SIZE or any(b < p_end and p_block < b + n for b, n in avoid if n):
        bad.append(f"kernel [{p_block:#x}, {p_end:#x}) overlaps what is in use, or leaves RAM")
    if not record_file.exists():
        return bad + ["the kernel did not run, or did not report"]
    rec = dict(zip(test_kernel.FIELDS, struct.unpack(f"<{len(test_kernel.FIELDS)}Q", record_file.read_bytes())))
    want = {
        "magic": struct.unpack("<Q", test_kernel.RECORD_MAGIC)[0],
        "x0": fdt, "x2": 0, "x3": 0,
        "el": 2 << 2, "pc": p_entry, "fdt": FDT_MAGIC_LE, "bss": 0, "known": test_kernel.KNOWN,
    }
    for k, v in want.items():
        if rec[k] != v:
            bad.append(f"kernel saw {k} = {rec[k]:#x}, want {v:#x}")
    if rec["sctlr"] & 0b101:
        bad.append(f"kernel entered with the MMU or data cache on (SCTLR_EL2 {rec['sctlr']:#x})")
    if fdt % 8:
        bad.append(f"tree at {fdt:#x} is not 8-byte aligned")
    return bad + handed_over(tmp, rec["x1"], p_entry, top, video)


def kernel_boots(a, image, unattested):
    """The entered boots, the placement cases, then each mutant; whether any
    failed."""
    failed = False
    end = symbol(a.elf, "__image_end")
    kernel_off, kernel_len = footer(image)[0]
    want_hash = None
    b3 = shutil.which("b3sum")
    if b3:
        out = subprocess.run([b3, "--no-names", "-"], input=image[kernel_off:kernel_off + kernel_len],
                             capture_output=True, check=True).stdout
        want_hash = bytes.fromhex(out.decode().strip())
    tmpd = Path(tempfile.mkdtemp())
    adt_len = len(machine_adt())
    kept = end + 16 + len(image)
    arena_len = ARENA + page_up(len(image))

    def in_use(load, top, video=None):
        fb = (video[0], video[1] * video[3]) if video else (0, 0)
        return [(load, kept), (ARGS, ARGS_READ), (ADT, adt_len), fb,
                (arena_at(load, kept, top), arena_len)]

    raw = tmpd / "carrying.bin"
    raw.write_bytes(carrying(a.stage, a.elf, image))
    if a.object:
        # The boot object tools/nonos-apple-boot-object wrote: it must be the
        # layout above, byte for byte, and its own bytes are what boot.
        made = Path(a.object).read_bytes()
        same = made == raw.read_bytes()
        print("apple-stage1: the boot object tool's output is the stage's layout: "
              + ("passed" if same else "FAILED"))
        failed |= not same
        raw = Path(a.object).resolve()
    size = raw.stat().st_size
    for load, e2h in [(load, e2h) for load in LOADS for e2h in (False, True)]:
        top = max(TOP, page_up(load + size))
        avoid = in_use(load, top)
        block = model_block(top, RAM + RAM_SIZE, avoid)
        code, lines, tmp = boot(a.qemu, str(raw), load, a.deadline, e2h, top,
                                fill=[(block, KERNEL_TEXT + KERNEL_FOOTPRINT)])
        bad = judge(code, lines, tmp, load, a.elf, KERNEL_ENTERING, top, kept, arena_len,
                    exit=test_kernel.ENTERED_EXIT)
        bad += entered(tmp, block, avoid, top)
        check = tmp / "stage1-kernel-check.bin"
        if not check.exists():
            bad.append("no record of the kernel check")
        else:
            rec = check.read_bytes()
            peak, stack = struct.unpack_from("<II", rec, 36)
            rollback = struct.unpack_from("<I", rec, 32)[0]
            if want_hash is not None and rec[:32] != want_hash:
                bad.append(f"kernel hash {rec[:32].hex()}, want {want_hash.hex()}")
            if rollback != struct.unpack_from("<I", image, len(image) - FOOTER + 56)[0]:
                bad.append(f"rollback index {rollback} is not the footer's")
            print(f"apple-stage1: kernel check at {load:#x}: arena peak {peak >> 10} KiB, "
                  f"stack {stack >> 10} KiB")
        mode = "E2H=1" if e2h else "E2H=0"
        print(f"apple-stage1: carrying a kernel at {load:#x}, {mode}: "
              + (f"admitted, placed at {block:#x} and entered" if not bad else "FAILED"))
        for b in bad:
            print(f"  {b}")
        failed |= bool(bad)

    load = LOADS[0]
    top = max(TOP, page_up(load + size))
    first = model_block(top, RAM + RAM_SIZE, in_use(load, top))
    # A framebuffer iBoot left on the block the kernel would take: the
    # kernel goes past it, not over it.
    video = (first, 4096, 1024, 768, 32)
    avoid = in_use(load, top, video)
    block = model_block(top, RAM + RAM_SIZE, avoid)
    code, lines, tmp = boot(a.qemu, str(raw), load, a.deadline, False, top, video=video,
                            fill=[(block, KERNEL_TEXT + KERNEL_FOOTPRINT)])
    bad = judge(code, lines, tmp, load, a.elf, KERNEL_ENTERING, top, kept, arena_len,
                exit=test_kernel.ENTERED_EXIT) + entered(tmp, block, avoid, top, video)
    if block == first:
        bad.append("the model did not move the block past the framebuffer")
    print(f"apple-stage1: a framebuffer on the kernel's block: "
          + (f"placed past it at {block:#x} and entered" if not bad else "FAILED"))
    for b in bad:
        print(f"  {b}")
    failed |= bool(bad)

    # RAM ending one byte short of the footprint: no room, refused.
    short = first + KERNEL_TEXT + KERNEL_FOOTPRINT - 1 - RAM
    code, lines, _ = boot(a.qemu, str(raw), load, a.deadline, False, top, mem_size=short)
    want = [f"[STAGE1] status 0x{v:016x}" for v in (1, 2, 3, NO_KERNEL_ROOM)]
    ok = code == NO_KERNEL_ROOM and lines == want
    print("apple-stage1: RAM ending inside the kernel's block: "
          + (f"refused ({NO_KERNEL_ROOM:#x})" if ok else f"FAILED, exit {code}, {lines}"))
    failed |= not ok

    # No random-seed in /chosen: the kernel would have no entropy, refused.
    code, lines, _ = boot(a.qemu, str(raw), load, a.deadline, False, top, seed=None)
    want = [f"[STAGE1] status 0x{v:016x}" for v in (1, 2, 3, NO_SEED)]
    ok = code == NO_SEED and lines == want
    print("apple-stage1: no random-seed in /chosen: "
          + (f"refused ({NO_SEED:#x})" if ok else f"FAILED, exit {code}, {lines}"))
    failed |= not ok

    for name, mutant, length, stop in mutants(image, unattested):
        raw = tmpd / "mutant.bin"
        raw.write_bytes(carrying(a.stage, a.elf, mutant, length))
        top = max(TOP, page_up(load + raw.stat().st_size))
        code, lines, _ = boot(a.qemu, str(raw), load, a.deadline, False, top)
        # A refusal comes with caching on, before it goes off again; a bad
        # header before caching is on.
        steps = (1, 2) if stop == BAD_CARRY else (1, 2, 3)
        want = [f"[STAGE1] status 0x{v:016x}" for v in steps + (stop,)]
        ok = code == stop and lines == want
        print(f"apple-stage1: {name}: " + (f"refused ({stop:#x})" if ok else f"FAILED, exit {code}, {lines}"))
        failed |= not ok
    return failed


def exec_boot(a):
    """A signed, attested ET_EXEC: admitted, then refused a place."""
    stage, elf = str(Path(a.exec_stage).resolve()), str(Path(a.exec_elf).resolve())
    raw = Path(tempfile.mkdtemp()) / "carrying.bin"
    raw.write_bytes(carrying(stage, elf, Path(a.exec_kernel).read_bytes()))
    load = LOADS[0]
    top = max(TOP, page_up(load + raw.stat().st_size))
    code, lines, tmp = boot(a.qemu, str(raw), load, a.deadline, False, top)
    want = [f"[STAGE1] status 0x{v:016x}" for v in (1, 2, 3, KERNEL_UNPLACEABLE)]
    ok = code == KERNEL_UNPLACEABLE and lines == want and (tmp / "stage1-kernel-check.bin").exists()
    print("apple-stage1: a signed, attested ET_EXEC kernel: "
          + (f"admitted, then refused a place ({KERNEL_UNPLACEABLE:#x})" if ok
             else f"FAILED, exit {code}, {lines}"))
    return not ok


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stage", required=True, help="the raw stage image, built with --features semihosting")
    ap.add_argument("--elf", required=True, help="the same build's ELF, for its symbols")
    ap.add_argument("--qemu", default="qemu-system-aarch64")
    ap.add_argument("--deadline", type=float, default=60.0)
    ap.add_argument("--kernel", help="a signed, attested kernel image the stage was built to trust")
    ap.add_argument("--unattested", help="the same kernel signed but without its trailer")
    ap.add_argument("--object", help="--stage carrying --kernel, as nonos-apple-boot-object wrote it")
    ap.add_argument("--exec-stage", help="a raw stage built to trust --exec-kernel")
    ap.add_argument("--exec-elf", help="that stage's ELF")
    ap.add_argument("--exec-kernel", help="a signed, attested ET_EXEC kernel")
    a = ap.parse_args()
    if bool(a.kernel) != bool(a.unattested):
        ap.error("--kernel and --unattested go together")
    if a.object and not a.kernel:
        ap.error("--object needs --kernel, the kernel it carries")
    if len({bool(a.exec_stage), bool(a.exec_elf), bool(a.exec_kernel)}) != 1:
        ap.error("--exec-stage, --exec-elf and --exec-kernel go together")
    # QEMU runs in a directory of its own, where the stage writes its tree.
    a.stage, a.elf = str(Path(a.stage).resolve()), str(Path(a.elf).resolve())
    failed = False
    for load, e2h in [(load, e2h) for load in LOADS for e2h in (False, True)]:
        code, lines, tmp = boot(a.qemu, a.stage, load, a.deadline, e2h)
        bad = judge(code, lines, tmp, load, a.elf)
        mode = "E2H=1" if e2h else "E2H=0"
        print(f"apple-stage1: loaded at {load:#x}, {mode}: " + ("passed" if not bad else "FAILED"))
        for b in bad:
            print(f"  {b}")
        failed |= bool(bad)
    code, lines, _ = boot(a.qemu, a.stage, MISALIGNED, 10.0)
    if code is not None or lines:
        print(f"apple-stage1: loaded at {MISALIGNED:#x}: FAILED, ran (exit {code}, {lines})")
        failed = True
    else:
        print(f"apple-stage1: loaded at {MISALIGNED:#x}: refused, nothing ran")
    if a.kernel:
        failed |= kernel_boots(a, Path(a.kernel).read_bytes(), Path(a.unattested).read_bytes())
    if a.exec_stage:
        failed |= exec_boot(a)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
