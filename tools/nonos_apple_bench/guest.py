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
"""One run of a boot object in QEMU: the guest, its monitor and its RAM."""

import re
import socket
import subprocess
import time
from pathlib import Path

from . import machine

CORE = re.compile(r"PC=([0-9a-f]+).*?PSTATE=\S+ \S+ EL([0-3])", re.S)
CPUS = {"hvf": "host", "tcg": "max"}


def lay_out(folder, height=machine.HEIGHT, timer_fiq=False):
    """The files the guest starts from, its RAM with the seeds in it."""
    adt = machine.adt()
    (folder / "adt.bin").write_bytes(adt)
    (folder / "args.bin").write_bytes(machine.boot_args(len(adt), height))
    (folder / "stub.bin").write_bytes(machine.stub(timer_fiq))
    with open(folder / "ram.img", "wb") as ram:
        ram.truncate(machine.GUEST_GIB << 30)
        for at, value in machine.seeds():
            ram.seek(at - machine.VIRT_RAM)
            ram.write(value)


def command(qemu, accel, folder, boot_object):
    size = f"{machine.GUEST_GIB}G"
    load = [(folder / "adt.bin", machine.ADT), (folder / "args.bin", machine.ARGS), (boot_object, machine.LOAD)]
    return [qemu, "-accel", accel, "-cpu", CPUS[accel], "-smp", "2", "-m", size,
            "-M", "virt,gic-version=3,virtualization=on,highmem=on,memory-backend=ram",
            "-object", f"memory-backend-file,id=ram,size={size},mem-path={folder / 'ram.img'},share=on",
            "-nographic", "-display", "none", "-serial", "none",
            "-monitor", f"unix:{folder / 'mon.sock'},server,nowait",
            "-bios", str(folder / "stub.bin")] + [
        part for path, at in load for part in ("-device", f"loader,file={path},addr={at:#x},force-raw=on")]


def monitor(path, line):
    """The answer of the QEMU monitor to one command."""
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(10)
        s.connect(str(path))

        def answer():
            data = b""
            while not data.endswith(b"(qemu) "):
                part = s.recv(65536)
                if not part:
                    raise ConnectionError("the QEMU monitor closed")
                data += part
            return data.decode(errors="replace")

        answer()
        s.sendall(line.encode() + b"\n")
        return answer()


def panel(ram, height):
    with open(ram, "rb") as f:
        f.seek(machine.PANEL - machine.VIRT_RAM)
        return f.read(machine.STRIDE * height)


def run(qemu, accel, folder, boot_object, seconds, height=machine.HEIGHT, samples=4):
    """Run for `seconds`: the panel, the registers, the (program counter,
    exception level) of the booting core sampled at the end, and whether QEMU
    was still running by then."""
    # On the cores of a Mac the run stays what it was: no tick was tried there.
    lay_out(folder, height, timer_fiq=accel == "tcg")
    log = folder / "qemu.log"
    with open(log, "wb") as err:
        guest = subprocess.Popen(command(qemu, accel, folder, boot_object), stdin=subprocess.DEVNULL,
                                 stdout=err, stderr=err)
        try:
            guest.wait(timeout=seconds)
            return panel(folder / "ram.img", height), "", [], False
        except subprocess.TimeoutExpired:
            at = []
            for _ in range(samples):
                at += CORE.findall(monitor(folder / "mon.sock", "info registers"))
                time.sleep(0.2)
            registers = monitor(folder / "mon.sock", "info registers -a")
            return panel(folder / "ram.img", height), registers, [(int(pc, 16), int(el)) for pc, el in at], True
        finally:
            guest.kill()
            guest.wait()
            Path(folder / "ram.img").unlink()
