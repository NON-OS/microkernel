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
"""The Node.js core tests of test/parallel in the pinned release that node
built for NONOS can run: the list userland/nonos_node/test/node-parallel.txt
holds for the booted run.

The upstream runner starts a new node for each test, and NONOS has no fork,
so on NONOS one node runs each test in a Worker of its own
(userland/nonos_node/test/run-parallel.js). A test file directly under
test/parallel (.js, .mjs or .cjs) is kept when its text names none of
REFUSED: no child process, no network beyond loopback IPv4 (no DNS, IPv6,
multicast, interface list or AF_UNIX path), no inspector, nothing of the
compilers or WebAssembly that the jitless V8 leaves out, no Intl (built
--without-intl), and nothing a Worker refuses (process.chdir, setting
umask or ids, signal handlers, a test that skips itself in a Worker). Every
option of its `// Flags:` line must be one a Worker takes (WORKER_FLAGS).
Each kept test gives one line, PATH and its flags, sorted by path:

    test/parallel/test-NAME.js [FLAG...]

    python3 -m nonos_node.parallel [--cache DIR] > userland/nonos_node/test/node-parallel.txt
"""

import argparse
import os
import re
import sys
import tarfile

from nonos_rust_musl.tree import fetch

from . import pins

DIR = "test/parallel/"
SUFFIXES = (".js", ".mjs", ".cjs")
REFUSED = {
    "child process": r"child_process|\bspawn|\bfork\(|\bexec(File|Sync)?\(|process\.execPath|\bcluster\b",
    "network": r"node:dns|['\"]dns['\"]|IPv6|::1|udp6|Membership|setMulticast|setBroadcast"
               r"|networkInterfaces|common\.PIPE|hasMultiLocalhost",
    "inspector": r"inspector|--inspect",
    "compiler": r"%[A-Z][A-Za-z]+\(|natives-syntax|WebAssembly|wasm|turbofan|maglev|sparkplug|jitless",
    "intl": r"\bIntl\b|hasIntl|toLocale|\bicu\b",
    "worker": r"skipIfWorker|process\.chdir|process\.umask\(\s*[^)\s]|process\.(set|init)(e?[ug]id|groups)"
              r"|process\.(on|once)\(\s*['\"]SIG|process\.(kill|abort)\(",
}
REFUSED_RE = re.compile("|".join(f"(?:{p})" for p in REFUSED.values()))
# Options of `// Flags:` a Worker takes in execArgv: options of one
# environment, never of V8 or of the process.
WORKER_FLAGS = ("--expose-internals", "--no-warnings", "--pending-deprecation", "--no-deprecation",
                "--throw-deprecation", "--trace-warnings", "--unhandled-rejections",
                "--experimental-vm-modules")
FLAGS = re.compile(r"^//\s*Flags:(.*)$", re.MULTILINE)


def flags(text):
    """The options of the `// Flags:` lines of a test, in order."""
    return [word for line in FLAGS.findall(text) for word in line.split()]


def kept(text):
    """The flags of a test node on NONOS can run in a Worker, or None."""
    if REFUSED_RE.search(text):
        return None
    given = flags(text)
    if any(f.split("=")[0] not in WORKER_FLAGS for f in given):
        return None
    return given


def tests(tarball, name):
    """`PATH FLAG...` lines of every kept test of `tarball`, sorted by path."""
    root = f"{name}/"
    out = []
    with tarfile.open(tarball) as t:
        for m in t:
            path = m.name[len(root):]
            if not (m.isfile() and m.name.startswith(root) and path.startswith(DIR)):
                continue
            base = path[len(DIR):]
            if "/" in base or not base.startswith("test-") or not base.endswith(SUFFIXES):
                continue
            with t.extractfile(m) as f:
                given = kept(f.read().decode("utf-8", "replace"))
            if given is not None:
                out.append(" ".join([path, *given]))
    return sorted(out, key=lambda line: line.split()[0])


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_node.parallel", description=__doc__.split("\n\n")[0])
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE", "target/src-cache"))
    a = ap.parse_args(argv)
    os.makedirs(a.cache, exist_ok=True)
    src = pins.NODE
    lines = tests(fetch(a.cache, src.tarball, src.url, src.sha256), src.name)
    print(f"# test/parallel of {src.name} that one node runs in Workers: python3 -m nonos_node.parallel")
    print(f"# {len(lines)} tests. Format and rules: tools/nonos_node/parallel.py")
    for line in lines:
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
