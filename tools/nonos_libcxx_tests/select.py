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
"""Which tests run, and why each other one does not."""

from hashlib import sha256
import re
from pathlib import Path

from .lit_expr import Error, evaluate

STD = ("03", "11", "14", "17", "20", "23")
# One feature set for NONOS and the Linux baseline: C++23, libc++ 21 built
# with every part on (userland/nonos_libcxx/build.sh), clang 21, musl. No
# locale beyond C and POSIX, no long tests, no symlinks asked of the file
# system, no hardening mode. Clang takes -fconstexpr-steps; -fconstexpr-ops-limit
# is that of GCC, so has-fconstexpr-ops-limit is not a feature here.
FEATURES = frozenset(
    ["c++23", "stdlib=libc++", "stdlib=llvm-libc++", "clang", "clang-21", "clang-21.1",
     "clang-21.1.8", "has-unix-headers", "has-fconstexpr-steps",
     "libcpp-hardening-mode=none", "target=x86_64-unknown-linux-musl"]
    + [f"std-at-least-c++{v}" for v in STD])
DIRECTIVE = re.compile(r"^//\s*(UNSUPPORTED|XFAIL|REQUIRES|ADDITIONAL_COMPILE_FLAGS(?:\(([^)]*)\))?"
                       r"|FILE_DEPENDENCIES|MODULE_DEPENDENCIES|RUN):(.*)$")
THREADS = re.compile(r"std::(?:j?thread|async)\b|pthread_create")


def directives(text):
    out = {}
    for line in text.splitlines():
        m = DIRECTIVE.match(line.strip())
        if m:
            kind = m.group(1).split("(")[0]
            out.setdefault(kind, []).append((m.group(2), m.group(3).strip()))
    return out


def decide(text, libcxx):
    """Return ("run", (module, flags)) or ("skip", reason).

    Raise Error for a module name the runner cannot build.
    """
    d = directives(text)
    if "RUN" in d:
        return "skip", "its own RUN lines"
    if "FILE_DEPENDENCIES" in d:
        return "skip", "reads files beside it"
    try:
        for kind, any_of in (("UNSUPPORTED", "unsupported"), ("XFAIL", "expected to fail")):
            for _, line in d.get(kind, []):
                hit = [e.strip() for e in line.split(",") if e.strip() and evaluate(e, FEATURES)]
                if hit:
                    return "skip", f"{any_of}: {hit[0]}"
        for _, line in d.get("REQUIRES", []):
            lack = [e.strip() for e in line.split(",") if e.strip() and not evaluate(e, FEATURES)]
            if lack:
                return "skip", f"requires {lack[0]}"
    except Error as e:
        return "skip", f"a directive not read: {e}"
    flags = []
    for cond, line in d.get("ADDITIONAL_COMPILE_FLAGS", []):
        if cond and cond not in FEATURES:
            continue
        line = line.replace("%{libcxx-dir}", str(libcxx))
        if "%" in line:
            return "skip", f"a flag substitution not served: {line}"
        flags += line.split()
    modules = {module for _, line in d.get("MODULE_DEPENDENCIES", []) for module in line.split()}
    unknown = modules - {"std", "std.compat"}
    if unknown:
        raise Error(f"unknown C++ module dependencies: {' '.join(sorted(unknown))}")
    module = max(modules, default="none")
    return "run", (module, flags)


def choose(libcxx):
    """Return [(name, id, threads, module, flags)] and [(name, why)] from
    the tree `libcxx` (libcxx/), each list in path order."""
    libcxx = Path(libcxx)
    run, skip = [], []
    used = set()
    for src in sorted((libcxx / "test/std").rglob("*.pass.cpp")):
        if src.name.endswith(".compile.pass.cpp"):
            continue
        name = src.relative_to(libcxx / "test").as_posix()[: -len(".pass.cpp")]
        text = src.read_text(errors="replace")
        try:
            verdict, what = decide(text, libcxx)
        except Error as e:
            raise Error(f"{name}: {e}") from e
        if verdict == "skip":
            skip.append((name, what))
            continue
        # Operator paths can share a readable prefix. The full path also
        # names the object file, so keep the symbol bounded and distinct.
        prefix = re.sub(r"[^A-Za-z0-9]", "_", name).lower()[:48]
        ident = f"t_{prefix}_{sha256(name.encode()).hexdigest()}"
        if ident in used:
            raise Error(f"{name}: duplicate test identifier {ident}")
        used.add(ident)
        module, flags = what
        run.append((name, ident, 1 if THREADS.search(text) else 0, module, flags))
    return run, skip
