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
"""The three runs of CMP-KRN, each as many times as asked, each log kept
under its label: the latency program and probes on the host, the same as
the init of a Linux KVM guest, and the NONOS boot of
userland/capsule_spawn_proof/latency.sh. Both guests get the QEMU,
accelerator, CPU model, memory and CPUs of the NONOS boot."""

import os
import shutil
import subprocess

import build
import initramfs
import oslat
from build import OUT, ROOT, nix, sh
from nonos_qemu import machine

MEM, SMP, TIMEOUT = "4G", 4, 600


def host_runs(reps, logs):
    prog, probes = build.program(static=False), oslat.build(OUT, static=False)
    for i in range(reps):
        path = os.path.join(OUT, f"host-{i}.log")
        with open(path, "w") as f:
            r = subprocess.run([prog], stdout=f, check=False)
            oslat.run_probes(probes, f)
        logs.append(("Linux, host", path, f"the latency program exited {r.returncode}" if r.returncode else None))


def linux_runs(reps, logs, facts):
    kernel, qemu = nix("nixpkgs#linuxPackages.kernel"), nix("nixpkgs#qemu")
    initrd = os.path.join(OUT, "init.cpio")
    prog, libs = build.guest_program(facts)
    probes = build.guest_probes(libs)
    initramfs.build(prog, initrd, libs, extra=[("oslat", probes)])
    facts["linux guest kernel"] = os.path.basename(kernel)
    facts["qemu"] = sh(os.path.join(qemu, "bin", "qemu-system-x86_64"), "--version").splitlines()[0]
    for i in range(reps):
        path = os.path.join(OUT, f"linux-{i}.log")
        argv = [os.path.join(qemu, "bin", "qemu-system-x86_64"), "-machine", "q35", "-m", MEM,
                "-smp", str(SMP), *machine.accel(), "-kernel", os.path.join(kernel, "bzImage"),
                "-initrd", initrd, "-append", "console=ttyS0 loglevel=1 panic=-1",
                "-display", "none", "-serial", f"file:{path}", "-no-reboot"]
        try:
            r = subprocess.run(argv, timeout=TIMEOUT, check=False)
            why = f"QEMU exited {r.returncode}" if r.returncode else None
        except subprocess.TimeoutExpired:
            why = f"the guest ran past {TIMEOUT} s"
        logs.append(("Linux, KVM guest", path, why))


def nonos_runs(reps, logs, facts):
    script = os.path.join(ROOT, "userland", "capsule_spawn_proof", "latency.sh")
    # The serial log, not latency.log alone: it holds the latency lines and
    # the [BENCH] boot marks.
    kept = os.path.join(ROOT, "target", "latency", "serial.log")
    for i in range(reps):
        # A boot that leaves no log must count as missing, never as the last one.
        if os.path.exists(kept):
            os.remove(kept)
        r = subprocess.run(["bash", script], check=False, env=dict(os.environ, QEMU_MEM=MEM))
        why = f"latency.sh exited {r.returncode}, its image build or boot failed" if r.returncode else None
        path = os.path.join(OUT, f"nonos-{i}.log")
        if os.path.exists(kept):
            shutil.copy(kept, path)
        else:
            open(path, "w").close()
            why = why or "the boot left no serial log"
        logs.append(("NONOS, KVM guest", path, why))
    # The image of a boot that ran, never one an earlier build left behind.
    booted = any(why is None for label, _, why in logs if label.startswith("NONOS"))
    facts["nonos image sha256"] = sh("sha256sum", os.path.join(
        ROOT, "target/dev/tree/target/release/dev/nonos.img")).split()[0] if booted else "none, no boot ran"
