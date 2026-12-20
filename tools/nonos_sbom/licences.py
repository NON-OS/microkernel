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
"""Each crate of the bill of materials gets the licence its own manifest
declares, read from the .crate tarball its lock pins by sha256.

The lock files say what is built but not under which licence, and the
licence of a crate is what SC-6 asks the release to list. Reading it from
the pinned tarball, not from a registry index or a cache, keeps the bill
the same bytes on every machine. A git crate is read from the source tree
its lock pins, the tree vendor.nix vendors. A crate whose manifest names no
licence, or only a licence file, says so in the bill instead of being left
blank.

    python3 -m nonos_sbom.licences BOM TARBALLS TREES OUT
    BOM       the bill as tools/nix/sbom.nix writes it from the pins
    TARBALLS  JSON {"name@version": path of the .crate}
    TREES     JSON {"name@version": the pinned source tree of a git crate}
"""

import io
import json
import sys
import tarfile
import tomllib

from nonos_sbom import tree


class LicenceError(ValueError):
    pass


def manifest(crate, name, version):
    """The [package] table of the Cargo.toml inside a .crate tarball."""
    want = f"{name}-{version}/Cargo.toml"
    with tarfile.open(fileobj=io.BytesIO(crate), mode="r:gz") as t:
        try:
            member = t.getmember(want)
        except KeyError:
            raise LicenceError(f"{name} {version}: no {want} in the crate") from None
        data = t.extractfile(member)
        if data is None:
            raise LicenceError(f"{name} {version}: {want} is not a file")
        return tomllib.loads(data.read().decode("utf-8")).get("package", {})


def licences(pkg):
    """The CycloneDX licences of a [package] table: its SPDX expression, or
    the name of its licence file, or a note that it declares neither."""
    expr = pkg.get("license")
    if isinstance(expr, str) and expr.strip():
        return [{"expression": expr.strip()}]
    file = pkg.get("license-file")
    if isinstance(file, str) and file.strip():
        return [{"license": {"name": f"LicenseRef-file:{file.strip()}"}}]
    return [{"license": {"name": "LicenseRef-undeclared"}}]


def finish(bom, read, trees=None):
    """Add licences to every cargo component: from its .crate, which
    read(name, version) returns or None, or else from the pinned source tree
    `trees` names for it. A git crate its tree does not hold is refused."""
    trees = trees or {}
    for c in bom.get("components", []):
        if not c.get("purl", "").startswith("pkg:cargo/"):
            continue
        name, version = c["name"], c["version"]
        crate = read(name, version)
        if crate is not None:
            c["licenses"] = licences(manifest(crate, name, version))
        elif f"{name}@{version}" in trees:
            pkg = tree.package(trees[f"{name}@{version}"], name, version)
            if pkg is None:
                raise LicenceError(f"{name} {version}: not in its pinned source tree")
            c["licenses"] = licences(pkg)
    return bom


def main(argv):
    if len(argv) != 5:
        sys.exit(__doc__)
    with open(argv[1], encoding="utf-8") as f:
        bom = json.load(f)
    with open(argv[2], encoding="utf-8") as f:
        paths = json.load(f)
    with open(argv[3], encoding="utf-8") as f:
        trees = json.load(f)

    def read(name, version):
        path = paths.get(f"{name}@{version}")
        if path is None:
            return None
        with open(path, "rb") as f:
            return f.read()

    finish(bom, read, trees)
    with open(argv[4], "w", encoding="utf-8") as f:
        json.dump(bom, f, sort_keys=True, separators=(",", ":"))


if __name__ == "__main__":
    main(sys.argv)
