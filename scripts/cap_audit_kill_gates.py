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
"""The reviewed sites of cap_audit_kill.py whose calls wait for MkCapCheck.

Each capsule here makes a call only after asking the kernel whether it holds
the bit the call needs; a release seal leaves the bit out of its manifest, so
without the question the call would end it. Each guard checks the question
still comes first, and a site whose guard fails is a finding again.
"""

import re
import tempfile
from pathlib import Path

STD_PROCESS = "toolchain/nonos-std/sys/process/nonos/"
VFS_PKG = "userland/capsule_vfs/src/pkg/"
TIDE = "userland/capsule_tide/src/"
TERMINAL_DEV = "userland/capsule_terminal/src/command/builtin/dev/"
ATTACK_TAIL = "userland/capsule_attack/src/stage_tail.rs"

REVIEWED = {
    "toolchain/nonos-std/sys/process/nonos/": (
        "*", "the backend of std::process, linked into every std capsule; spawn asks MkCapCheck "
             "for ProcessSpawn and returns PermissionDenied before request::send makes "
             "MkProcSpawn, so a capsule without the bit never makes the call"),
    VFS_PKG: (
        {"vfs"}, "the package drive is read through DriveSectors, made only in attach(), "
                 "after MkCapCheck says DrivePackages is held; without it /pkg stays empty"),
    TIDE: (
        {"tide"}, "the models drive is read through Kernel, handed to ModelDrive::find only "
                  "after MkCapCheck says DriveModels is held; without it the volume is read"),
    TERMINAL_DEV: (
        {"terminal"}, "nonos dev run spawns and nonos dev build signs only after MkCapCheck "
                      "says ProcessSpawn or LocalSign is held, and says which is missing"),
    ATTACK_TAIL: (
        {"attack"}, "the stage lane's tail is read with MkLogTail only after MkCapCheck says "
                    "AttestRead is held; without it the lane reads the tail from the serial log"),
}

STD_PROCESS = "toolchain/nonos-std/sys/process/nonos/"


def spawn_after_cap_check(root):
    """Whether the std process backend makes MkProcSpawn only in request.rs,
    whose `send` is called once, from `spawn`, after `holds_spawn()` has
    refused a caller without ProcessSpawn."""
    code = {f.name: f.read_text() for f in sorted((root / STD_PROCESS).glob("*.rs"))}
    traps = {n: c.count("trap(N_MK_PROC_SPAWN") for n, c in code.items()}
    sends = {n: len(re.findall(r"\bsend\(", c)) for n, c in code.items() if n != "request.rs"}
    spawn = code.get("spawn.rs", "")
    order = [spawn.find(m) for m in ("pub fn spawn(", "if !holds_spawn() {", "request::send(")]
    one_trap = {n: k for n, k in traps.items() if k} == {"request.rs": 1}
    one_send = {n: k for n, k in sends.items() if k} == {"spawn.rs": 1}
    return one_trap and one_send and -1 < order[0] < order[1] < order[2]



def asked_first(root, src, value, ask, window=12):
    """Whether every use of `value` in the files under `src` (an import aside)
    has `ask` in the `window` lines before it, and there is at least one."""
    seen = 0
    for f in sorted((root / src).rglob("*.rs")):
        lines = f.read_text().splitlines()
        for i, line in enumerate(lines):
            if line.lstrip().startswith(("use ", "pub use ")) or not re.search(value, line):
                continue
            seen += 1
            if not any(ask in earlier for earlier in lines[max(0, i - window):i]):
                return False
    return seen > 0


GUARDS = {
    STD_PROCESS: spawn_after_cap_check,
    VFS_PKG: lambda root: asked_first(
        root, VFS_PKG, r"\bDriveSectors\s*[.,)]", "mk_cap_check(nonos_libc::mk_getpid(), DRIVE_PACKAGES)"),
    TIDE: lambda root: asked_first(
        root, TIDE, r"\bfind\(Kernel\b", "mk_cap_check(mk_getpid(), DRIVE_MODELS)"),
    TERMINAL_DEV: lambda root: (
        asked_first(root, TERMINAL_DEV, r"\b(proc_spawn|release_spawn)\(", "if !holds_spawn()")
        and asked_first(root, TERMINAL_DEV, r"\bmk_local_sign(_len)?\(", "mk_cap_check(mk_getpid(), LOCAL_SIGN)")),
    ATTACK_TAIL: lambda root: asked_first(
        root, "userland/capsule_attack/src", r"\bmk_log_tail\(", "mk_cap_check(mk_getpid(), ATTEST_READ)"),
}


def self_test():
    """A call with the question before it holds; one without it, or no call
    at all, does not."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        f = root / "src/a.rs"
        f.parent.mkdir()
        f.write_text("use x::send;\nif !held() {\n    return;\n}\nsend(1);\n")
        if not asked_first(root, "src", r"\bsend\(", "!held()"):
            raise SystemExit("cap-audit-kill self-test: a call asked first was refused")
        f.write_text("use x::send;\nsend(1);\n")
        if asked_first(root, "src", r"\bsend\(", "!held()"):
            raise SystemExit("cap-audit-kill self-test: a call nobody asked before was let through")
        f.write_text("// nothing\n")
        if asked_first(root, "src", r"\bsend\(", "!held()"):
            raise SystemExit("cap-audit-kill self-test: a site with no call was let through")
