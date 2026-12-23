# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The four sources the reference is generated from, read as data.

  abi/syscalls.toml                       number, gate, arguments, return
  src/syscall/abi/registry/*.rs           the name and family of each tag
  abi/caps.toml                           the capability bits
  tools/nix/capsules.json                 every capsule the image can carry
  userland/capsule_terminal/src/command/builtin/help_usage/*.rs
                                          the Terminal built-in commands
"""
import glob
import json
import os
import re
import tomllib

ENTRY = re.compile(r'\b[er]\(b"([A-Z0-9]{4})",\s*SyscallNumber::\w+,\s*"(\w+)"\)')
# The help text is a byte string, or a str turned to bytes where it holds a Ø.
ROW = re.compile(r'\(\s*b"((?:[^"\\]|\\.)*)",\s*b"((?:[^"\\]|\\.)*)",\s*b?"((?:[^"\\]|\\.)*)"'
                 r'(?:\.as_bytes\(\))?,?\s*\)', re.S)
GROUP = re.compile(r"pub\(crate\) const (\w+): &\[")
USAGE = re.compile(r"USAGE: &\[Group\] = &\[([^\]]*)\]")
HELP = "userland/capsule_terminal/src/command/builtin/help_usage"


def read(root, rel):
    with open(os.path.join(root, rel), encoding="utf-8") as f:
        return f.read()


def syscalls(root):
    """Every call in tag order: tag, number, name, family file, gate, args, return."""
    with open(os.path.join(root, "abi/syscalls.toml"), "rb") as f:
        abi = tomllib.load(f)
    names = {}
    for path in sorted(glob.glob(os.path.join(root, "src/syscall/abi/registry/*.rs"))):
        rel = os.path.relpath(path, root)
        for tag, name in ENTRY.findall(read(root, rel)):
            names[tag] = (name, rel)
    out = []
    for tag, desc in sorted(abi["desc"].items()):
        if tag not in names:
            raise SystemExit(f"doc_ref: {tag} is in abi/syscalls.toml but in no registry file")
        name, rel = names[tag]
        gate = ("all of", desc["caps"]) if "caps" in desc else ("any of", desc["caps_any"])
        out.append({"tag": tag, "nr": desc["nr"], "name": name, "file": rel, "gate": gate,
                    "args": desc.get("args", []), "ret": desc.get("ret", {}).get("type", "")})
    missing = sorted(set(names) - set(abi["desc"]))
    if missing:
        raise SystemExit(f"doc_ref: in a registry file but not in abi/syscalls.toml: {missing}")
    return out


def cap_bits(root):
    """The capability bits in bit order: (name, mask)."""
    with open(os.path.join(root, "abi/caps.toml"), "rb") as f:
        bits = tomllib.load(f)["bits"]
    return sorted(bits.items(), key=lambda kv: kv[1])


def cap_names(mask, bits):
    """The names of the bits set in a mask, lowest first."""
    return [name for name, bit in bits if mask & bit]


def capsules(root):
    """Every capsule in slug order."""
    return sorted(json.loads(read(root, "tools/nix/capsules.json")), key=lambda c: c["slug"])


def unescape(raw):
    return raw.replace('\\"', '"').replace("\\\\", "\\")


def shell_groups(root):
    """The built-in command groups in the order `help` shows them:
    (group, [(name, usage, what it does)])."""
    order = USAGE.search(read(root, f"{HELP}/table.rs")).group(1)
    wanted = [g.strip() for g in order.split(",") if g.strip()]
    found = {}
    for path in sorted(glob.glob(os.path.join(root, HELP, "*.rs"))):
        text = read(root, os.path.relpath(path, root))
        m = GROUP.search(text)
        if m:
            rows = [tuple(unescape(x) for x in r) for r in ROW.findall(text[m.end():])]
            found[m.group(1)] = (os.path.relpath(path, root), rows)
    return [(g, *found[g]) for g in wanted]
