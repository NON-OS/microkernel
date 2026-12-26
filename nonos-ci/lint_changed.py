#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""Strict clippy on each test-lane crate that holds a file the unit changes,
for the host and for aarch64, as the flake check lints every proof crate on
each machine it runs on (tools/nix/checks.nix).

    python3 nonos-ci/lint_changed.py --base REF [--dry-run]

A lint the macOS flake check found on arm alone (city_neon) was in code
every machine compiles: no lane ran clippy on that crate but the flake
check, which runs on the Mac. So the gate runs the same lint, -D warnings
over all targets, on the crates a unit changes, x86_64 and aarch64, with
the flake's own exceptions: a crate in lintNone is not linted, one in
lintLib only in its library. aarch64 is checked only, never linked, and
only where its standard library is installed; the step says when it is not.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHECKS = "tools/nix/checks.nix"
LANES = "tools/nix/test-lanes.json"
ARM = "aarch64-unknown-linux-gnu"


def nix_list(text, name):
    """The quoted names of a `name = [ ... ];` list of checks.nix."""
    m = re.search(rf"\b{name}\s*=\s*\[(.*?)\];", text, re.S)
    return re.findall(r'"([^"]+)"', m.group(1)) if m else []


def proof_crate(root, d, lanes):
    """Whether the flake checks crate `d` (checks.nix proofDirs): a
    userland/*_proofs crate with a Cargo.lock, or a lane test-lanes.json
    names."""
    rel = d.relative_to(root).as_posix()
    if rel in lanes:
        return True
    return d.parent == root / "userland" and d.name.endswith("_proofs") and (d / "Cargo.lock").is_file()


def crate_of(root, path):
    """The nearest directory over `path` that holds a Cargo.toml, or None."""
    d = (root / path).parent
    while d != root and root in d.parents:
        if (d / "Cargo.toml").is_file():
            return d
        d = d.parent
    return None


def crates(root, changed, lanes):
    """The crates the flake checks that hold a changed .rs file, in order,
    once each."""
    out = []
    for path in changed:
        if not path.endswith(".rs"):
            continue
        d = crate_of(root, path)
        if d is not None and d not in out and proof_crate(root, d, lanes):
            out.append(d)
    return out


def commands(root, dirs, checks_text, arm):
    """(crate dir, cargo arguments) of each lint to run."""
    none, lib = nix_list(checks_text, "lintNone"), nix_list(checks_text, "lintLib")
    runs = []
    for d in dirs:
        if d.name in none:
            continue
        base = ["clippy", "--quiet", "--locked", "--release"] + ([] if d.name in lib else ["--all-targets"])
        runs.append((d, base + ["--", "-D", "warnings"]))
        if arm:
            runs.append((d, base + ["--target", ARM, "--", "-D", "warnings"]))
    return runs


def arm_installed():
    out = subprocess.run(["rustup", "target", "list", "--installed"], cwd=ROOT,
                         capture_output=True, text=True, check=False).stdout
    return ARM in out.split()


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--base", required=True)
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args(argv)
    merge = subprocess.run(["git", "merge-base", a.base, "HEAD"], cwd=ROOT, capture_output=True,
                           text=True, check=True).stdout.strip()
    changed = subprocess.run(["git", "diff", "--name-only", "--diff-filter=AM", f"{merge}..HEAD"], cwd=ROOT,
                             capture_output=True, text=True, check=True).stdout.split()
    arm = arm_installed()
    if not arm:
        print(f"lint_changed: no {ARM} standard library here (rustup target add {ARM}): host only")
    lanes = json.loads((ROOT / LANES).read_text())
    runs = commands(ROOT, crates(ROOT, changed, lanes), (ROOT / CHECKS).read_text(), arm)
    failed = []
    for d, args in runs:
        rel = d.relative_to(ROOT)
        print(f"lint_changed: {rel}: cargo {' '.join(args)}", flush=True)
        if not a.dry_run and subprocess.run(["cargo", *args], cwd=d, check=False).returncode != 0:
            failed.append(f"{rel} ({ARM if ARM in args else 'host'})")
    for f in failed:
        print(f"lint_changed: clippy refused {f}", file=sys.stderr)
    print(f"lint_changed: {len(runs) - len(failed)} of {len(runs)} lints clean")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
