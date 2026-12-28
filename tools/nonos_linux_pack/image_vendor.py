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
"""`nonos-linux-pack vendor --crate NAME@VERSION --lock LOCK --out DIR`: a Rust
program's source with every crate its lock names beside it, laid at
DIR/usr/src/NAME-VERSION as `cargo vendor` lays one, so `cargo build
--offline` builds it with no network: each crate is fetched from crates.io
and held to the checksum its lock pins, the program's own to its pin in
tools/nix/sources.txt, and .cargo/config.toml points crates.io at the
vendor folder. The Rust image ships the folder (its --files), so the
Terminal's cargo can build ripgrep 15 offline inside the box."""

import argparse
import hashlib
import io
import json
import sys
import tarfile
import tomllib
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCES = ROOT / "tools/nix/sources.txt"
CRATES = "https://static.crates.io/crates"
AT = "usr/src"
CONFIG = """[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor"
"""


def pinned(name: str, version: str, sources: Path = SOURCES) -> str:
    """The sha256 tools/nix/sources.txt pins the crate `name` at `version`."""
    want = f"/crates/{name}/{name}-{version}.crate"
    for line in sources.read_text().splitlines():
        words = line.split()
        if len(words) >= 3 and words[1].endswith(want):
            return words[2]
    raise ValueError(f"{name} {version}: no pin in {sources}")


def fetched(name: str, version: str, sha256: str, cache: Path = None, get=None) -> bytes:
    """The .crate of `name` `version`, held to `sha256`; kept in `cache`."""
    kept = cache / f"{name}-{version}.crate" if cache else None
    if kept and kept.is_file():
        data = kept.read_bytes()
    else:
        url = f"{CRATES}/{name}/{name}-{version}.crate"
        data = get(url) if get else urllib.request.urlopen(url, timeout=120).read()
    if hashlib.sha256(data).hexdigest() != sha256:
        raise ValueError(f"{name} {version}: not the crate its lock pins")
    if kept and not kept.is_file():
        kept.parent.mkdir(parents=True, exist_ok=True)
        kept.write_bytes(data)
    return data


def unpacked(data: bytes, prefix: str) -> dict:
    """The files of a .crate below its top folder `prefix`, by path; a link or
    a path out of it is refused."""
    out = {}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as t:
        for m in t.getmembers():
            if m.isdir():
                continue
            if not m.isfile() or not m.name.startswith(prefix + "/") or ".." in m.name.split("/"):
                raise ValueError(f"{m.name}: not a file of {prefix}")
            out[m.name[len(prefix) + 1:]] = t.extractfile(m).read()
    return out


def lay(name: str, version: str, lock_text: str, out: Path, cache: Path = None, get=None,
        sources: Path = SOURCES) -> Path:
    """Write the vendored source under `out`; the folder it is in."""
    root = out / AT / f"{name}-{version}"
    files = unpacked(fetched(name, version, pinned(name, version, sources), cache, get), f"{name}-{version}")
    files["Cargo.lock"] = lock_text.encode()
    files[".cargo/config.toml"] = CONFIG.encode()
    for p in tomllib.loads(lock_text)["package"]:
        if "checksum" not in p:
            continue
        tag = f"{p['name']}-{p['version']}"
        own = unpacked(fetched(p["name"], p["version"], p["checksum"], cache, get), tag)
        sums = {k: hashlib.sha256(v).hexdigest() for k, v in sorted(own.items())}
        own[".cargo-checksum.json"] = json.dumps({"files": sums, "package": p["checksum"]},
                                                 sort_keys=True).encode()
        files.update({f"vendor/{tag}/{k}": v for k, v in own.items()})
    for rel, data in sorted(files.items()):
        at = root / rel
        at.parent.mkdir(parents=True, exist_ok=True)
        at.write_bytes(data)
    return root


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="nonos-linux-pack vendor", description=__doc__.splitlines()[0])
    ap.add_argument("--crate", required=True, help="NAME@VERSION, pinned in tools/nix/sources.txt")
    ap.add_argument("--lock", required=True, type=Path, help="the Cargo.lock the crates are held to")
    ap.add_argument("--out", required=True, type=Path, help="the files folder an image ships (--files)")
    ap.add_argument("--cache", type=Path, help="the fetched crates, kept between runs")
    a = ap.parse_args(argv)
    name, _, version = a.crate.partition("@")
    try:
        root = lay(name, version, a.lock.read_text(), a.out, a.cache)
    except (ValueError, OSError) as why:
        print(f"nonos-linux-pack vendor: {why}", file=sys.stderr)
        return 1
    print(f"nonos-linux-pack vendor: {root.relative_to(a.out)}")
    return 0
