#!/usr/bin/env python3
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
"""Build the API reference of the kernel and the library crates in crates.txt
with rustdoc, into target/api-docs, and write one index page over them.

    nix develop -c python3 tools/api_docs/api_docs.py            # x86_64 kernel and every listed crate
    nix develop -c python3 tools/api_docs/api_docs.py --arch aarch64
    nix develop -c python3 tools/api_docs/api_docs.py --only nonos-proof-verify
    nix develop -c python3 tools/api_docs/api_docs.py --check    # exit 1 when one does not build

Nothing is published: the pages stay on the machine that built them.
"""
import argparse
import html
import os
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "api-docs"
STD = ["-Zbuild-std=core,alloc", "-Zbuild-std-features=compiler-builtins-mem"]


def listed():
    """The crate directories in crates.txt, in its order, comments dropped."""
    text = (Path(__file__).parent / "crates.txt").read_text()
    return [l.split("#")[0].strip() for l in text.splitlines() if l.split("#")[0].strip()]


def lib_name(crate_dir):
    """The name rustdoc gives the crate: [lib] name, else the package name."""
    meta = tomllib.loads((ROOT / crate_dir / "Cargo.toml").read_text())
    if "package" not in meta:
        sys.exit("api-docs: %s is a workspace root; list its member crates" % crate_dir)
    name = meta.get("lib", {}).get("name") or meta["package"]["name"]
    return name.replace("-", "_")


def cargo_doc(crate_dir, target_dir, extra):
    """Run cargo doc --no-deps; return (ok, warning count). A crate that commits
    a Cargo.lock is held to it with --locked; for one that does not, the lock
    file cargo writes is removed again, so the tree is left as it was."""
    env = dict(os.environ, CARGO_TARGET_DIR=str(target_dir))
    lock = ROOT / crate_dir / "Cargo.lock"
    had_lock = lock.exists()
    run = subprocess.run(["cargo", "doc", *(["--locked"] if had_lock else []), "--no-deps", *extra],
                         cwd=ROOT / crate_dir, env=env, capture_output=True, text=True)
    if not had_lock:
        lock.unlink(missing_ok=True)
    warns = sum(l.startswith("warning:") and "generated" not in l for l in run.stderr.splitlines())
    if run.returncode:
        sys.stderr.write(run.stderr[-2000:])
    return run.returncode == 0, warns


def kernel(arch):
    """The kernel for one architecture; aarch64 builds only with the preview feature."""
    extra = ["--target", "%s-nonos.json" % arch, *STD]
    if arch != "x86_64":
        extra += ["--features", "nonos-arch-preview"]
    ok, warns = cargo_doc(".", OUT / "kernel", extra)
    page = Path("kernel") / ("%s-nonos" % arch) / "doc" / "nonos_kernel" / "index.html"
    return ("nonos_kernel (%s)" % arch, ".", ok, warns, page)


def crate(crate_dir):
    ok, warns = cargo_doc(crate_dir, OUT / "host", [])
    return (lib_name(crate_dir), crate_dir, ok, warns, Path("host") / "doc" / lib_name(crate_dir) / "index.html")


def index(rows):
    """One page that links every crate that built and names every one that did not."""
    lines = ["<!DOCTYPE html><meta charset=utf-8><title>NONOS API reference</title>",
             "<h1>NONOS API reference</h1>",
             "<table><tr><th>Crate</th><th>Directory</th><th>rustdoc warnings</th></tr>"]
    for name, d, ok, warns, page in rows:
        cell = '<a href="%s">%s</a>' % (page.as_posix(), html.escape(name)) if ok else html.escape(name) + " (did not build)"
        lines.append("<tr><td>%s</td><td>%s</td><td>%d</td></tr>" % (cell, html.escape(d), warns))
    lines.append("</table>")
    (OUT / "index.html").write_text("\n".join(lines) + "\n")


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--arch", choices=["x86_64", "aarch64", "both", "none"], default="x86_64")
    ap.add_argument("--only", action="append", default=[], help="a crate directory from crates.txt")
    ap.add_argument("--check", action="store_true", help="exit 1 when a crate does not document")
    args = ap.parse_args(argv)
    crates = listed()
    for d in args.only:
        if d not in crates:
            ap.error("%s is not in crates.txt" % d)
    OUT.mkdir(parents=True, exist_ok=True)
    rows = []
    if not args.only:
        for arch in {"both": ["x86_64", "aarch64"], "none": []}.get(args.arch, [args.arch]):
            rows.append(kernel(arch))
    for d in args.only or crates:
        rows.append(crate(d))
    for name, d, ok, warns, _ in rows:
        print("%s  %-28s %-34s %d warnings" % ("ok  " if ok else "FAIL", name, d, warns))
    index(rows)
    bad = sum(not r[2] for r in rows)
    print("api-docs: %d of %d built; open %s" % (len(rows) - bad, len(rows), OUT / "index.html"))
    return 1 if args.check and bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
