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
"""The CMP-KRN latency run on one machine: the latency program on the host,
the same program as the init of a Linux KVM guest, and the NONOS booted
figures of userland/capsule_spawn_proof/latency.sh, each as many times as
asked. The guest has the QEMU, accelerator, CPU model, memory and CPUs the
NONOS boot has (pkgs.qemu, tools/nonos_qemu/machine.py, latency.sh), and
the Linux kernel of the nixpkgs the flake locks, so the boot that differs
is the kernel and nothing around it.

    python3 benchmarks/kernel-latency/run.py [--reps 5] [--only host,linux,nonos]

Every log, the machine and versions, and summary.md go to
target/kernel-latency/. A run with a guest stops without /dev/kvm, as
latency.sh does: a figure under emulation says nothing about either
kernel. The host run needs no KVM. Each run also takes the probes of the
O-K rows (oslat.py), so their table is in the same summary."""

import argparse
import os
import platform
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
sys.path.insert(0, HERE)

import failures  # noqa: E402
import initramfs  # noqa: E402
import oslat  # noqa: E402
from nonos_qemu import machine  # noqa: E402

OUT = os.path.join(ROOT, "target", "kernel-latency")
MEM, SMP, TIMEOUT = "4G", 4, 600


def sh(*argv, **kw):
    return subprocess.run(argv, check=True, text=True, capture_output=True, **kw).stdout.strip()


def nix(attr):
    return sh("nix", "build", "--no-link", "--print-out-paths", "--inputs-from", ROOT, attr)


def program(static):
    kind = "static" if static else "host"
    env = dict(os.environ, CARGO_TARGET_DIR=os.path.join(OUT, f"cargo-{kind}"))
    if static:
        env["RUSTFLAGS"] = "-C target-feature=+crt-static"
    sh("cargo", "build", "--release", "--locked", "--target", "x86_64-unknown-linux-gnu",
       "--manifest-path", os.path.join(HERE, "Cargo.toml"), env=env)
    return os.path.join(OUT, f"cargo-{kind}", "x86_64-unknown-linux-gnu", "release", "linux-latency")


def guest_program(facts):
    """The program for the guest and the libraries it needs: linked static
    where the machine has a static C library, else as the host builds it,
    with its loader and libraries carried into the initramfs. Only the
    start of the program differs; the timed calls are raw system calls or
    the same libc calls either way."""
    try:
        facts["linux guest program"] = "static"
        return program(static=True), []
    except subprocess.CalledProcessError:
        prog = program(static=False)
        libs = initramfs.needs(prog, sh("ldd", prog))
        facts["linux guest program"] = f"dynamic, loader and {len(libs)} libraries in the initramfs"
        return prog, libs


def host_runs(reps, logs):
    prog, probes = program(static=False), oslat.build(OUT, static=False)
    for i in range(reps):
        path = os.path.join(OUT, f"host-{i}.log")
        with open(path, "w") as f:
            subprocess.run([prog], stdout=f, check=False)
            oslat.run_probes(probes, f)
        logs.append(("Linux, host", path))


def guest_probes(libs):
    """linux_lat for the guest, static where the machine can link it so,
    else as the host links it; the libraries it needs added to `libs`."""
    try:
        return oslat.build(OUT, static=True)
    except subprocess.CalledProcessError:
        probes = oslat.build(OUT, static=False)
        libs.extend(p for p in initramfs.needs(probes, sh("ldd", probes)) if p not in libs)
        return probes


def linux_runs(reps, logs, facts):
    kernel, qemu = nix("nixpkgs#linuxPackages.kernel"), nix("nixpkgs#qemu")
    initrd = os.path.join(OUT, "init.cpio")
    prog, libs = guest_program(facts)
    probes = guest_probes(libs)
    initramfs.build(prog, initrd, libs, extra=[("oslat", probes)])
    facts["linux guest kernel"] = os.path.basename(kernel)
    facts["qemu"] = sh(os.path.join(qemu, "bin", "qemu-system-x86_64"), "--version").splitlines()[0]
    for i in range(reps):
        path = os.path.join(OUT, f"linux-{i}.log")
        argv = [os.path.join(qemu, "bin", "qemu-system-x86_64"), "-machine", "q35", "-m", MEM,
                "-smp", str(SMP), *machine.accel(), "-kernel", os.path.join(kernel, "bzImage"),
                "-initrd", initrd, "-append", "console=ttyS0 loglevel=1 panic=-1",
                "-display", "none", "-serial", f"file:{path}", "-no-reboot"]
        subprocess.run(argv, timeout=TIMEOUT, check=False)
        logs.append(("Linux, KVM guest", path))


def nonos_runs(reps, logs, facts):
    script = os.path.join(ROOT, "userland", "capsule_spawn_proof", "latency.sh")
    # The serial log, not latency.log alone: it holds the latency lines and
    # the [BENCH] boot marks.
    kept = os.path.join(ROOT, "target", "latency", "serial.log")
    for i in range(reps):
        # A boot that leaves no log must count as missing, never as the last one.
        if os.path.exists(kept):
            os.remove(kept)
        subprocess.run(["bash", script], check=False, env=dict(os.environ, QEMU_MEM=MEM))
        path = os.path.join(OUT, f"nonos-{i}.log")
        if os.path.exists(kept):
            shutil.copy(kept, path)
        else:
            open(path, "w").close()
        logs.append(("NONOS, KVM guest", path))
    facts["nonos image sha256"] = sh("sha256sum", os.path.join(
        ROOT, "target/dev/tree/target/release/dev/nonos.img")).split()[0]


def cpu_model():
    with open("/proc/cpuinfo") as f:
        return next((l.split(":", 1)[1].strip() for l in f if l.startswith("model name")), "?")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--reps", type=int, default=5)
    ap.add_argument("--only", default="host,linux,nonos")
    a = ap.parse_args()
    guests = {"linux", "nonos"} & set(a.only.split(","))
    if guests and not os.access("/dev/kvm", os.R_OK | os.W_OK):
        sys.exit("run.py: no writable /dev/kvm; figures under emulation are not kept")
    os.makedirs(OUT, exist_ok=True)
    facts = {"commit": sh("git", "-C", ROOT, "rev-parse", "HEAD"),
             "date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
             "cpu": cpu_model(), "host kernel": platform.release(), "reps": str(a.reps)}
    logs = []
    only = a.only.split(",")
    if "host" in only:
        host_runs(a.reps, logs)
    if "linux" in only:
        linux_runs(a.reps, logs, facts)
    if "nonos" in only:
        nonos_runs(a.reps, logs, facts)
    pairs = [f"{label}={path}" for label, path in logs]
    table = sh(program(static=False), "summarize", *pairs)
    texts, named = [], []
    for label, path in logs:
        with open(path, errors="replace") as f:
            text = f.read()
        texts.append((label, text))
        named.append((label, path, text))
    # sh() strips the last newline the summary printed; put it back.
    table += "\n\n" + oslat.table(texts)
    failed, n_failed = failures.section(named)
    table += "\n" + failed
    head = "".join(f"- {k}: {v}\n" for k, v in facts.items())
    with open(os.path.join(OUT, "summary.md"), "w") as f:
        f.write(f"# CMP-KRN latency run\n\n{head}\n{table}\n")
    print(head + "\n" + table)
    if n_failed:
        sys.exit(f"run.py: {n_failed} lines say FAIL; see summary.md")


if __name__ == "__main__":
    main()
