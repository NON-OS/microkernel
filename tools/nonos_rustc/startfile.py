# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The start file of a build script in the toolchain rustc-test carries
(userland/nonos_rustc/carry.sh). rustc links the program of a build
script, a static PIE of the musl triple, with the rcrt1.o of the
self-contained objects of the sysroot. The rcrt1.o the C library builds
is that of musl on Linux: it relocates the program itself, which the
NONOS loader has done, reads a stack the kernel leaves empty, and defines
none of the start state libc.a reads, so the link fails on an undefined
__nonos_start_cwd. crt1.o, the NONOS start file nonos-cc links for every
static PIE, takes its place."""

import shutil
import subprocess
from pathlib import Path

PREFIX = "__nonos_"


def symbols(path, *flags):
    """The global symbols llvm-nm lists of `path` under `flags`."""
    out = subprocess.run(["llvm-nm", "--extern-only", "--format=just-symbols", *flags, str(path)],
                         check=True, capture_output=True, text=True).stdout
    return {s for s in out.split() if not s.endswith(":")}


def needed(libc):
    """The NONOS symbols `libc` asks of the start file: those it names and
    no member of it defines."""
    asked = symbols(libc, "--undefined-only") - symbols(libc, "--defined-only")
    return {s for s in asked if s.startswith(PREFIX)}


def place(self_contained, lib):
    """crt1.o of the C library under `lib` put as rcrt1.o under
    `self_contained`; refused when it leaves a NONOS symbol libc.a asks of
    the start file undefined."""
    start = Path(self_contained) / "rcrt1.o"
    shutil.copyfile(Path(lib) / "crt1.o", start)
    lacking = needed(Path(lib) / "libc.a") - symbols(start, "--defined-only")
    if lacking or "_start" not in symbols(start, "--defined-only"):
        raise SystemExit(f"{start}: no start for NONOS, lacking {' '.join(sorted(lacking)) or '_start'}")
    return start
