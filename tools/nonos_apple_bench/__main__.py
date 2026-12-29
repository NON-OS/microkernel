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
"""Boot the Apple boot object on the cores of this Mac, inside macOS.

    make nonos-mk-apple-bench [BENCH_SECONDS=45] [BENCH_OUT=DIR] [BENCH_DESKTOP=1]
    tools/nonos-apple-bench symbol --pc PC --load ADDRESS --elf DIR/kernel.elf

It writes the panel as text and as a PNG, the registers and the log of the
build to DIR, a new folder outside the repository, and ends with 1 when the
panel does not show init past its spawns or shows a refusal, a stop or a trap,
or the core is no longer in the kernel (judge.py). Keys are made for the run and deleted with it. A bench object is
patched and never goes on a disk. --accel tcg runs the same object without
Apple cores, on any machine.
"""

import argparse
import platform
import sys
import tempfile
from pathlib import Path

from . import build, font, guest, judge, machine, panel, symbol
from .keys import Keys, outside

TOOLS = ("enroll", "sign", "embed", "object", "capsule_sign", "objcopy")


def run(a):
    if a.accel == "hvf" and (platform.system(), platform.machine()) != ("Darwin", "arm64"):
        raise SystemExit("apple-bench: Apple cores need macOS on Apple silicon; --accel tcg runs without them")
    out = outside(a.out or tempfile.mkdtemp(prefix="nonos-apple-bench-"), build.TREE)
    out.mkdir(parents=True, exist_ok=True)
    if any(out.iterdir()):
        raise SystemExit(f"apple-bench: {out} is not empty")
    # A socket path has about 100 bytes, less than --out may take.
    with tempfile.TemporaryDirectory(prefix="nab-") as folder:
        keys, sh = Keys(Path(folder) / "keys"), build.Shell(build.TREE, out / "build.log")
        keys.make(sh, a.capsule_sign)
        boot_object, counts = build.boot_object(sh, a, keys, out, a.desktop)
        keys.delete()
        print(f"apple-bench: {counts[0]} register accesses patched in the kernel, {counts[1]} in the stage")
        height = machine.height(a.desktop)
        raw, registers, samples, alive = guest.run(a.qemu, a.accel, Path(folder), boot_object, a.seconds, height)
        qemu_log = (Path(folder) / "qemu.log").read_text(errors="replace")
    size = machine.WIDTH, height, machine.STRIDE
    lines = panel.text(raw, *size, font.glyphs())
    picture = panel.png(raw, *size)
    (out / "panel.png").write_bytes(picture)
    (out / "panel.txt").write_text("".join(line + "\n" for line in lines))
    (out / "registers.txt").write_text(registers)
    (out / "qemu.log").write_text(qemu_log)
    print("".join(f"  panel: {line}\n" for line in lines), end="")
    print("apple-bench: program counters", " ".join(f"{pc:#x} EL{el}" for pc, el in samples) or "none")
    bad = judge.judge(lines, alive, samples, picture if a.desktop else None)
    for line in bad:
        print("apple-bench: " + line)
    where = "Apple cores under macOS" if a.accel == "hvf" else "emulated cores"
    print(f"apple-bench: {'FAIL' if bad else 'pass'} on {where}, not a run on a bare Mac; {out}")
    return 1 if bad else 0


def find_symbol(a):
    at, name = symbol.find(a.elf, a.pc, a.load)
    print(f"{a.pc:#x} is {at:#x} in the ELF: {name}")
    return 0


def main(argv=None):
    number = lambda text: int(text, 0)  # noqa: E731
    ap = argparse.ArgumentParser(prog="nonos-apple-bench", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(required=True)
    p = sub.add_parser("run", help="build the bench object and boot it")
    for tool in TOOLS:
        p.add_argument(f"--{tool.replace('_', '-')}", required=True)
    p.add_argument("--qemu", default="qemu-system-aarch64")
    p.add_argument("--accel", choices=sorted(guest.CPUS), default="hvf")
    p.add_argument("--seconds", type=float, default=45)
    p.add_argument("--out", type=Path)
    p.add_argument("--desktop", action="store_true", help="a kernel with the desktop, judged by its picture")
    p.set_defaults(do=run)
    p = sub.add_parser("symbol", help="the kernel function a program counter is in")
    p.add_argument("--pc", type=number, required=True)
    p.add_argument("--load", type=number, required=True)
    p.add_argument("--elf", type=Path, required=True)
    p.set_defaults(do=find_symbol)
    a = ap.parse_args(argv)
    return a.do(a)


if __name__ == "__main__":
    sys.exit(main())
