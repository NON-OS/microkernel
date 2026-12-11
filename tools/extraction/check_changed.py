#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Rebuild the extracted modules a change reaches and fail on drift.

  tools/extraction/check_changed.py [BASE]

Lists the kernel and userland .rs files changed since BASE (default
origin/main), finds every module in modules.json whose crate includes one of
them by #[path] (directly, or through a mounted directory mod.rs), rebuilds
each next to the committed one with module_crate.check_one, and fails when
its Types.lean, TypesExternal.lean or Funs.lean differs from what is
committed: a source change that alters extracted code lands with its
regeneration. With Charon or Aeneas not installed it says so and passes,
so a session without them can still push; module_crate.py --check in CI is
the full gate.
"""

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
    out = subprocess.run(["git", "diff", "--name-only", base + "...HEAD"], cwd=ROOT,
                         capture_output=True, text=True, check=True).stdout.split()
    return [os.path.normpath(f) for f in out
            if f.endswith(".rs") and (f.startswith("src/") or f.startswith("userland/"))]


def mounts(crate_dir):
    """Every file a crate includes by #[path], relative to the root."""
    out = set()
    for p in crate_dir.rglob("*.rs"):
        for m in re.finditer(r'#\[path = "([^"]+)"\]', p.read_text(errors="replace")):
            t = os.path.normpath(os.path.join(p.parent, m.group(1)))
            out.add(os.path.relpath(t, ROOT))
    return out


def reaches(ms, f):
    for t in ms:
        if t == f:
            return True
        if t.endswith("/mod.rs") and f.startswith(os.path.dirname(t) + "/"):
            return True
    return False


def main(argv):
    base = argv[0] if argv else "origin/main"
    files = changed(base)
    if not files:
        print("check-changed: no kernel source changed")
        return 0
    import json
    import module_crate as mc
    sources = json.loads((ROOT / "verification/extraction/modules.json").read_text())["modules"]
    want = []
    for s in sources:
        d = ROOT / "verification/extraction/module" / mc.names(s)[1]
        if s in files or (d.exists() and any(reaches(mounts(d), f) for f in files)):
            want.append(s)
    # Without the tools a unit that reaches an extracted module cannot be
    # held to its Lean, and passing it let drift onto main; one that reaches
    # none has nothing to check.
    missing = [t for t in ("charon", "aeneas") if shutil.which(t) is None]
    if missing:
        tools = " and ".join(missing)
        if want:
            print("check-changed: FAIL, %s not found and %d extracted modules reached: %s%s"
                  % (tools, len(want), ", ".join(want[:8]), ", ..." if len(want) > 8 else ""))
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
    print("check-changed: %d modules, %d drifted" % (len(want), bad))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
