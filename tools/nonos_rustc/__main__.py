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
"""The pinned inputs of userland/nonos_rustc and the checks it holds them to.

    python3 -m nonos_rustc src CACHE OUT             the checked Rust source, OUT/src
    python3 -m nonos_rustc crate CACHE OUT ROOT      ripgrep with its kept lock, OUT/src
    python3 -m nonos_rustc vendor CRATE TARBALL      its crates vendored, the tarball checked
                                                     (or TARBALL, made before, checked and unpacked)
    python3 -m nonos_rustc pin NAME                  the pin NAME of pins.py
    python3 -m nonos_rustc dep DEPS LIB NAME         the NAME rlib in DEPS that the rlib LIB names
    python3 -m nonos_rustc procmacro CRATE SPEC      refused when the build takes a proc-macro
    python3 -m nonos_rustc spec ROOT OUT             the NONOS user spec for RUST_TARGET_PATH
    python3 -m nonos_rustc bootstrap SRC MUSL CXX JOBS STAGE0   bootstrap.toml, checked against SRC
    python3 -m nonos_rustc merge OUT TARBALL...      the components of dist tarballs, merged in OUT
    python3 -m nonos_rustc start DIR LIB             crt1.o of LIB as the rcrt1.o of DIR (startfile.py)
    python3 -m nonos_rustc size ROOT [--tool NAME=FILE]... NAME=FILE...
                                                     as nonos_llvm size: each FILE against ELF_MAX,
                                                     a tool against the loader span and kernel file
size exits 3 when a program is over its bound, as nonos_llvm size does."""

import os
import shutil
import sys
from pathlib import Path

from nonos_llvm.__main__ import main as llvm_main
from nonos_rust_musl.tree import rust_components

from . import bootstrap, deps, lean, pins, procmacro, source, spec, startfile, vendor


def tool(name):
    """The absolute path of `name` on PATH; the LLVM build wants absolute
    archivers."""
    found = shutil.which(name)
    if not found:
        raise SystemExit(f"{name}: not on PATH")
    return os.path.abspath(found)


def main(argv=None):
    a = list(sys.argv[1:] if argv is None else argv)
    cmd, args = (a[0], a[1:]) if a else ("", [])
    if cmd == "src" and len(args) == 2:
        print(source.unpack(source.rustc_src(args[0]), args[1], pins.RUSTC_SRC_SHA256, source.kept))
    elif cmd == "crate" and len(args) == 3:
        print(source.crate(source.ripgrep(args[0]), args[1], args[2]))
    elif cmd == "vendor" and len(args) == 2:
        print(vendor.vendor(args[0], args[1]))
    elif cmd == "dep" and len(args) == 3:
        print(deps.pick(*args))
    elif cmd == "procmacro" and len(args) == 2:
        n = procmacro.refuse(procmacro.metadata(args[0], args[1]))
        print(f"{n} packages built, no proc-macro among them")
    elif cmd == "spec" and len(args) == 2:
        print(spec.target_path(args[0], args[1]))
    elif cmd == "bootstrap" and len(args) == 5:
        src, musl, cxx, jobs, stage0 = args
        text = bootstrap.text(musl, cxx, tool("llvm-ar"), tool("llvm-ranlib"), jobs, stage0,
                              lean.tools(src))
        off = bootstrap.unknown(text, (Path(src) / "bootstrap.example.toml").read_text())
        if off:
            raise SystemExit("keys bootstrap.example.toml does not document: " + ", ".join(off))
        sys.stdout.write(text)
    elif cmd == "pin" and len(args) == 1 and args[0].isupper() and hasattr(pins, args[0]):
        print(getattr(pins, args[0]))
    elif cmd == "merge" and len(args) > 1:
        for tarball in args[1:]:
            rust_components(tarball, args[0])
        print(args[0])
    elif cmd == "start" and len(args) == 2:
        print(startfile.place(args[0], args[1]))
    elif cmd == "size" and args:
        return llvm_main(["size", *args])
    else:
        sys.stderr.write(__doc__ + "\n")
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
