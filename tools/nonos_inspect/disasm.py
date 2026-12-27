# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The instructions of a file, as the llvm-objdump of the pinned toolchain
prints them in Intel syntax. That tool is found where rustup keeps the
toolchain rust-toolchain.toml names (its llvm-tools component), or at
NONOS_OBJDUMP; where it is not, the reason is said in words."""

import os
import re
import shutil
import subprocess
from dataclasses import dataclass
from pathlib import Path

LINE = re.compile(r"^\s*([0-9a-f]+):\s+((?:[0-9a-f]{2}[ \t])+)\s*(\S+)(?:\s+(.*?))?\s*$")
TARGET = re.compile(r"^(?:0x)?([0-9a-f]+)(?:\s+<[^>]*>)?$")
BRANCHES = ("call", "jmp") + tuple("j" + c for c in ("a", "ae", "b", "be", "c", "e", "g", "ge", "l", "le", "na", "nae", "nb", "nbe",
                                                       "nc", "ne", "ng", "nge", "nl", "nle", "no", "np", "ns", "nz", "o", "p", "pe",
                                                       "po", "s", "z", "rcxz", "ecxz"))


class Missing(RuntimeError):
    """No disassembler: the words say which and where it was looked for."""


@dataclass(frozen=True)
class Insn:
    addr: int
    raw: bytes
    mnemonic: str
    operands: str = ""
    target: int = None      # of a direct call or jump

    @property
    def size(self):
        return len(self.raw)

    @property
    def branch(self):
        return self.mnemonic in BRANCHES or self.mnemonic == "ret" or self.mnemonic.startswith("ret")

    @property
    def ends(self):
        """Whether control does not fall through to the next instruction."""
        return self.mnemonic in ("jmp", "ud2", "hlt", "int3") or self.mnemonic.startswith("ret")


def channel(root):
    """The toolchain rust-toolchain.toml pins, or ""."""
    try:
        text = (Path(root) / "rust-toolchain.toml").read_text(encoding="utf-8")
    except OSError:
        return ""
    m = re.search(r'^channel\s*=\s*"([^"]+)"', text, re.M)
    return m.group(1) if m else ""


def find(root, env=None):
    """The path of llvm-objdump to use, or Missing."""
    env = os.environ if env is None else env
    if env.get("NONOS_OBJDUMP"):
        if shutil.which(env["NONOS_OBJDUMP"]) or os.access(env["NONOS_OBJDUMP"], os.X_OK):
            return env["NONOS_OBJDUMP"]
        raise Missing(f"NONOS_OBJDUMP names {env['NONOS_OBJDUMP']}, which does not run")
    pinned = channel(root)
    if not pinned:
        raise Missing("rust-toolchain.toml names no toolchain, so there is no pinned llvm-objdump")
    home = Path(env.get("RUSTUP_HOME") or Path(env.get("HOME", "~")).expanduser() / ".rustup")
    tried = []
    for tool in sorted((home / "toolchains").glob(pinned + "-*")):
        for found in sorted(tool.glob("lib/rustlib/*/bin/llvm-objdump")):
            if os.access(found, os.X_OK):
                return str(found)
        tried.append(str(tool))
    where = ", ".join(tried) or str(home / "toolchains" / (pinned + "-*"))
    raise Missing(f"llvm-objdump of {pinned} is not installed (looked in {where}); rustup component add llvm-tools-preview "
                  f"--toolchain {pinned} installs it")


def parse(text):
    """[Insn] of the text llvm-objdump -d -M intel prints."""
    out = []
    for line in text.splitlines():
        m = LINE.match(line)
        if not m:
            continue
        addr, raw, mnemonic, operands = int(m.group(1), 16), bytes.fromhex(m.group(2)), m.group(3), m.group(4) or ""
        target = None
        if mnemonic in BRANCHES:
            t = TARGET.match(operands)
            target = int(t.group(1), 16) if t else None
        out.append(Insn(addr, raw, mnemonic, operands, target))
    return out


def run(path, root, env=None):
    """[Insn] of the sections of code of the file at `path`."""
    tool = find(root, env)
    got = subprocess.run([tool, "-d", "-M", "intel", str(path)], capture_output=True, text=True, check=False)
    if got.returncode != 0:
        raise RuntimeError(f"{tool} could not read {path}: {got.stderr.strip()[:200]}")
    return parse(got.stdout)
