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
"""bootstrap.toml of userland/nonos_rustc: the Rust bootstrap (x.py) on
the build machine builds rustc, cargo and rust-lld that run on NONOS as the
musl triple, linked with the NONOS C library (musl-root) and libc++, and
std for that triple and for the NONOS user target.

LLVM is the one of the source (src/llvm-project), linked in statically
(link-shared = false) with the X86 and AArch64 back ends and no plugin,
lean: no tool but llvm-config and no shared object (lean.py); zlib, zstd
and libxml2 are left out, as the NONOS sysroot has none. std is
built with compiler-builtins-mem, as the NONOS user target has no C library
to give memcpy; rustix in cargo takes its libc back end, so its calls reach
the kernel through the C library alone."""

import tomllib

from . import lean, pins

ABSENT = ("LLVM_ENABLE_ZLIB", "LLVM_ENABLE_ZSTD", "LLVM_ENABLE_LIBXML2", "LLVM_ENABLE_CURL",
          "LLVM_ENABLE_LIBPFM", "LLVM_ENABLE_BACKTRACES")


def q(s):
    """`s` as a TOML basic string."""
    return '"' + str(s).replace("\\", "\\\\").replace('"', '\\"') + '"'


def text(musl, cxx, ar, ranlib, jobs, stage0, tools):
    """bootstrap.toml for the NONOS C library out directory `musl`, the
    libc++ out directory `cxx`, the absolute llvm-ar and llvm-ranlib, at
    most `jobs` jobs, and the sysroot `stage0` of the pinned nightly, the
    same commit as the source: the stage 0 compiler and its rustfmt, so
    nothing is fetched (local-rebuild; with no rustfmt named the bootstrap
    downloads one, and a Nix build has no network). `tools` are the LLVM
    tool directories of the source (lean.tools), each but llvm-config off."""
    cc, cxxc, link = f"{musl}/nonos-cc", f"{cxx}/nonos-c++", f"{cxx}/nonos-c++"
    host = [
        f"[target.{pins.HOST}]", f"cc = {q(cc)}", f"cxx = {q(cxxc)}", f"ar = {q(ar)}",
        f"ranlib = {q(ranlib)}", f"linker = {q(link)}", f"musl-root = {q(musl + '/sysroot')}",
        "crt-static = true", 'llvm-libunwind = "system"', "sanitizers = false", "profiler = false",
        # nonos-c++ links the start files of the NONOS C library, so rustc must
        # not add its own musl ones; this list replaces rust.rustflags here.
        'rustflags = ["--cfg", "rustix_use_libc", "-Clink-self-contained=no"]', "",
        f"[target.{pins.TARGET}]", f"cc = {q(cc)}", f"ar = {q(ar)}", f"ranlib = {q(ranlib)}",
        "sanitizers = false", "profiler = false",
    ]
    lines = [
        "# Written by python3 -m nonos_rustc bootstrap (tools/nonos_rustc/bootstrap.py).",
        f"change-id = {pins.CHANGE_ID}", "",
        "[build]", f"build = {q(pins.BUILD)}", f"rustc = {q(stage0 + '/bin/rustc')}",
        f"cargo = {q(stage0 + '/bin/cargo')}", f"rustfmt = {q(stage0 + '/bin/rustfmt')}",
        "local-rebuild = true", f"host = [{q(pins.HOST)}]",
        f"target = [{q(pins.HOST)}, {q(pins.TARGET)}]", 'tools = ["cargo"]', "extended = true",
        "docs = false", "compiler-docs = false", "vendor = true", "locked-deps = true",
        "submodules = false", "sanitizers = false", "profiler = false",
        "optimized-compiler-builtins = false", "cargo-native-static = true", f"jobs = {int(jobs)}",
        "low-priority = true", "",
        "[llvm]", "download-ci-llvm = false", "link-shared = false", "static-libstdcpp = false",
        "use-libcxx = true", 'targets = "X86;AArch64"', 'experimental-targets = ""',
        "plugins = false", "libzstd = false", "ninja = true", "",
        "[llvm.build-config]", *(f'{k} = "OFF"' for k in (*ABSENT, *lean.keys(tools))), "",
        "[rust]", 'channel = "nightly"', "lld = true", 'codegen-backends = ["llvm"]',
        "rpath = false", "jemalloc = false", "llvm-tools = false", "debuginfo-level = 0",
        "deny-warnings = false", "remap-debuginfo = true",
        'rustflags = ["--cfg", "rustix_use_libc"]',
        'std-features = ["panic-unwind", "compiler-builtins-mem"]', "",
        *host,
    ]
    return "\n".join(lines) + "\n"


def keys(doc, prefix=""):
    """Every dotted key of the parsed TOML `doc`, tables of targets named
    target.* and the free map llvm.build-config not descended into."""
    out = []
    for k, v in doc.items():
        name = "target.*" if prefix == "target." else prefix + k
        if isinstance(v, dict) and name not in ("llvm.build-config",):
            out += keys(v, name + ".")
        else:
            out.append(name)
    return out


def unknown(config, example):
    """The keys of `config` that bootstrap.example.toml (`example`, the text
    of the source tree) does not document, each as section.key."""
    known = set()
    section = ""
    for line in example.splitlines():
        raw = line.strip()
        head = raw[1:] if raw.startswith("#[") else raw
        if head.startswith("[") and head.endswith("]") and " " not in head:
            section = "target.*" if head.startswith("[target.") else head.strip("[]")
            continue
        s = raw.lstrip("#").strip()
        head = s.split("=", 1)[0].strip()
        if "=" in s and head and " " not in head:
            known.add(head if "." in head or not section else f"{section}.{head}")
    return [k for k in keys(tomllib.loads(config)) if k not in known]
