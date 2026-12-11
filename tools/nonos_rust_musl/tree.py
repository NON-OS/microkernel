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
"""The downloads, each held to its pin, and the tree made from them."""

import hashlib
import os
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request
from pathlib import Path

from . import elf_interp

OLD_LOADER = b"/lib/ld-musl-x86_64.so.1"
NEW_LOADER = b"/pkg/lib/ld-musl.so"


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def fetch(cache, name, url, want):
    """`name` in `cache`, downloaded when absent; refused unless its sha256 is `want`."""
    path = Path(cache) / name
    if not path.is_file():
        path.parent.mkdir(parents=True, exist_ok=True)
        part = path.with_suffix(path.suffix + ".part")
        with urllib.request.urlopen(url, timeout=600) as r, open(part, "wb") as f:
            shutil.copyfileobj(r, f)
        os.replace(part, path)
    got = sha256(path)
    if got != want:
        raise SystemExit(f"{path}: sha256 {got}, not the pinned {want}")
    return path


def rust_components(archive, out):
    """Every component a rust dist tarball lists, merged into `out`."""
    with tempfile.TemporaryDirectory() as tmp, tarfile.open(archive) as t:
        t.extractall(tmp, filter="data")
        top = next(Path(tmp).iterdir())
        for comp in (top / "components").read_text().split():
            for src in sorted((top / comp).rglob("*")):
                rel = src.relative_to(top / comp)
                if rel.name.startswith("manifest-") and rel.suffix == ".in":
                    continue
                dst = Path(out) / rel
                if src.is_dir() and not src.is_symlink():
                    dst.mkdir(parents=True, exist_ok=True)
                else:
                    dst.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(src, dst, follow_symlinks=False)


def apk_member(archive, member, out, dest):
    """One file of an Alpine package (concatenated gzip tars) at `dest` under `out`."""
    with tarfile.open(archive, "r:gz", ignore_zeros=True) as t:
        for m in t:
            if m.name == member and m.isfile():
                dst = Path(out) / dest
                dst.parent.mkdir(parents=True, exist_ok=True)
                dst.write_bytes(t.extractfile(m).read())
                dst.chmod(0o755)
                return
    raise SystemExit(f"{archive}: no file {member}")


def point_at_drive(out):
    """Every file naming the loader of musl, pointed at the drive copy of it."""
    done = []
    for p in sorted(Path(out).rglob("*")):
        if p.is_symlink() or not p.is_file():
            continue
        with open(p, "rb") as f:
            if f.read(4) != b"\x7fELF":
                continue
        new = elf_interp.rewrite(p.read_bytes(), OLD_LOADER, NEW_LOADER)
        if new is not None:
            p.write_bytes(new)
            done.append(str(p.relative_to(out)))
    return done


def build(out, cache, pins):
    """The tree in `out` (made empty first), from `pins`; the files repointed."""
    out = Path(out)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)
    for name, url, want, take in pins:
        path = fetch(cache, name, url, want)
        if take == "rust":
            rust_components(path, out)
        else:
            apk_member(path, take[0], out, take[1])
    for driver in sorted((out / "lib").glob("librustc_driver-*.so")):
        subprocess.run(["nix", "develop", "--command", "llvm-strip", "--strip-unneeded",
                        str(driver)], check=True)
    return point_at_drive(out)
