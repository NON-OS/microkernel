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
"""The programs of the CMP-KRN run, built where it runs: the latency
program for the host, and for the guest static where the machine has a
static C library, else as the host builds it with the loader and
libraries it needs, the same for the O-K probes. Every command is checked:
a build that fails stops the run, so no figure comes from a stale binary."""

import os
import subprocess

import initramfs
import oslat

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
OUT = os.path.join(ROOT, "target", "kernel-latency")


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


def guest_probes(libs):
    """linux_lat for the guest, static where the machine can link it so,
    else as the host links it; the libraries it needs added to `libs`."""
    try:
        return oslat.build(OUT, static=True)
    except subprocess.CalledProcessError:
        probes = oslat.build(OUT, static=False)
        libs.extend(p for p in initramfs.needs(probes, sh("ldd", probes)) if p not in libs)
        return probes
