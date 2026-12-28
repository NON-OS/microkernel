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

"""Every URL the tree pins for a device or a build to fetch, as Want rows:
the URL, the kind of pin, the file that pins it, and the size it must have
where the tree records one. Each collector reads one kind of file and
nothing else, so a new kind of pin is one more collector. Addresses on the
local network (the development relay) are left out: only a booted image
asks them."""

import glob
import json
import re
import urllib.request
from dataclasses import dataclass
from pathlib import Path

from . import probe

ROOT = Path(__file__).resolve().parents[2]
LOCAL = re.compile(r"https?://(10\.|127\.|192\.168\.|172\.(1[6-9]|2[0-9]|3[01])\.|localhost|[^./:]+[:/])")
# The last part of a prefix the build completes with a file name: a version
# (`.../download/v0.15.1`) or a release directory (`.../alpine/v3.20`).
PREFIX = re.compile(r"v?[0-9]+(\.[0-9]+)*")
# A literal URL in a recipe or a script; one with an interpolation in it is a
# prefix the build completes, not a file, and is not asked.
LITERAL = re.compile(r"https://[A-Za-z0-9._~%/+:=?&@-]+")


@dataclass(frozen=True)
class Want:
    url: str
    kind: str
    where: str
    size: int = None


def _json(rel: str):
    return json.loads((ROOT / rel).read_text())


def catalogue(root: Path = None) -> list:
    """Each listing's package, and an image's chunk list and image, with the
    size the Alpine lock or the image entry records."""
    root = root or ROOT
    sizes = {}
    lock = json.loads((root / "userland/capsule_market/linux-catalogue.lock.json").read_text())["packages"]
    for name, pin in lock.items():
        sizes[f"{name}-{pin['V']}.apk"] = int(pin["S"])
    out = []
    listed = sorted(glob.glob(str(root / "nonos-data/market/catalogue/*.json")))
    listed.append(str(root / "nonos-data/market/index.json"))
    for path in listed:
        rel = str(Path(path).relative_to(root))
        for entry in json.loads(Path(path).read_text()).get("entries", []):
            for release in entry.get("releases", []):
                url = release.get("package_url", "")
                if url:
                    out.append(Want(url, "listing", rel, sizes.get(url.rsplit("/", 1)[-1])))
    # A package installed `with` a listing (linux-catalogue.json) is pinned
    # in the lock and fetched from the directory of the listing it goes with.
    rel = "userland/capsule_market/linux-catalogue.json"
    beside = {w.url.rsplit("/", 1)[-1].rsplit("-", 2)[0]: w.url.rsplit("/", 1)[0] for w in out}
    for r in json.loads((root / rel).read_text())["apps"]:
        if isinstance(r, dict) and r.get("package") in beside:
            for name in r.get("with", []):
                if name in lock:
                    out.append(Want(f"{beside[r['package']]}/{name}-{lock[name]['V']}.apk", "listing", rel,
                                    int(lock[name]["S"])))
    # An image's chunks are asked each by its own name (chunks below); no
    # device asks for the image whole, so its image_url is not asked.
    for path in sorted(glob.glob(str(root / "nonos-data/market/images/*.json"))):
        rel, doc = str(Path(path).relative_to(root)), json.loads(Path(path).read_text())
        if doc.get("package_url"):
            out.append(Want(doc["package_url"], "image", rel, doc.get("list_size")))
    return out


def fetched(url: str):
    """The bytes at `url`, or None when it does not answer whole."""
    try:
        req = urllib.request.Request(url, headers={"User-Agent": probe.AGENT})
        with urllib.request.urlopen(req, timeout=probe.SECONDS) as r:
            return r.read()
    except (OSError, ValueError):
        return None


def chunks(root: Path = None, get=None) -> list:
    """Each chunk of every image a listing or the signed index names, where
    the mirror serves it by its BLAKE3 (docs/market/mirror-pages.md), with
    its size: read from the chunk list the mirror serves, once that list is
    its pin. A list that does not come, or is not its pin, gives none; its
    own row says so."""
    from nonos_linux_pack.image_hash import digest
    from nonos_mirror_folder import pages
    out, get = [], get or fetched
    for w in catalogue(root):
        name = w.url.rsplit("/", 1)[-1]
        if not name.endswith(".chunks") or "/linux/" not in w.url:
            continue
        listing = get(w.url)
        if listing is None or len(listing) < pages.LIST_HEAD or digest(listing).hex() != name[:-len(".chunks")]:
            continue
        base = w.url[:w.url.index("/linux/")]
        size, total, rows = pages.chunks(listing)
        out += [Want(base + pages.path_of(h), "chunk", w.where, min(size, total - i * size))
                for i, h in enumerate(rows)]
    return out


def sources_lock(root: Path = None) -> list:
    """An upstream release a source recipe lists: the asset, its checksum
    file and that file's signature."""
    root = root or ROOT
    rel = "userland/capsule_market/linux-catalogue.sources.lock.json"
    out = []
    for pin in json.loads((root / rel).read_text())["sources"].values():
        if "asset" in pin:
            out += [Want(pin["asset"], "asset", rel), Want(pin["sums"], "asset", rel),
                    Want(pin["sums"] + ".asc", "asset", rel)]
    return out


def recipes(root: Path = None) -> list:
    """Each .deb a recipe pins in its pool, and the commit a built recipe is
    built from."""
    root = root or ROOT
    rel = "userland/capsule_market/linux-catalogue.json"
    out = []
    for r in json.loads((root / rel).read_text())["apps"]:
        if not isinstance(r, dict) or r.get("kind") != "source":
            continue
        for line in r.get("debs", "").splitlines():
            out.append(Want(f"{r['pool'].rstrip('/')}/{line.split(' ')[2]}", "deb", rel))
        if "commit" in r:
            out.append(Want(commit_url(r["source"], r["commit"]), "commit", rel))
    return out


def commit_url(repo: str, commit: str) -> str:
    """A page that is there exactly while `repo` has `commit`, asked with no key."""
    if repo.startswith("https://github.com/"):
        # The commit page refuses a client with no browser; the archive of the
        # commit answers while the commit is there.
        return f"{repo.removesuffix('.git').rstrip('/')}/archive/{commit}.tar.gz"
    return f"{repo.rstrip('/')}/+/{commit}"


def nix(root: Path = None) -> list:
    """The pinned inputs of the nix builds: the fixed-output URLs written
    out in tools/nix, the git commits Cargo.lock and Dart name, the .NET
    packages, the firmware files, the vendored crates and the flake inputs."""
    root = root or ROOT
    out = []
    for path in sorted(glob.glob(str(root / "tools/nix/*.nix")) + glob.glob(str(root / "tools/nix/sources/*"))):
        rel = str(Path(path).relative_to(root))
        for url in sorted(set(LITERAL.findall(Path(path).read_text()))):
            url = url.rstrip(".,:;").removesuffix(".insteadOf")
            tail = url.rsplit("/", 1)[-1]
            if "." in tail and not tail.endswith(".git") and not PREFIX.fullmatch(tail):
                out.append(Want(url, "nix", rel))
    rel = "tools/nix/sources.txt"
    for line in (root / rel).read_text().splitlines():
        f = line.split()
        if len(f) < 3 or line.startswith("#"):
            continue
        if f[1].startswith("git+"):
            repo, commit = f[1].removeprefix("git+").rsplit("@", 1)
            out.append(Want(commit_url(repo, commit), "commit", rel))
        else:
            out.append(Want(f[1], "nix", rel))
    rel = "tools/nix/dotnet-sources.json"
    for p in json.loads((root / rel).read_text())["packages"].values():
        out.append(Want(p["url"], "nix", rel, p["size"]))
    rel = "tools/nix/dart-sources.json"
    dart = json.loads((root / rel).read_text())
    out.append(Want(dart["sdk_zip"]["url"], "nix", rel))
    for commit, s in dart["sources"].items():
        out.append(Want(commit_url(s["url"], commit), "commit", rel))
    rel = "tools/nix/git-sources.json"
    for commit, s in json.loads((root / rel).read_text())["sources"].items():
        out.append(Want(commit_url(s["url"], commit), "commit", rel))
    rel = "tools/nix/firmware.json"
    fw = json.loads((root / rel).read_text())
    base = "https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/plain"
    for f in fw["files"]:
        out.append(Want(f"{base}/{f['path']}?id={fw['commit']}", "firmware", rel, f.get("size")))
    rel = "tools/nix/upstream-src.json"
    for t in json.loads((root / rel).read_text())["trees"].values():
        if "crate" in t:
            out.append(Want(f"https://static.crates.io/crates/{t['crate']}/{t['crate']}-{t['version']}.crate",
                            "crate", rel))
    rel = "flake.lock"
    for node in json.loads((root / rel).read_text())["nodes"].values():
        lk = node.get("locked", {})
        if lk.get("type") == "github":
            out.append(Want(f"https://github.com/{lk['owner']}/{lk['repo']}/archive/{lk['rev']}.tar.gz", "flake", rel))
    return out


def update_tools(root: Path = None) -> list:
    """The indexes the seal and the catalogue generator read on every run."""
    from nonos_seal import needs
    rel = "tools/nonos_seal/needs.py"
    return [Want(needs.ALPINE.format(b), "index", rel) for b in needs.BRANCHES] + [Want(needs.KALI, "index", rel)]


COLLECTORS = {"catalogue": catalogue, "chunks": chunks, "sources": sources_lock, "recipes": recipes, "nix": nix,
              "index": update_tools}


def wanted(only: str = None) -> list:
    """Every Want, once per URL, local ones left out: the first that pins
    it, or the first that records its size."""
    seen = {}
    for name, collect in COLLECTORS.items():
        if only and name != only:
            continue
        for w in collect():
            if not w.url.startswith(("https://", "http://")) or LOCAL.match(w.url):
                continue
            if w.url in seen and (seen[w.url].size is not None or w.size is None):
                continue
            seen[w.url] = w
    return list(seen.values())
