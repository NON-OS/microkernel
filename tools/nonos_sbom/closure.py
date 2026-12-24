# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every fetch of a build that the tree pins is in the build's bill of
materials.

A fixed-output derivation is a fetch: a crate, a source tarball, a git
tree, a firmware file, held to a hash. One the tree pins (its hash is
written in a tracked file: a lock, sources.txt, firmware.json, a pin module)
must be a component of the bill tools/nix/sbom.nix writes, by that hash or
by its URL; a fetch nixpkgs or another flake input pins is the bill's by
the input's own entry and narHash. The bill is read from the derivation
that writes it, so nothing is built.

    python3 -m nonos_sbom.closure [--attr standard] [--root .]

KNOWN (closure_known.json) names each fetch not yet in the bill and why;
it only shrinks: a new gap fails, and so does a known one the bill now
lists. Exit 0 when the two agree."""

import argparse
import base64
import json
import os
import re
import subprocess
import sys

KNOWN = os.path.join(os.path.dirname(os.path.abspath(__file__)), "closure_known.json")
NIX = ["nix", "--extra-experimental-features", "nix-command flakes"]
NIX32 = "0123456789abcdfghijklmnpqrsvwxyz"
PINS = (".nix", ".json", ".txt", ".lock", ".py", ".sh", ".toml", ".rs", ".mk")
SKIP = ("third_party/", "docs/")


def nix32(s):
    """The bytes of a Nix base-32 hash."""
    n = len(s) * 5 // 8
    out = bytearray(n)
    for i, c in enumerate(reversed(s)):
        v, b = NIX32.index(c), i * 5
        out[b // 8] |= (v << (b % 8)) & 0xFF
        if b // 8 + 1 < n:
            out[b // 8 + 1] |= v >> (8 - b % 8)
    return bytes(out)


def hex_of(h):
    """A SHA-256 as hex, from hex, SRI or Nix base-32; None for another."""
    if not isinstance(h, str):
        return None
    if h.startswith("sha256-"):
        try:
            raw = base64.b64decode(h[7:], validate=True)
        except ValueError:
            return None
        return raw.hex() if len(raw) == 32 else None
    if re.fullmatch(r"[0-9a-f]{64}", h):
        return h
    if re.fullmatch(f"[{NIX32}]{{52}}", h):
        return nix32(h).hex()
    return None


def derivations(raw):
    return raw.get("derivations", raw) if isinstance(raw.get("version"), int) else raw


def url_of(d):
    """The first URL a fetch reads, from its environment or structured attrs."""
    env = d.get("env", {})
    sa = d.get("structuredAttrs") or (json.loads(env["__json"]) if "__json" in env else {})
    for v in (env.get("url"), env.get("urls"), sa.get("url"), sa.get("urls"), sa.get("gitRepoUrl")):
        if isinstance(v, list) and v:
            return v[0]
        if isinstance(v, str) and v:
            return v.split()[0]
    return ""


def fetches(drvs):
    """[(name, url, hex)] of each fetch, one per hash."""
    out = {}
    for d in drvs.values():
        o = d.get("outputs", {}).get("out", {})
        hx = hex_of(o.get("hash"))
        if hx and hx not in out:
            out[hx] = (d.get("name", ""), url_of(d), hx)
    return sorted(out.values())


def bill(drvs):
    """The components of the bill the build writes (nonos.cdx.json)."""
    for d in drvs.values():
        if d.get("name") == "nonos.cdx.json":
            bom = d.get("env", {}).get("bom") or (d.get("structuredAttrs") or {}).get("bom")
            return json.loads(bom)["components"]
    raise SystemExit("closure: the build writes no nonos.cdx.json")


def listed(components):
    """(hashes, URLs) the bill names."""
    hashes, urls = set(), set()
    for c in components:
        for h in c.get("hashes", []):
            hashes.add(h["content"].lower())
        for p in c.get("properties", []):
            if p.get("name") == "nix:narHash" and hex_of(p.get("value")):
                hashes.add(hex_of(p["value"]))
        for r in c.get("externalReferences", []):
            urls.add(r["url"])
    return hashes, urls


def bare(url):
    """A URL without what names a revision of it: the git+ of a lock, the
    #rev or @rev, a query, a trailing .git or slash; a git crate's bill entry
    names its tree as the lock does, the fetch as git does."""
    u = url.removeprefix("git+").split("#")[0].split("?")[0]
    u = re.sub(r"@[0-9a-f]{7,40}$", "", u)
    return u.removesuffix("/").removesuffix(".git")


def missing(drvs, pinned):
    """[(name, url, hex)] of each fetch the tree pins that the bill lacks;
    `pinned(hx)` says whether the tree writes the hash."""
    hashes, urls = listed(bill(drvs))
    urls = urls | {bare(u) for u in urls}
    return [f for f in fetches(drvs) if pinned(f[2]) and f[2] not in hashes and bare(f[1]) not in urls]


# A SHA-256 as a pin writes it: hex, the base64 of SRI, or Nix base-32.
TOKEN = re.compile(r"[0-9a-f]{64}|[A-Za-z0-9+/]{43}=|[" + NIX32 + r"]{52}")


def tree_hashes(root):
    """Every SHA-256 the tracked pin files write, as hex."""
    files = subprocess.run(["git", "-C", root, "ls-files"], capture_output=True, text=True, check=True).stdout
    out = set()
    for f in files.split():
        if f.endswith(PINS) and not f.startswith(SKIP):
            try:
                with open(os.path.join(root, f), errors="ignore") as fh:
                    text = fh.read()
            except OSError:
                continue
            for t in TOKEN.findall(text):
                hx = hex_of(t) if len(t) != 44 else hex_of("sha256-" + t)
                if hx:
                    out.add(hx)
    return out


def compare(gaps, known):
    """Lines that fail: each gap KNOWN does not name, each KNOWN no gap."""
    found = {g[2] for g in gaps}
    names = {k["sha256"] for k in known}
    out = [f"not in the bill: {n} {u} sha256 {h}" for n, u, h in gaps if h not in names]
    out += [f"in the bill now, take it out of {os.path.basename(KNOWN)}: {k['name']}"
            for k in known if k["sha256"] not in found]
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--attr", default="standard")
    ap.add_argument("--root", default=".")
    ap.add_argument("--graph", help="the JSON of nix derivation show -r, instead of running it")
    a = ap.parse_args(argv)
    root = os.path.abspath(a.root)
    if a.graph:
        with open(a.graph) as f:
            raw = json.load(f)
    else:
        shallow = subprocess.run(["git", "-C", root, "rev-parse", "--is-shallow-repository"],
                                 capture_output=True, text=True).stdout.strip() == "true"
        ref = f"git+file://{root}?shallow=1" if shallow else root
        r = subprocess.run([*NIX, "derivation", "show", "-r", f"{ref}#{a.attr}"], capture_output=True, text=True)
        if r.returncode:
            raise SystemExit(f"closure: nix derivation show failed:\n{r.stderr.strip()}")
        raw = json.loads(r.stdout)
    pins = tree_hashes(root)
    gaps = missing(derivations(raw), pins.__contains__)
    with open(KNOWN) as f:
        known = json.load(f)
    bad = compare(gaps, known)
    for line in bad:
        print(f"closure: {line}")
    if not bad:
        print(f"closure: every fetch {a.attr} pins is in its bill, but the {len(known)} {os.path.basename(KNOWN)} names")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
