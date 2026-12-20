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
"""Each tree under userland/upstream-src is the crates.io crate its record
names, apart from the files the record lists as changed or added by NONOS
(tools/nix/upstream-src.json).

These trees are built into capsules, and a quiet edit to one of them would
ship as upstream code. Without the .crate files this checks what it can
offline: every tree is recorded and every changed or added file has its
recorded sha256. Given the pinned .crate files, every other tracked file is
held to the crate byte for byte, and a file recorded as changed must differ.

    scripts/check_upstream_src.py                 the offline half
    scripts/check_upstream_src.py --crates DIR    with DIR/NAME-VERSION.crate
    scripts/check_upstream_src.py --self-test
"""
import hashlib
import io
import json
import os
import subprocess
import sys
import tarfile

ROOT = "userland/upstream-src"
RECORD = "tools/nix/upstream-src.json"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def problems(record, trees, read, crate=None):
    """Each disagreement, one line each. trees: {dir: [tracked paths in it]};
    read(dir, rel) gives a file's bytes; crate(dir) gives the .crate bytes."""
    out, recs = [], record.get("trees", {})
    for d in sorted(set(trees) - set(recs)):
        out.append(f"{d}: a tree with no record")
    for d in sorted(set(recs) - set(trees)):
        out.append(f"{d}: recorded but not in the tree")
    for d in sorted(set(recs) & set(trees)):
        r = recs[d]
        if "own" in r:
            continue
        patched = {**r.get("changed", {}), **r.get("added", {})}
        for rel, want in sorted(patched.items()):
            if rel not in trees[d]:
                out.append(f"{d}/{rel}: recorded as patched, not in the tree")
            elif sha(read(d, rel)) != want:
                out.append(f"{d}/{rel}: not the recorded sha256")
        if crate is None:
            continue
        data = crate(d)
        if sha(data) != r["sha256"]:
            out.append(f"{d}: the .crate is not the recorded one")
            continue
        pre = f"{r['crate']}-{r['version']}/"
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as t:
            up = {m.name[len(pre):]: t.extractfile(m).read() for m in t.getmembers() if m.isfile()}
        for rel in sorted(trees[d]):
            if rel in r.get("added", {}):
                continue
            if rel not in up:
                out.append(f"{d}/{rel}: not in the crate and not recorded as added")
            elif rel in r.get("changed", {}):
                if read(d, rel) == up[rel]:
                    out.append(f"{d}/{rel}: recorded as changed, is the crate's own")
            elif read(d, rel) != up[rel]:
                out.append(f"{d}/{rel}: differs from the crate and is not recorded as changed")
    return out


def self_test():
    def crate_bytes(files):
        buf = io.BytesIO()
        with tarfile.open(fileobj=buf, mode="w:gz") as t:
            for rel, body in files.items():
                info = tarfile.TarInfo(f"x-1.0.0/{rel}")
                info.size = len(body)
                t.addfile(info, io.BytesIO(body))
        return buf.getvalue()

    up = {"src/lib.rs": b"upstream", "Cargo.toml": b"[package]"}
    blob = crate_bytes(up)
    tree = {"src/lib.rs": b"patched", "Cargo.toml": b"[package]", "src/nonos.rs": b"new"}
    rec = {"trees": {"x": {"crate": "x", "version": "1.0.0", "sha256": sha(blob),
                           "changed": {"src/lib.rs": sha(b"patched")}, "added": {"src/nonos.rs": sha(b"new")}}}}

    def run(t, r=rec):
        return problems(r, {"x": list(t)}, lambda d, rel: t[rel], lambda d: blob)

    assert run(tree) == []
    assert run(dict(tree, **{"Cargo.toml": b"[package] edited"})) == [
        "x/Cargo.toml: differs from the crate and is not recorded as changed"]
    assert run(dict(tree, **{"src/extra.rs": b"x"})) == ["x/src/extra.rs: not in the crate and not recorded as added"]
    assert run(dict(tree, **{"src/lib.rs": b"upstream"})) == [
        "x/src/lib.rs: not the recorded sha256", "x/src/lib.rs: recorded as changed, is the crate's own"]
    assert problems(rec, {"x": list(tree), "y": []}, lambda d, rel: tree[rel]) == ["y: a tree with no record"]
    print("upstream-src: self-test ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    with open(RECORD, encoding="utf-8") as f:
        record = json.load(f)
    trees = {}
    for path in subprocess.run(["git", "ls-files", ROOT], capture_output=True, text=True, check=True).stdout.split():
        d, _, rel = path[len(ROOT) + 1:].partition("/")
        if os.path.isfile(os.path.join(ROOT, d, "Cargo.toml")):
            trees.setdefault(d, []).append(rel)
    # A patched file a .gitignore rule matches (sd's .cargo/config.toml) is
    # tracked here but missing from an index rebuilt with git add -A, as the
    # nix static lanes rebuild it; one that is on disk is still checked.
    for d, r in record["trees"].items():
        for rel in {**r.get("changed", {}), **r.get("added", {})}:
            if d in trees and rel not in trees[d] and os.path.isfile(os.path.join(ROOT, d, rel)):
                trees[d].append(rel)

    def read(d, rel):
        with open(os.path.join(ROOT, d, rel), "rb") as f:
            return f.read()

    crate = None
    if argv[1:2] == ["--crates"] and len(argv) == 3:
        def crate(d):
            r = record["trees"][d]
            with open(os.path.join(argv[2], f"{r['crate']}-{r['version']}.crate"), "rb") as f:
                return f.read()
    bad = problems(record, trees, read, crate)
    for line in bad:
        print(f"upstream-src: {line}")
    if bad:
        return 1
    held = "every other file to its .crate" if crate else "the patched files by hash"
    print(f"ok {len(trees)} trees under {ROOT} match their records, {held}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
