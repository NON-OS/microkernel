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
"""The python bundle: the static interpreter of userland/nonos_cpython and
its standard library as files (adr/0024, format, "What goes in"), not the
zip the store carries. Each module keeps its source, and its unchecked
hash-based bytecode moves from beside it in the zip to __pycache__ under
the tag of the build, where the file loader takes it as is, so nothing is
compiled at start and nothing is written into the read-only tree. getpath
takes the prefix from PYTHONHOME=/toolchains/python, which a start gives:
the interpreter cannot name its own bundle path.

Left out: the test suite and its runner, the .pth of the suite and of pip,
and the wheels of the packages drive, which the bundle does not carry."""

import os
import re
import zipfile

from . import rules

NAME = "python"
ZIP = re.compile(r"python3(\d+)\.zip")
# Beside the library under lib/python3.X: what the build was (PEP 739),
# and the directory getpath takes for exec_prefix.
KEPT = ("build-details.json", "lib-dynload/README")


def zip_of(src):
    """(the zip, "3XY") of the standard library under `src`/lib."""
    found = sorted(n for n in os.listdir(os.path.join(src, "lib")) if ZIP.fullmatch(n))
    if len(found) != 1:
        raise rules.Refused(f"{src}/lib: {len(found)} standard library zips, not one")
    return os.path.join(src, "lib", found[0]), "3" + ZIP.fullmatch(found[0]).group(1)


def laid(tree):
    """"3XY" of the one lib/python3.X directory of a laid tree."""
    found = [n[len("python3."):] for n in os.listdir(os.path.join(tree, "lib"))
             if n.startswith("python3.") and n[len("python3."):].isdigit()]
    if len(found) != 1:
        raise rules.Refused(f"{tree}/lib: {len(found)} python3.X directories, not one")
    return "3" + found[0]


def needs(xy):
    lib = f"lib/python3.{xy[1:]}"
    return ("bin/cpython", f"{lib}/os.py", f"{lib}/encodings/__init__.py",
            f"{lib}/__pycache__/os.cpython-{xy}.pyc", f"{lib}/lib-dynload/README")


def placed(name, xy):
    """Where the zip member `name` goes under lib/python3.X, or Refused for a
    member no tree holds safely."""
    parts = name.split("/")
    if name.startswith("/") or any(p in ("", ".", "..") for p in parts):
        raise rules.Refused(f"{name!r}: a member outside the library")
    if parts[-1].endswith(".pyc"):
        parts[-1:] = ["__pycache__", f"{parts[-1][:-4]}.cpython-{xy}.pyc"]
    return f"lib/python3.{xy[1:]}/" + "/".join(parts)


def lay(src, out):
    """The interpreter and library of `src` (OUT of build.sh) under `out`."""
    zpath, xy = zip_of(src)
    lib = f"lib/python3.{xy[1:]}"
    for rel in ("bin/cpython",) + tuple(f"{lib}/{k}" for k in KEPT):
        if not os.path.isfile(os.path.join(src, rel)):
            raise rules.Refused(f"{src}: no {rel}")
    rules.fresh(out)
    rules.put(src, out, "bin/cpython")
    for k in KEPT:
        rules.put(src, out, f"{lib}/{k}")
    with zipfile.ZipFile(zpath) as z:
        for info in z.infolist():
            if info.is_dir():
                continue
            to = os.path.join(out, placed(info.filename, xy))
            if os.path.lexists(to):
                raise rules.Refused(f"{info.filename}: placed twice")
            os.makedirs(os.path.dirname(to), exist_ok=True)
            with z.open(info) as f, open(to, "wb") as w:
                w.write(f.read())
            os.chmod(to, 0o644)
    rules.check(NAME, out, needs(xy))
