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
"""The [package] table of a crate inside a git source tree, found by name
and version, with fields a workspace lends it filled in from that workspace.

A git dependency comes as a whole repository, not one crate, and its
manifests often say license.workspace = true. Without the workspace the
bill would read such a crate as declaring no licence at all."""

import os
import tomllib


def _load(path):
    with open(path, "rb") as f:
        return tomllib.load(f)


def _workspace(root, manifest_dir):
    """[workspace.package] of the nearest workspace at or above the crate,
    no higher than the tree root; {} when there is none."""
    d = manifest_dir
    while True:
        path = os.path.join(d, "Cargo.toml")
        if os.path.isfile(path):
            ws = _load(path).get("workspace")
            if isinstance(ws, dict):
                return ws.get("package", {})
        if os.path.samefile(d, root):
            return {}
        d = os.path.dirname(d)


def _inherit(pkg, ws):
    """pkg with each field set to {workspace = true} taken from ws."""
    return {k: ws.get(k) if isinstance(v, dict) and v.get("workspace") is True else v for k, v in pkg.items()}


def package(root, name, version):
    """The [package] table of crate NAME at VERSION under ROOT, or None."""
    for d, dirs, files in os.walk(root):
        dirs[:] = sorted(x for x in dirs if x not in ("target", ".git"))
        if "Cargo.toml" not in files:
            continue
        pkg = _load(os.path.join(d, "Cargo.toml")).get("package")
        if not isinstance(pkg, dict) or pkg.get("name") != name:
            continue
        pkg = _inherit(pkg, _workspace(root, d))
        if pkg.get("version") == version:
            return pkg
    return None
