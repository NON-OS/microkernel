# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
#
# The reading half of scripts/assumptions_extraction.py (F-12): the axiom
# lines of a verification/extraction/lean build log, the kernel area and the
# architecture tier of each module, what each theorem states, and the names
# each source file prints, compared with the names a table lists.
import re
from pathlib import Path

from assumptions_extraction_rests import rests

ROOT = Path(__file__).resolve().parents[2] / "verification" / "extraction"
LEAN = ROOT / "lean"
STD = {"propext", "Classical.choice", "Quot.sound"}
LINE = re.compile(r"(?:info: )?(\S+\.lean):\d+:\d+: '([^']+)' (?:depends on axioms: \[([^\]]*)\]|does not depend on any axioms)")


def parse(log):
    flat = re.sub(r",\s*\n\s*", ", ", log)
    out = {}
    for f, name, ax in LINE.findall(flat):
        axioms = [a.strip() for a in ax.split(",") if a.strip()]
        out[name] = (f, axioms)
    return out


def area(f):
    """The kernel area a module belongs to: the first word of its name after
    an architecture or Mod prefix (Memory, Crypto, Acpi, ...)."""
    stem = f.split("/")[1] if f.startswith("NonosExtraction/") and "/" in f[16:] else Path(f).stem
    words = re.findall(r"[A-Z][a-z0-9]*", stem)
    skip = {"Mod", "Arch", "X8664", "Aarch64", "X"}
    for w in words:
        if w not in skip:
            return w
    return stem


def kind(a):
    if a in STD:
        return "std"
    if "bv_decide" in a:
        return "bv_decide"
    return "external"


def build(log):
    rows = []
    for name, (f, axioms) in sorted(parse(log).items()):
        rows.append({
            "theorem": name,
            "file": f,
            "area": area(f),
            "tier": "extracted" if rests(LEAN, f) else "supporting",
            "axioms": axioms,
            "externals": sorted(a for a in axioms if kind(a) == "external"),
            "bv_decide": sorted(a for a in axioms if kind(a) == "bv_decide"),
        })
    return rows


def arch(f):
    """The tier of a module: the architecture it is for, or portable."""
    stem = f.split("/")[1] if "/" in f else f
    if "X8664" in stem:
        return "x86_64"
    if "Aarch64" in stem:
        return "aarch64"
    if stem.startswith("Rv") or "Riscv" in stem:
        return "riscv"
    return "portable"


def states(name):
    """What a theorem states: a wrapper equals its method, a call never
    fails, or a property of the code."""
    if name.endswith("_wrapper_is_its_method"):
        return "a wrapper is its method"
    if name.endswith("never_fails"):
        return "a call never fails"
    return "a property of the code"


def sources():
    """The names each source file prints, by its path relative to LEAN."""
    out = {}
    for p in sorted(LEAN.rglob("*.lean")):
        if ".lake" in p.parts:
            continue
        names = re.findall(r"^#print axioms (\S+)", p.read_text(), re.M)
        if names:
            out[str(p.relative_to(LEAN))] = names
    return out


def same_names(rows, printed):
    """Each file lists exactly the theorems it prints: a printed name, as
    written under its namespace, is the end of the full name the build
    reports."""
    listed = {}
    for r in rows:
        listed.setdefault(r["file"], []).append(r["theorem"])
    bad = []
    for f in sorted(set(listed) | set(printed)):
        full, short = sorted(listed.get(f, [])), list(dict.fromkeys(printed.get(f, [])))
        free = list(full)
        for n in short:
            hit = [x for x in free if x == n or x.endswith("." + n)]
            if not hit:
                bad.append(f"{f}: {n} not listed")
                continue
            free.remove(min(hit, key=len))
        bad += [f"{f}: {x} gone" for x in free]
    return bad


def counts(rows):
    return (len(rows), sum(1 for r in rows if r["externals"]), sum(1 for r in rows if r["bv_decide"]))
