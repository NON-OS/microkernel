# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# One entry per headline theorem (F-12, M8), from the theorem list, the
# axiom profile and the Lean sources read by scripts/assumptions_read.py.
# Refuses a profile whose theorem count differs from the list.
import re
import sys
from pathlib import Path

from assumptions_read import code_of, diff_of, header, lean_texts, profile_axioms, prop_defs, signature, tier


def locate(full, texts):
    """The file that declares a theorem, and its name inside its namespace.
    A name may be dotted inside its namespace (Unwinding.locality in
    Nonos.NonInterference), so every split is tried, longest namespace first."""
    parts = full.split(".")
    for k in range(len(parts) - 1, 0, -1):
        ns, short = ".".join(parts[:k]), ".".join(parts[k:])
        for f, t in texts.items():
            if re.search(r"^namespace " + re.escape(ns) + r"$", t, re.M) and signature(t, short) is not None:
                return f, short
    return "", ""


def build(profile, axioms_file, root, src):
    texts = lean_texts(root, src)
    props = prop_defs(texts.values())
    axioms = profile_axioms(profile)
    names = [n for f in axioms_file for n in re.findall(r"^#print axioms (\S+)", Path(f).read_text(), re.M)]
    if len(names) != len(axioms):
        sys.exit(f"assumptions: {len(names)} theorems listed, {len(axioms)} in the profile")
    entries = []
    for full in names:
        f, short = locate(full, texts)
        sig = signature(texts[f], short) if f else ""
        hyps = sorted(n for n in props if re.search(r"\b" + re.escape(n) + r"\b", sig or ""))
        entries.append({
            "theorem": full,
            "file": f,
            "tier": tier(header(texts[f]) if f else ""),
            "code": sorted(code_of(f, texts, src)),
            "differential": diff_of(f),
            "hypotheses": hyps,
            "axioms": axioms.get(full, None),
        })
    return entries
