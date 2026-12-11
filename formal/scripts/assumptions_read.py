# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
#
# The reading half of scripts/assumptions.py (F-12, M8): the Lean files of
# formal/, the header and signature of each headline theorem, the code a file
# names, the differential test of its area and the axiom profile. build()
# returns one entry per theorem listed in Axioms.lean; it refuses a profile
# whose theorem count differs from the list.
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# The differential test of each modelled area, by the path prefix of the
# Lean files it runs: Formal/Thought/Kv covers Kv.lean, KvInv.lean, KvRun.lean
# and their child modules. Ed25519Verify has none.
DIFF = {
    "Formal/Crypto/MlDsa": "scripts/mldsa_diff.sh",
    "Formal/Thought/Grant": "scripts/grant_diff.sh",
    "Formal/Thought/Recall": "scripts/grant_diff.sh",
    "Formal/Thought/Kv": "scripts/kv_diff.sh",
    "Formal/Agent/Box": "scripts/box_diff.sh",
    "Formal/Receipt/Chain": "scripts/receipt_diff.sh",
}


def diff_of(f):
    return next((test for key, test in DIFF.items() if f.startswith(key)), "")


CODE = re.compile(
    r"(?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_-]+\.(?:rs|c|vy|sol)\b"
    r"|(?:[A-Za-z0-9_-]+/)*(?:src|userland|nox)/[A-Za-z0-9_/-]*[A-Za-z0-9_-]"
)


def lean_files():
    return sorted(p for p in (ROOT / "Formal").rglob("*.lean"))


def header(text):
    m = re.search(r"/-(.*?)-/", text, re.S)
    return m.group(1) if m else ""


def tier(head):
    if "DRAFT FOR REVIEW" in head or "does not exist" in head:
        return "spec"
    return "model"


def prop_defs(texts):
    names = set()
    for t in texts:
        names.update(re.findall(r"^def\s+([A-Za-z_][A-Za-z0-9_]*)[^\n]*:\s*Prop\b", t, re.M))
    return names


def signature(text, name):
    pat = r"^(?:private\s+)?theorem\s+" + re.escape(name) + r"\b(.*?)(?::=|\n\s*\|)"
    m = re.search(pat, text, re.S | re.M)
    return m.group(1) if m else None


def profile_axioms(path):
    out = {}
    for line in Path(path).read_text().splitlines():
        m = re.match(r"'([^']+)' depends on axioms: \[(.*)\]", line)
        if m:
            out[m.group(1)] = [a.strip() for a in m.group(2).split(",") if a.strip()]
        m = re.match(r"'([^']+)' does not depend on any axioms", line)
        if m:
            out[m.group(1)] = []
    return out


def code_of(f, texts, seen=None):
    """The code a file names in its header, or, when it names none, the code
    the Formal files it imports name (a proof file over a model file)."""
    seen = seen or set()
    if f in seen or f not in texts:
        return set()
    seen.add(f)
    found = set(CODE.findall(header(texts[f])))
    if found:
        return found
    for imp in re.findall(r"^import (Formal\.\S+)", texts[f], re.M):
        found |= code_of(imp.replace(".", "/") + ".lean", texts, seen)
    return found


def build(profile, axioms_file):
    files = lean_files()
    texts = {str(p.relative_to(ROOT)): p.read_text() for p in files}
    props = prop_defs(texts.values())
    axioms = profile_axioms(profile)
    names = [n for f in axioms_file for n in re.findall(r"^#print axioms (\S+)", Path(f).read_text(), re.M)]
    if len(names) != len(axioms):
        sys.exit(f"assumptions: {len(names)} theorems listed, {len(axioms)} in the profile")
    entries = []
    for full in names:
        ns, short = full.rsplit(".", 1)
        where = [f for f, t in texts.items()
                 if re.search(r"^namespace " + re.escape(ns) + r"$", t, re.M) and signature(t, short) is not None]
        f = where[0] if where else ""
        sig = signature(texts[f], short) if f else ""
        head = header(texts[f]) if f else ""
        hyps = sorted(n for n in props if re.search(r"\b" + re.escape(n) + r"\b", sig or ""))
        entries.append({
            "theorem": full,
            "file": f,
            "tier": tier(head),
            "code": sorted(code_of(f, texts)),
            "differential": diff_of(f),
            "hypotheses": hyps,
            "axioms": axioms.get(full, None),
        })
    return entries
