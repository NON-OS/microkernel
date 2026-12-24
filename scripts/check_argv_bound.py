#!/usr/bin/env python3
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
"""Hold every argv to one bound (src/process/core/argv_bound.rs), and the
environment of a start to the bounds of start_env.rs.

MkArgs gives nothing to a buffer shorter than the argv: a 256-byte read lost the
720 bytes of an install argv (I-C5). This check fails when:
  - ARGV_BYTES_MAX of the kernel and of nonos_libc differ, or the MAX_ARGV of
    MkToolRun passes it; a client blob, word or env bound or the crt1 slots
    differ from the kernel, or a client stops testing them (argv_mirrors.py);
  - anything under src/ writes the argv of a process but set_argv (argv.rs), or
    set_argv stops refusing an argv that does not fit;
  - capsule_linux heap.rs reads its args into anything but ARGV_BYTES_MAX;
  - an ENV_* bound (src/process/core/start_env.rs) or the HWCAP_WORDS room beside
    a start header (start_header.rs) and its mirror in nonos_shell or nonos_dev differ.
--self-test proves each rule bites on a decoy, laid over the file in memory.
"""

import re
import sys
from pathlib import Path

from argv_mirrors import MIRROR_DECOYS, mirror_faults

ROOT = Path(__file__).resolve().parent.parent
KERNEL = "src/process/core/argv_bound.rs"
LIBC = "userland/libc/src/process.rs"
TOOL = "src/syscall/microkernel/tool_run.rs"
SETTER = "src/process/core/argv.rs"
HEAP = "userland/capsule_linux/src/linux/heap.rs"
ENV_KERNEL = "src/process/core/start_env.rs"
ENV_SHELL = "userland/nonos_shell/src/start_env.rs"
HWCAP = ("src/process/core/start_header.rs", "userland/nonos_dev/src/start.rs", "HWCAP_WORDS")
ENV_NAMES = ("ENV_NAME_MAX", "ENV_VALUE_MAX", "ENV_VARS_MAX", "ENV_BYTES_MAX")
CONST = re.compile(r"(?:pub )?const (ARGV_BYTES_MAX|MAX_ARGV|ENV_\w+_MAX|HWCAP_WORDS): usize = ([^;]+);")
WRITE = re.compile(r"\.argv\.lock\(\)\s*=")


def value(text, name):
    found = [int(v) if v.isdigit() else v for n, v in CONST.findall(text) if n == name]
    return found[0] if len(found) == 1 else None


def faults(over=None) -> list:
    """What breaks a rule, reading the tree at ROOT with `over` (a map of
    repository paths to text) laid over it."""
    over = over or {}

    def text(rel):
        return over[rel] if rel in over else (ROOT / rel).read_text(errors="replace")

    out = []
    kernel = value(text(KERNEL), "ARGV_BYTES_MAX")
    libc = value(text(LIBC), "ARGV_BYTES_MAX")
    tool = value(text(TOOL), "MAX_ARGV")
    if kernel is None or kernel != libc:
        out.append(f"ARGV_BYTES_MAX: the kernel says {kernel}, nonos_libc {libc}")
    if tool is None or kernel is None or tool > kernel:
        out.append(f"MkToolRun's MAX_ARGV {tool} passes ARGV_BYTES_MAX {kernel}")
    for path in sorted((ROOT / "src").rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        if rel != SETTER and WRITE.search(text(rel)):
            out.append(f"{rel} writes a process's argv; use crate::process::set_argv")
    if "    if !fits(&words) {\n" not in text(SETTER):
        out.append(f"{SETTER}: set_argv no longer refuses an argv that does not fit")
    out += mirror_faults(text, kernel)
    if "[0u8; nonos_libc::ARGV_BYTES_MAX]" not in text(HEAP):
        out.append(f"{HEAP} reads its args into a buffer not ARGV_BYTES_MAX long")
    for kern, mirror, name in [(ENV_KERNEL, ENV_SHELL, n) for n in ENV_NAMES] + [HWCAP]:
        k, u = value(text(kern), name), value(text(mirror), name)
        if k is None or k != u:
            out.append(f"{name}: {kern} says {k}, {mirror} {u}")
    return out


DECOYS = MIRROR_DECOYS + [
    (LIBC, "pub const ARGV_BYTES_MAX: usize = 32768;", "pub const ARGV_BYTES_MAX: usize = 256;"),
    (TOOL, "const MAX_ARGV: usize = 4096;", "const MAX_ARGV: usize = 65536;"),
    ("src/kernel_core/process_spawn/capsule_spawn/runner/install/admit.rs",
     "argv_held(crate::process::set_argv(pid, argv.clone()))?;",
     "crate::process::with_process(pid, |pcb| *pcb.argv.lock() = argv.clone());"),
    (HEAP, "[0u8; nonos_libc::ARGV_BYTES_MAX]", "[0u8; 256]"),
    (SETTER, "    if !fits(&words) {", "    if false {"),
    (ENV_SHELL, "pub const ENV_VARS_MAX: usize = 256;", "pub const ENV_VARS_MAX: usize = 64;"),
    (ENV_KERNEL, "pub const ENV_BYTES_MAX: usize = 16384;", "pub const ENV_BYTES_MAX: usize = 2048;"),
    (HWCAP[1], '"hwcap2=".len() + 17;', '"hwcap2=".len() + 16;'),
]


def self_test() -> int:
    assert faults() == [], f"self-test: the tree as it is fails: {faults()}"
    for rel, old, new in DECOYS:
        text = (ROOT / rel).read_text(errors="replace")
        assert text.count(old) == 1, f"self-test: decoy {old!r} applies {text.count(old)} times"
        assert faults({rel: text.replace(old, new)}), f"self-test: decoy in {rel} passed"
    print(f"argv-bound: self-test bites on each of {len(DECOYS)} decoys")
    return 0


def main(argv) -> int:
    if "--self-test" in argv:
        return self_test()
    found = faults()
    for f in found:
        print(f"argv-bound: {f}", file=sys.stderr)
    print(f"argv-bound: {'FAIL' if found else 'ok'}, every argv is held to one bound")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
