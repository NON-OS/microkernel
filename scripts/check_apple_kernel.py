"""Boot the real NONOS aarch64 kernel through the Apple first stage under
QEMU, as iBoot would, and hold what it says and draws.

check_apple_stage1.py boots the stage with a test kernel that only reports
what it was handed. This boots it carrying the kernel itself, signed and
attested under throwaway keys, built with nonos-log-tail so its console
stays in RAM. The harness is the one of that check (an Apple device tree and boot
arguments in virt RAM, the stage entered at EL2 with the MMU off and E2H
set), with the AIC window an M5 has and its info registers answering as an
AIC3 with 896 interrupts on one die, and a 1280x800 framebuffer.

The stage must say it entered the kernel (0x58). The kernel log, read from
its own buffer in guest RAM by symbol, must hold in order: the tree taken,
the AIC3 found in it, the move to TTBR1, the AIC3 brought up. The tree
must name /chosen rng-seed, and the kernel must have wiped it once read:
the M5 has no RNDR, so that seed keys its pointer authentication. The panel
must hold the kernel console under the stage lines (boot/panel.rs): a
MacBook has no UART in reach, so those rows are all a person sees.

The kernel must write nothing to the PL011 QEMU virt has at 0x9000000:
under a NONOS loader it drives only the UART the tree names, since on an
Apple machine nothing answers there and a write stops the core.

QEMU has no Apple IPI registers, so the kernel stops at its first, with a
fatal trap on the panel; everything up to it is what this holds.
"""
import argparse
import re
import struct
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import check_apple_evidence as ev  # noqa: E402
import check_apple_stage1 as c  # noqa: E402

AIC_WINDOW = 0x1C_C000
AIC_INFO1 = 0x380
AIC_INFO3 = 0x400 | 1 << 24
WIDTH, HEIGHT = 1280, 800
STRIDE = WIDTH * 4
FB = c.RAM + 0x7000_0000
ENTERED = 0x58
# BootHandoffV1: magic, version, size, flags, entry, then the framebuffer
# (ptr, size, width, height, stride, format, cursor_y).
HANDOFF_CURSOR_Y = 24 + 32
SAYS = (
    rb"\[NONOS\] dtb at ",
    rb"\[DT\] Apple AIC3 core=",
    rb"\[MMU\] the kernel runs from TTBR1",
    rb"\[AIC\] AIC3 up: 896 interrupts on 1 die\(s\)",
)


def kernel_log(ram, elf, load):
    """The head of the kernel console kept in RAM (sys::serial::tail FIRST)."""
    seg = subprocess.run(["llvm-readelf", "-l", elf], check=True, capture_output=True, text=True).stdout
    vmin = min(int(l.split()[2], 16) for l in seg.splitlines() if l.strip().startswith("LOAD"))
    nm = subprocess.run(["llvm-nm", "-C", "-S", elf], check=True, capture_output=True, text=True).stdout
    for line in nm.splitlines():
        p = line.split(None, 3)
        if len(p) == 4 and p[3] == "nonos_kernel::sys::serial::tail::FIRST":
            at, size = int(p[0], 16), int(p[1], 16)
            with open(ram, "rb") as f:
                f.seek(load + (at - vmin) - c.VIRT_RAM)
                return f.read(size)
    raise ValueError("the kernel keeps no console in RAM: build it with nonos-log-tail")


def chosen_prop(dtb, want):
    """Offset and length of /chosen `want` in the flattened tree `dtb`."""
    off_struct, off_strings = struct.unpack_from(">II", dtb, 8)
    at, depth, path = off_struct, 0, []
    while True:
        tok = struct.unpack_from(">I", dtb, at)[0]
        if tok == 1:
            end = dtb.index(b"\0", at + 4)
            path.append(dtb[at + 4:end])
            at = (end + 4) & ~3
        elif tok == 2:
            path.pop()
            at += 4
        elif tok == 3:
            length, name = struct.unpack_from(">II", dtb, at + 4)
            key = dtb[off_strings + name:dtb.index(b"\0", off_strings + name)]
            if path == [b"", b"chosen"] and key == want:
                return at + 12, length
            at = (at + 12 + length + 3) & ~3
        elif tok == 4:
            at += 4
        else:
            return None


def lit_rows(ram):
    """Pixel rows of the framebuffer with anything drawn on them."""
    with open(ram, "rb") as f:
        f.seek(FB - c.VIRT_RAM)
        fb = f.read(STRIDE * HEIGHT)
    return [y for y in range(HEIGHT) if any(fb[y * STRIDE:(y + 1) * STRIDE])]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--stage", required=True, help="the raw stage, built with --features semihosting")
    ap.add_argument("--elf", required=True, help="the ELF of the same build")
    ap.add_argument("--kernel", required=True, help="the signed, attested kernel the stage trusts")
    ap.add_argument("--kernel-elf", required=True, help="the kernel ELF, built with nonos-log-tail")
    ap.add_argument("--trailer", required=True, help="the trailer of the stage, carried after the kernel")
    ap.add_argument("--record", required=True, help="the boot-root record, carried after the trailer")
    ap.add_argument("--qemu", default="qemu-system-aarch64")
    ap.add_argument("--deadline", type=float, default=60.0)
    a = ap.parse_args()

    c.AIC_LEN = AIC_WINDOW
    real = subprocess.run

    pl011 = Path(a.stage).resolve().parent / "virt-pl011.txt"
    pl011.unlink(missing_ok=True)

    def run(cmd, **kw):
        if cmd[0] == a.qemu:
            # The UART of virt itself, which an Apple machine lacks: the
            # kernel under a NONOS loader must never write it.
            cmd[cmd.index("-serial") + 1] = f"file:{pl011}"
            cmd = cmd + ["-device", f"loader,addr={c.AIC + 4:#x},data={AIC_INFO1:#x},data-len=4",
                         "-device", f"loader,addr={c.AIC + 0xC:#x},data={AIC_INFO3:#x},data-len=4"]
        return real(cmd, **kw)

    c.subprocess.run = run
    tmp_dir = Path(a.stage).resolve().parent
    obj = tmp_dir / "kernel-check-object.bin"
    # The trailer, the record, and stand-ins for the manifest and the file of
    # the trackpad: the virt machine has no trackpad, so none is read.
    blocks = [Path(a.trailer).read_bytes(), Path(a.record).read_bytes(),
              b"a manifest", bytes(range(251)) * 401]
    obj.write_bytes(ev.append(c.carrying(a.stage, a.elf, Path(a.kernel).read_bytes()), blocks))
    rela = (c.symbol(a.elf, "__rela_start"), c.symbol(a.elf, "__rela_end"))
    measured = ev.measure(Path(a.stage).read_bytes(), rela, c.symbol(a.elf, "__load_end"))
    code, lines, tmp = c.boot(a.qemu, str(obj), c.LOADS[0], a.deadline, True,
                              video=(FB, STRIDE, WIDTH, HEIGHT, 30))
    placed = tmp / "stage1-kernel-placed.bin"
    in_use = [(c.LOADS[0], c.LOADS[0] + c.symbol(a.elf, "__image_end"))]
    if placed.exists():
        block, _, _, end, _ = struct.unpack("<5Q", placed.read_bytes()[:40])
        in_use.append((block, end))
    bad = ev.check(tmp, c.VIRT_RAM, in_use, blocks, measured)
    steps = [int(l.split()[-1], 16) for l in lines if l.startswith("[STAGE1] status")]
    if not steps or steps[-1] != ENTERED:
        bad.append(f"the stage did not enter the kernel: steps {[hex(s) for s in steps]}")
    if not placed.exists():
        bad.append("the stage placed no kernel")
    else:
        _, load, _, _, _ = struct.unpack("<5Q", placed.read_bytes()[:40])
        log = kernel_log(tmp / "ram.img", a.kernel_elf, load)
        at = 0
        for says in SAYS:
            m = re.compile(says).search(log, at)
            if m is None:
                bad.append(f"the kernel did not say {says.decode()!r} after offset {at}")
                break
            at = m.end()
        # The seed the stage put in /chosen rng-seed, wiped by the kernel
        # once its RNG and pointer authentication were keyed from it.
        dtb = (tmp / "stage1-kernel.dtb").read_bytes()
        seed = chosen_prop(dtb, b"rng-seed")
        if seed is None or seed[1] < 32 or not any(dtb[seed[0]:seed[0] + seed[1]]):
            bad.append("the stage named no rng-seed in the kernel tree")
        else:
            tree = struct.unpack("<5Q", placed.read_bytes()[:40])[4]
            with open(tmp / "ram.img", "rb") as f:
                f.seek(tree + seed[0] - c.VIRT_RAM)
                if any(f.read(seed[1])):
                    bad.append("the kernel left /chosen rng-seed in its tree unwiped")
        text = re.sub(rb"[^\x20-\x7e\n]", b"", log.replace(b"\r", b"")).decode()
        print("\n".join("  kernel: " + l for l in text.strip().splitlines()[:40]))
    # The stage hands over the row it drew down to (the handoff framebuffer
    # cursor_y); the kernel console must draw under it.
    handoff = tmp / "stage1-handoff.bin"
    cursor = struct.unpack_from("<I", handoff.read_bytes(), HANDOFF_CURSOR_Y)[0] if handoff.exists() else HEIGHT
    if not any(y > cursor for y in lit_rows(tmp / "ram.img")):
        bad.append(f"nothing drawn on the panel under the stage lines (row {cursor})")
    if pl011.exists() and pl011.stat().st_size:
        bad.append(f"the kernel wrote {pl011.stat().st_size} bytes to the virt PL011, which a Mac lacks")
    for b in bad:
        print("apple-kernel: " + b)
    if bad:
        sys.exit(1)
    print("apple-kernel: the stage entered the kernel; its log and the panel hold every step")
    print(f"apple-kernel: the stage handed its trailer, record, trackpad firmware and measurement {measured.hex()}")


if __name__ == "__main__":
    main()
