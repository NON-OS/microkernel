#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Rebuild the extracted modules and crates a change reaches; fail on drift.

  tools/extraction/check_changed.py [BASE]

Lists the kernel and userland .rs files changed since BASE (default origin/main),
finds every module in modules.json and every crate in crates.json that includes
one of them by #[path] (directly, through a mod.rs of a mounted directory, under
a directory mounted by path, or by an include! of a mounted file) or whose
generated Lean the change edits, and rebuilds each next to the committed one:
modules with module_crate.check_one, crates with regen.regen_one. It fails when a
translation differs from what is committed, so a source change that alters
extracted code lands with its regeneration. Without Charon or Aeneas it fails when
anything is reached and passes otherwise; module_crate.py --check and regen.py in
CI are the full gate."""

import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))


def changed(base):
    """Kernel sources and generated Lean files changed since BASE."""
    out = subprocess.run(["git", "diff", "--name-only", base + "...HEAD"], cwd=ROOT,
                         capture_output=True, text=True, check=True).stdout.split()
    out = [os.path.normpath(f) for f in out]
    return ([f for f in out if f.endswith(".rs") and f.split("/")[0] in ("src", "userland")],
            [f for f in out if f.startswith("verification/extraction/lean/") and f.endswith(".lean")])


def lean_of(path):
    """The extraction a generated Lean path belongs to: its directory or file name."""
    parts = path.split("/")[3:]
    parts = parts[1:] if parts[0] == "NonosExtraction" else parts
    return parts[0][:-5] if len(parts) == 1 else parts[0]


def mounts(crate_dir):
    """What a crate mounts by #[path] or a mounted file include!s; a directory ends in /."""
    out = set()
    for p in crate_dir.rglob("*.rs"):
        for m in re.finditer(r'#\[path = "([^"]+)"\]', p.read_text(errors="replace")):
            t = os.path.relpath(os.path.normpath(os.path.join(p.parent, m.group(1))), ROOT)
            out.add(t if t.endswith(".rs") else t + "/")
    for t in [t for t in out if t.endswith(".rs") and (ROOT / t).is_file()]:
        text = (ROOT / t).read_text(errors="replace")
        out |= {os.path.normpath(os.path.join(os.path.dirname(t), m)) for m in re.findall(r'\binclude!\("([^"]+\.rs)"\)', text)}
    return out


def reaches(ms, f):
    """A mount takes F when it is F, or a mod.rs or a directory above it."""
    for t in ms:
        if t.endswith("/mod.rs"):
            t = t[:-len("mod.rs")]
        if t == f or (t.endswith("/") and f.startswith(t)):
            return True
    return False


def main(argv):
    base = argv[0] if argv else "origin/main"
    files, gen = changed(base)
    touched = {lean_of(f) for f in gen}
    if not files and not touched:
        print("check-changed: no kernel source or extraction changed")
        return 0
    import json
    import module_crate as mc
    sources = json.loads((ROOT / "verification/extraction/modules.json").read_text())["modules"]
    want = []
    for s in sources:
        d = ROOT / "verification/extraction/module" / mc.names(s)[1]
        if s in files or mc.names(s)[2] in touched or (d.exists() and any(reaches(mounts(d), f) for f in files)):
            want.append(s)
    crates = [c for c in json.loads((ROOT / "verification/extraction/crates.json").read_text())["crates"]
              if c["lean"] in touched or any(reaches(mounts(ROOT / c["dir"]), f) for f in files)]
    # Without the tools a unit that reaches an extracted module cannot be
    # held to its Lean, and passing it let drift onto main; one that reaches
    # none has nothing to check.
    missing = [t for t in ("charon", "aeneas") if shutil.which(t) is None]
    if missing:
        tools = " and ".join(missing)
        reached = want + [c["name"] for c in crates]
        if reached:
            print("check-changed: FAIL, %s not found and %d extracted modules reached: %s%s"
                  % (tools, len(reached), ", ".join(reached[:8]), ", ..." if len(reached) > 8 else ""))
            return 1
        print("check-changed: %s not found; no extracted module reached" % tools)
        return 0
    bad = 0
    for i, s in enumerate(want):
        out = ROOT / "verification/extraction" / ("modulecheck%d" % i)
        lean = Path(tempfile.mkdtemp(prefix="nonos-changed-"))
        try:
            why = mc.check_one(s, out, lean)
        finally:
            shutil.rmtree(out, ignore_errors=True)
            shutil.rmtree(lean, ignore_errors=True)
        print("%s  %s%s" % ("FAIL" if why else "ok  ", s, (": " + why) if why else ""))
        bad += bool(why)
    import regen
    cbad = 0
    with tempfile.TemporaryDirectory(prefix="nonos-changed-") as work:
        for c in crates:
            why = regen.regen_one(ROOT, c, Path(work), False)
            print("%s  %s%s" % ("FAIL" if why else "ok  ", c["name"], (": " + why.splitlines()[0]) if why else ""))
            cbad += bool(why)
    print("check-changed: %d modules, %d drifted; %d crates, %d drifted" % (len(want), bad, len(crates), cbad))
    return 1 if bad or cbad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
