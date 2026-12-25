# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each fetch the tree pins holds one hash wherever it is written.

A crate, a source file or a git tree is often pinned in more than one
place: every Cargo.lock that resolves a crate writes its checksum, and so
does upstream-src.json when the crate is vendored; a tarball can be in
sources.txt and inline in a .nix file; a git commit in git-sources.json, in
dart-sources.json and in a fetchFromGitHub. When one of those is bumped and
another is not, the two builds that read them fetch different bytes under
one name. This reads every tracked pin file, offline, and fails on a fetch
written with two hashes, naming each file and hash, and on a pin whose hash
is not a SHA-256.

    python3 -m nonos_sbom.drift [--root .]

A crate is keyed by name and version (its .crate URL on crates.io counts as
the crate), a file by its URL, a git tree by its repository and revision.
A URL fetched and unpacked (fetchzip, fetchTarball) is hashed over the tree,
not the file, so it is not compared with the file; a cargo checksum of a
registry other than crates.io is keyed by that registry. Exit 0 when every
fetch holds one hash."""

import argparse
import json
import os
import re
import subprocess
import sys
import tomllib

from nonos_sbom.closure import hex_of

SKIP = ("third_party/", "docs/")
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
CRATE_URL = re.compile(r"https://(?:static\.crates\.io/crates|crates\.io/api/v1/crates)/([^/]+)/(?:\1-)?([^/]+?)(?:\.crate|/download)$")
# A Nix attribute set with no set inside it, and the word before it.
NIX_SET = re.compile(r"([A-Za-z_][\w.'-]*)?\s*(?:=\s*)?\{([^{}]*)\}", re.S)
UNPACKED = ("fetchzip", "fetchTarball", "fetchFromGitHub", "fetchFromGitLab", "fetchgit")


def sha(h):
    """The hex SHA-256 a pin writes, as hex, SRI or Nix base-32, or None."""
    h = h.strip()
    if re.fullmatch(r"[A-Za-z0-9+/]{43}=", h):
        h = "sha256-" + h
    return hex_of(h)


def crate_key(name, version, source=CRATES_IO):
    return ("crate", f"{name}@{version}" if source == CRATES_IO else f"{source} {name}@{version}")


def url_key(url):
    m = CRATE_URL.match(url)
    return crate_key(m.group(1), m.group(2)) if m else ("file", url)


def git_key(url, rev):
    u = url.removeprefix("git+").split("#")[0].split("?")[0].removesuffix("/").removesuffix(".git")
    return ("git", f"{u}@{rev}")


def from_lock(text):
    for p in tomllib.loads(text).get("package", []):
        if p.get("checksum") and str(p.get("source", "")).startswith("registry+"):
            yield crate_key(p["name"], p["version"], p["source"]), p["checksum"]


def from_sources(text):
    for line in text.splitlines():
        f = line.split()
        if len(f) >= 3 and not line.startswith("#"):
            yield url_key(f[1]), f[2]


def from_nix(text):
    for m in NIX_SET.finditer(text):
        word, body = m.group(1) or "", m.group(2)
        url = re.search(r'\burl\s*=\s*"([^"$]+)"\s*;', body)
        h = re.search(r'\b(?:sha256|hash)\s*=\s*"([^"]+)"\s*;', body)
        rev = re.search(r'\brev\s*=\s*"([^"]+)"\s*;', body)
        owner, repo = (re.search(rf'\b{k}\s*=\s*"([^"$]+)"\s*;', body) for k in ("owner", "repo"))
        if not h:
            continue
        if word.endswith("fetchFromGitHub") and owner and repo and rev:
            yield git_key(f"https://github.com/{owner.group(1)}/{repo.group(1)}", rev.group(1)), h.group(1)
        elif url and word.endswith("fetchgit") and rev:
            yield git_key(url.group(1), rev.group(1)), h.group(1)
        elif url and not word.endswith(UNPACKED):
            yield url_key(url.group(1)), h.group(1)


def from_json(path, data):
    name = os.path.basename(path)
    if name == "upstream-src.json":
        for t in data.get("trees", {}).values():
            if "crate" in t:  # a tree of NONOS's own has no crate to pin
                yield crate_key(t["crate"], t["version"]), t["sha256"]
    elif name in ("git-sources.json", "dart-sources.json"):
        for rev, s in data.get("sources", {}).items():
            if s.get("hash"):
                yield git_key(s["url"], rev), s["hash"]
        z = data.get("sdk_zip")
        if z:
            yield url_key(z["url"]), z["sha256"]
    elif name == "dotnet-sources.json":
        for p in data.get("packages", {}).values():
            yield url_key(p["url"]), p["sha256"]


def records(files):
    """[(key, hex or None, written, path)] of {path: text}."""
    out = []
    for path, text in sorted(files.items()):
        if path.endswith("Cargo.lock"):
            pairs = from_lock(text)
        elif path == "tools/nix/sources.txt":
            pairs = from_sources(text)
        elif path.endswith(".nix"):
            pairs = from_nix(text)
        elif path.startswith("tools/nix/") and path.endswith(".json"):
            pairs = from_json(path, json.loads(text))
        else:
            continue
        out += [(k, sha(h), h, path) for k, h in pairs]
    return out


def drift(recs):
    """Lines that fail: a pin that is no SHA-256, a fetch with two hashes."""
    bad = [f"{p}: {k[1]} is pinned by {w!r}, which is no SHA-256" for k, hx, w, p in recs if hx is None]
    seen = {}
    for k, hx, _, p in recs:
        if hx:
            seen.setdefault(k, {}).setdefault(hx, set()).add(p)
    for k, hashes in sorted(seen.items()):
        if len(hashes) > 1:
            where = "; ".join(f"{hx} in {', '.join(sorted(ps))}" for hx, ps in sorted(hashes.items()))
            bad.append(f"{k[0]} {k[1]} has {len(hashes)} hashes: {where}")
    return bad


def tree(root):
    names = subprocess.run(["git", "-C", root, "ls-files"], capture_output=True, text=True, check=True).stdout.split()
    files = {}
    for n in names:
        if n.startswith(SKIP) or not (n.endswith(("Cargo.lock", ".nix")) or n.startswith("tools/nix/")):
            continue
        try:
            with open(os.path.join(root, n), encoding="utf-8") as f:
                files[n] = f.read()
        except (OSError, UnicodeDecodeError):
            continue
    return files


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
    a = ap.parse_args(argv)
    recs = records(tree(a.root))
    bad = drift(recs)
    for line in bad:
        print(f"drift: {line}")
    print(f"drift: {len(recs)} pins of {len({r[0] for r in recs})} fetches, {'each with one hash' if not bad else f'{len(bad)} failing'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
