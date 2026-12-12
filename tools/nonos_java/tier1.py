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
"""The jtreg tier 1 tests of the pinned release that one VM can run: the
list userland/nonos_java/test/jtreg-tier1.txt holds for the booted run.

jtreg starts a new VM for each test or a pool of agent VMs, and NONOS has no
execve, so on NONOS a runner loads each test class in the one VM it runs in
and calls its main. A test is kept when it is in a tier 1 directory of
test/jdk/TEST.groups (DIRS), every @run of it is `main` (no othervm, shell,
junit, testng or driver mode) and names a class of the unnamed module (a
class such as java.base/java.lang.T is patched into a system module, which
only a new VM started with --patch-module can load), and it names no
@library, @build, @compile, @modules, @requires or preview, no native code
and no child process. Each kept test gives one line:

    run PATH CLASS [ARG...]

once for each @run, in the order of the file. Tests come sorted by path.
The VM on NONOS is Zero, with neither C1 nor C2: a test that names them
(SERVER_VM: a compiler flag, a @requires on vm.compiler2.enabled,
vm.compMode or vm.flavor, the WhiteBox API) is left out whatever else it
says. The list ends with their paths as comments, a + on each that no
other rule leaves out.

    python3 -m nonos_java.tier1 [--cache DIR] > userland/nonos_java/test/jtreg-tier1.txt
"""

import argparse
import os
import re
import sys
import tarfile

from nonos_rust_musl.tree import fetch

from . import pins

# The tier 1 directories of test/jdk (tier1_part1 to tier1_part3) whose
# tests run on java.base alone.
DIRS = ("java/lang/", "java/util/", "java/math/", "java/nio/Buffer/")
LEFT_OUT = ("java/lang/management/", "java/lang/instrument/")
REFUSED = re.compile(r"@library|@requires|@modules|@enablePreview|@build|@compile|loadLibrary|ProcessBuilder|ProcessTools"
                     r"|Runtime\.getRuntime\(\)\.exec|ProcessHandle|/native\b")
SERVER_VM = re.compile(r"vm\.compiler[12]\.enabled|vm\.flavor|vm\.compMode|vm\.jvmci|vm\.graal|-Xcomp\b"
                       r"|TieredCompilation|TieredStopAtLevel|CompileThreshold|CompileCommand|WhiteBox")
RUN = re.compile(r"^\s*\*?\s*@run\s+(\S+)(.*)$", re.MULTILINE)


def runs(text, server=True):
    """The `run` lines of one test file, or None when it is not kept; with
    `server` false, by every rule but SERVER_VM."""
    if "@test" not in text or REFUSED.search(text) or (server and SERVER_VM.search(text)):
        return None
    found = RUN.findall(text)
    if not found or any(mode != "main" for mode, _ in found):
        return None
    out = []
    for _, rest in found:
        words = rest.split()
        if not words or words[0].startswith("-") or "/" in words[0]:
            return None
        out.append(words)
    return out


def scan(tarball, name):
    """(runs, server, alone): the `run PATH CLASS ARG...` lines of every
    kept test of `tarball` (sorted by path, the runs of one test in the
    order of its file), the sorted paths of the tests of DIRS that name the
    compilers (SERVER_VM), and those that SERVER_VM alone leaves out."""
    root = f"{name}/test/jdk/"
    kept, server, alone = [], [], []
    with tarfile.open(tarball) as t:
        for m in t:
            if not (m.isfile() and m.name.startswith(root) and m.name.endswith(".java")):
                continue
            path = m.name[len(root):]
            if not path.startswith(DIRS) or path.startswith(LEFT_OUT):
                continue
            with t.extractfile(m) as f:
                text = f.read().decode("utf-8", "replace")
            if "@test" in text and SERVER_VM.search(text):
                server.append(path)
                if runs(text, server=False):
                    alone.append(path)
            found = runs(text)
            if found:
                kept.append((path, found))
    kept.sort(key=lambda test: test[0])
    return [" ".join(["run", path, *words]) for path, found in kept for words in found], sorted(server), sorted(alone)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_java.tier1", description=__doc__.split("\n\n")[0])
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE", "target/src-cache"))
    a = ap.parse_args(argv)
    os.makedirs(a.cache, exist_ok=True)
    tarball = fetch(a.cache, pins.SRC_TARBALL, pins.SRC_URL, pins.SRC_SHA256)
    lines, server, alone = scan(tarball, pins.SRC_NAME)
    print(f"# jtreg tier 1 of {pins.SRC_NAME} that one VM can run: python3 -m nonos_java.tier1")
    print(f"# {len(lines)} runs. Format and rules: tools/nonos_java/tier1.py")
    for line in lines:
        print(line)
    print(f"# {len(server)} tests name the compilers (SERVER_VM), and Zero has neither C1 nor C2;"
          f" {len(alone)} of them are left out by that rule alone (+), the rest by another rule too:")
    for path in server:
        print(f"#   {path}{' +' if path in alone else ''}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
