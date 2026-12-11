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

"""What this runner is, read from the runner: the record carries it, and the
feasibility decision reads it."""

import os
import platform
import shutil
import subprocess

from . import launch, tcg
from .feasible import Runner

EMULATORS = {"x86_64": "qemu-system-x86_64", "aarch64": "qemu-system-aarch64",
             "riscv64": "qemu-system-riscv64"}


def mem_gib():
    """MemTotal in whole GiB, rounded down: a row may not ask past it."""
    with open("/proc/meminfo") as f:
        for line in f:
            if line.startswith("MemTotal:"):
                return int(line.split()[1]) // (1024 * 1024)
    raise RuntimeError("/proc/meminfo has no MemTotal")


def disk_gib(path):
    """Free space where row memory files go, in whole GiB, rounded down."""
    os.makedirs(path, exist_ok=True)
    st = os.statvfs(path)
    return (st.f_bavail * st.f_frsize) // (1 << 30)


def kvm():
    return os.access("/dev/kvm", os.R_OK | os.W_OK)


OPENSBI = "/usr/share/qemu/opensbi-riscv64-generic-fw_dynamic.bin"


def firmware():
    """Which firmware this runner has: The builds of OVMF by their files, QEMU
    own -kernel always, and OpenSBI where the -bios default of QEMU finds it."""
    have = {name: all(os.path.isfile(p) for p in launch.firmware_paths(name)) for name in launch.FIRMWARE}
    have["direct"] = True
    have["opensbi"] = os.path.isfile(OPENSBI)
    return have


def runner(rows, scratch, images=()):
    emulators = {arch: shutil.which(binary) is not None for arch, binary in EMULATORS.items()}
    have_x86 = emulators["x86_64"]
    cpus = sorted({r.cpu for r in rows if r.cpu and r.arch == "x86_64"})
    dropped = {c: tcg.probe(EMULATORS["x86_64"], c) for c in cpus} if have_x86 else {}
    return Runner(kvm(), mem_gib(), disk_gib(scratch), emulators, firmware(), shutil.which("swtpm") is not None, dropped,
                  frozenset(images))


def qemu_version(binary):
    try:
        out = subprocess.run([binary, "--version"], capture_output=True, text=True, timeout=10).stdout
    except (OSError, subprocess.TimeoutExpired) as e:
        return f"unknown: {e}"
    return out.splitlines()[0].strip() if out else "unknown: no output"


def commit(root):
    def git(*args):
        return subprocess.run(["git", *args], cwd=root, capture_output=True, text=True).stdout.strip()

    return {"id": git("rev-parse", "HEAD"), "clean": git("status", "--porcelain", "--untracked-files=no") == ""}


def host(rows_runner):
    return {"cpus": os.cpu_count() or 0, "mem_gb": rows_runner.mem_gb, "disk_gb": rows_runner.disk_gb,
            "kvm": rows_runner.kvm,
            "kernel": platform.release(), "machine": platform.machine()}
