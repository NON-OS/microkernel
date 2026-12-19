# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# The reading half of scripts/assumptions.py (F-12, M8): the Lean files of a
# tree, the header and signature of a theorem, the code a file names, the
# differential test of its area and the axiom profile. A tree is its root
# directory and its source directory (formal/ and Formal, verification/lean
# and Nonos).
import re
from pathlib import Path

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
    "Formal/Review": "scripts/review_diff.sh",
    "Formal/Agora/Bound": "scripts/bound_diff.sh",
    "Formal/Mesh/Door": "scripts/door_diff.sh",
    "Formal/Mesh/Pair": "scripts/pair_diff.sh",
}

CODE = re.compile(
    r"(?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_-]+\.(?:rs|c|vy|sol)\b"
    r"|(?:[A-Za-z0-9_-]+/)*(?:src|userland|nox)/[A-Za-z0-9_/-]*[A-Za-z0-9_-]"
)


def diff_of(f):
    return next((test for key, test in DIFF.items() if f.startswith(key)), "")


def lean_texts(root, src):
    """Every Lean file under root/src, by its path relative to root."""
    return {str(p.relative_to(root)): p.read_text() for p in sorted((root / src).rglob("*.lean"))}


def header(text):
    m = re.search(r"/-(.*?)-/", text, re.S)
    return m.group(1) if m else ""


def tier(head):
    """spec: the header says the code it states does not exist (a challenge
    that "does not exist until" drawn is not that)."""
    if "DRAFT FOR REVIEW" in head or re.search(r"does not exist(?! until)", head):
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


def code_of(f, texts, src, seen=None):
    """The code a file names in its header, or, when it names none, the code
    the files of the tree it imports name (a proof file over a model file)."""
    seen = seen or set()
    if f in seen or f not in texts:
        return set()
    seen.add(f)
    found = set(CODE.findall(header(texts[f])))
    if found:
        return found
    for imp in re.findall(r"^import (" + re.escape(src) + r"\.\S+)", texts[f], re.M):
        found |= code_of(imp.replace(".", "/") + ".lean", texts, src, seen)
    return found
