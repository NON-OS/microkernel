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
"""Which DEPS entries the build of dart_precompiled_runtime reads, from the gn
files of the sdk tree: gn starts at .gn, takes its configuration and
toolchains from build/ and the runtime from runtime/ (gn gen with
--root-target=//runtime/bin:dart_precompiled_runtime loads no other
BUILD.gn of the top). Every path those files name, as a label "//a/b" or
as a path "../a/b" from the file, and every #include of the C++ of
runtime/, is a path the build may read. An entry is read when such a path
is inside it (the deepest entry holding it), or when it is inside such a
path and the sdk has a BUILD.gn there, as third_party/boringssl/src is
inside the //third_party/boringssl the runtime depends on. An include
directory such as //third_party, with no BUILD.gn, reads only what is
included. The scan takes no gn branch, so it reads more than one build
does: the condition of each entry in DEPS (deps.holds) leaves out those of
another host."""

import os
import posixpath
import re

SCOPE = ("runtime", "build")
TOP_FILES = (".gn",)
# The gn variables of a path, as the build machine sets them.
HOST_VARS = {"host_os": "linux", "host_cpu": "x64", "_toolchain_cpu": "x64", "current_os": "linux",
             "current_cpu": "x64", "target_os": "linux", "target_cpu": "x64"}
LABEL = re.compile(r'"//([^"]*)"?')
RELATIVE = re.compile(r'"((?:\.\./)+[^"]*)"')
INCLUDE = re.compile(r'^\s*#\s*include\s+"([^"]+)"', re.M)
SOURCES = (".cc", ".h", ".c", ".S")
VAR = re.compile(r"\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?")


def walk(tree, tops, ends):
    found = []
    for top in tops:
        for d, subdirs, files in os.walk(os.path.join(tree, top)):
            subdirs.sort()
            found += sorted(os.path.relpath(os.path.join(d, f), tree) for f in files if f.endswith(ends))
    return found


def text(tree, rel):
    with open(os.path.join(tree, rel), encoding="utf-8", errors="replace") as f:
        return f.read()


def cut(path):
    """PATH with the host variables put in, cut at the first other variable,
    a label name (":x") or a trailing slash."""
    path = VAR.sub(lambda m: HOST_VARS.get(m.group(1), "\0"), path)
    path = path.split("\0")[0].split(":")[0]
    return posixpath.normpath(path).rstrip("/") if path.strip("/") else ""


def named(tree):
    """{path: [gn files naming it]} for every path the scope names."""
    out = {}
    gn = [f for f in TOP_FILES if os.path.isfile(os.path.join(tree, f))] + walk(tree, SCOPE, (".gn", ".gni"))
    for rel in gn + walk(tree, ("runtime",), SOURCES):
        body, base = text(tree, rel), posixpath.dirname(rel.replace(os.sep, "/"))
        if rel.endswith(SOURCES):
            paths = [cut(posixpath.join(base, p) if p.startswith("../") else p) for p in INCLUDE.findall(body)]
        else:
            paths = [cut(p) for p in LABEL.findall(body)]
            paths += [cut(posixpath.join(base, p)) for p in RELATIVE.findall(body)]
        for p in paths:
            if p and p != "." and not p.startswith(".."):
                out.setdefault(p, []).append(rel)
    return out


def within(path, top):
    return path == top or path.startswith(top + "/")


def read_entries(tree, entries, paths):
    """{entry path: [the paths that reach it]} of ENTRIES the PATHS reach."""
    out = {}
    tops = sorted((e["path"] for e in entries), key=len, reverse=True)
    for p in paths:
        holder = next((t for t in tops if within(p, t)), None)
        reached = [holder] if holder else []
        if os.path.isfile(os.path.join(tree, p, "BUILD.gn")):
            reached += [t for t in tops if t != p and within(t, p)]
        for t in reached:
            out.setdefault(t, []).append(p)
    return {t: sorted(set(v)) for t, v in out.items()}
