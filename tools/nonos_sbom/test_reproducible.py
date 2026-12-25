# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The bill of materials is the same bytes on every build of one checkout.

tools/nix/sbom.nix writes the bill from the pins, licences.py gives each
crate of a slice its licence and merge.py puts the slices together again.
Here the last two run as the build runs them, twice, each run in a process
of its own with another hash seed, from another directory, with the crate
trees written in the other order. The two bills must be the same bytes.
The bill names nothing of the build itself either, no time and no random
serial number, which would make two builds of one checkout differ."""

import io
import json
import os
import re
import subprocess
import sys
import tarfile
import tempfile
import unittest

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SBOM_NIX = os.path.join(os.path.dirname(TOOLS), "tools", "nix", "sbom.nix")

CRATES = {
    ("zeta", "1.0.0"): 'license = "MIT OR Apache-2.0"',
    ("alpha", "0.3.1"): 'license-file = "LICENSE.txt"',
    ("mid", "2.2.0"): "",
}
GIT = ("gitcrate", "0.1.0")


def crate(name, version, line):
    out = io.BytesIO()
    body = f'[package]\nname = "{name}"\nversion = "{version}"\n{line}\n'.encode()
    with tarfile.open(fileobj=out, mode="w:gz") as t:
        info = tarfile.TarInfo(f"{name}-{version}/Cargo.toml")
        info.size = len(body)
        t.addfile(info, io.BytesIO(body))
    return out.getvalue()


def component(name, version):
    return {"type": "library", "name": name, "version": version,
            "purl": f"pkg:cargo/{name}@{version}", "properties": [{"name": "k", "value": "v"}]}


def bill():
    comps = [component(n, v) for n, v in [*CRATES, GIT]]
    comps.append({"type": "application", "name": "lua", "version": "5.4.9",
                  "licenses": [{"expression": "MIT"}]})
    return {"bomFormat": "CycloneDX", "specVersion": "1.5", "version": 1,
            "metadata": {"component": {"type": "operating-system", "name": "nonos", "version": "0"}},
            "components": comps}


def build(root, seed, reverse):
    """One build of the bill under `root`: two slices through licences.py,
    then merge.py; the bytes it writes."""
    os.makedirs(root)
    tarballs = {}
    for name, version in sorted(CRATES, reverse=reverse):
        path = os.path.join(root, f"{name}-{version}.crate")
        with open(path, "wb") as f:
            f.write(crate(name, version, CRATES[(name, version)]))
        tarballs[f"{name}@{version}"] = path
    tree = os.path.join(root, "tree")
    dirs = ["other", GIT[0]] if reverse else [GIT[0], "other"]
    for d in dirs:
        os.makedirs(os.path.join(tree, d))
        name = d if d == GIT[0] else "unrelated"
        with open(os.path.join(tree, d, "Cargo.toml"), "w") as f:
            f.write(f'[package]\nname = "{name}"\nversion = "{GIT[1]}"\nlicense = "Apache-2.0"\n')
    bom = os.path.join(root, "bom.json")
    with open(bom, "w") as f:
        json.dump(bill(), f)
    env = {**os.environ, "PYTHONHASHSEED": str(seed), "PYTHONPATH": TOOLS}
    run = lambda *a: subprocess.run([sys.executable, "-m", *a], cwd=root, env=env, check=True)
    # As sbom.nix cuts it: each slice is a bill of some of the crates.
    crates = [c for c in bill()["components"] if c.get("purl", "").startswith("pkg:cargo/")]
    order = sorted(crates, key=lambda c: c["name"], reverse=reverse)
    slices = []
    for i, part in enumerate([order[:2], order[2:]]):
        sb, tb, tr, out = (os.path.join(root, f"{x}{i}.json") for x in ("bom", "tarballs", "trees", "slice"))
        with open(sb, "w") as f:
            json.dump({**bill(), "components": part}, f)
        keys = {f"{c['name']}@{c['version']}" for c in part}
        with open(tb, "w") as f:
            json.dump({k: v for k, v in tarballs.items() if k in keys}, f)
        with open(tr, "w") as f:
            json.dump({k: tree for k in keys if k == f"{GIT[0]}@{GIT[1]}"}, f)
        run("nonos_sbom.licences", sb, tb, tr, out)
        slices.append(out)
    merged = os.path.join(root, "nonos.cdx.json")
    run("nonos_sbom.merge", bom, merged, *slices)
    with open(merged, "rb") as f:
        return f.read()


class Reproducible(unittest.TestCase):
    def test_two_builds_write_the_same_bill(self):
        with tempfile.TemporaryDirectory() as d:
            first = build(os.path.join(d, "a"), 0, False)
            second = build(os.path.join(d, "second-checkout"), 4242, True)
        self.assertEqual(first, second)
        got = json.loads(first)
        self.assertEqual({c["name"]: c.get("licenses") for c in got["components"]}, {
            "zeta": [{"expression": "MIT OR Apache-2.0"}],
            "alpha": [{"license": {"name": "LicenseRef-file:LICENSE.txt"}}],
            "mid": [{"license": {"name": "LicenseRef-undeclared"}}],
            "gitcrate": [{"expression": "Apache-2.0"}],
            "lua": [{"expression": "MIT"}],
        })

    def test_the_bill_names_nothing_of_the_build_itself(self):
        # CycloneDX allows a serialNumber (a UUID per build) and a time in
        # metadata; either makes two builds differ, so sbom.nix writes neither,
        # and no tool of the bill reads the clock or a random source.
        with open(SBOM_NIX) as f:
            nix = f.read()
        for field in ("serialNumber", "timestamp", "currentTime", "builtins.currentTime"):
            self.assertNotIn(field, nix)
        for mod in ("licences", "merge", "tree"):
            with open(os.path.join(TOOLS, "nonos_sbom", f"{mod}.py")) as f:
                src = f.read()
            used = re.findall(r"^\s*(?:import|from)\s+(time|datetime|uuid|random|secrets)\b", src, re.M)
            self.assertEqual(used, [], mod)


if __name__ == "__main__":
    unittest.main()
