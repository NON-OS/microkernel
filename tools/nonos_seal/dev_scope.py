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
"""The dev_only capsules a development seal builds, signs and enrolls: those
its image carries (tools/nix/image.nix, carried; adr/0007-dev-set-scoped.md).
The list comes from the flake; this module holds it to the built farm, the
features and the store groups, keeps the trust tree to it, and keeps every
dev_only capsule out of a release."""

import json
import os
import sys

from . import capsules, keys
from .run import nix_json, say

RECORDS = f"{keys.TRUST}/capsules"


def dev_rows():
    """Every dev_only row of tools/nix/capsules.json, read in full, never the
    catalogue a caller holds."""
    with open("tools/nix/capsules.json") as f:
        return [e for e in json.load(f) if e["dev_only"]]


def slugs(step, attr):
    """The dev_only slugs the development output carries (devCapsuleSlugs)."""
    got = nix_json(step, f"{attr}.devCapsuleSlugs")
    if not isinstance(got, list) or not all(isinstance(s, str) for s in got):
        sys.exit(f"  {attr}.devCapsuleSlugs is not a list of slugs: {got!r}")
    stray = sorted(set(got) - {e["slug"] for e in dev_rows()})
    if stray:
        sys.exit(f"  {attr}.devCapsuleSlugs names {', '.join(stray)}, no dev_only row of tools/nix/capsules.json")
    return set(got)


def owns(e, path):
    """Whether a normalised store path is a file of dev_only row `e`: its ELF,
    certificate, manifest or trailer, a file under its target directory, or one
    of its upstream output."""
    elf = f"{e['dir']}/target/{e['target']}/release/{e['bin']}"
    return (path in (elf, e["cert"], e["manifest"], e["trailer"]) or path.startswith(f"{e['dir']}/target/")
            or path.startswith(f"target/upstream-{e['slug']}/"))


def groups_json():
    with open("tools/nix/store.json") as f:
        return json.load(f)


def require(capsules_out, catalogue, cfg):
    """The built farm holds exactly the catalogue of this seal, and the list
    holds every dev_only capsule a feature enables or a chosen group names."""
    from nonos_preflight import store_groups

    built, want = set(os.listdir(capsules_out)), {e["slug"] for e in catalogue}
    if built != want:
        sys.exit(f"  the built set {capsules_out} is not the catalogue of this seal: built and not carried "
                 f"{sorted(built - want)}, carried and not built {sorted(want - built)}")
    named = {os.path.normpath(x["file"]) for g in store_groups.packed(cfg, cfg["enabled"]) for x in groups_json()[g]}
    need = [e["slug"] for e in dev_rows()
            if e["feature"] in cfg["enabled"] or any(owns(e, p) for p in named)]
    missing = sorted(set(need) - capsules.SCOPE)
    if missing:
        sys.exit(f"  the image enables or packs {', '.join(missing)}, which its carried set leaves out "
                 "(tools/nix/image.nix, carried): no such image is sealed")


def prune():
    """Removes the certificate, manifest and trailer of each dev_only capsule
    this seal does not carry, and stages the removal before it returns, so a
    seal that stops later leaves it staged."""
    gone = [p for e in dev_rows() if e["slug"] not in capsules.SCOPE
            for p in (e["cert"], e["manifest"], e["trailer"]) if os.path.isfile(p)]
    for p in gone:
        os.remove(p)
    if gone:
        say(f"  removed {len(gone)} trust files of dev_only capsules this image does not carry")
        keys.stage(RECORDS)


def release_clean():
    """A release seal stops on a tree holding a trust record of a dev_only capsule."""
    rows = {os.path.normpath(p): e["slug"] for e in dev_rows() for p in (e["cert"], e["manifest"], e["trailer"])}
    for top, _, names in sorted(os.walk(RECORDS)):
        for name in sorted(names):
            path = os.path.normpath(os.path.join(top, name))
            if path in rows:
                sys.exit(f"  {path} is a trust record of {rows[path]}, a dev_only capsule, and a release seals none.\n"
                         "  A development seal in this checkout left it (make seal PROFILE=<profile>, the recon-lab lane).\n"
                         "  Restore the trust tree: git restore --source=HEAD --staged --worktree nonos-data/trust\n"
                         "  and seal development images with tools/nonos-dev-image, which seals in target/dev/tree.")


def refuse_store(groups, wanted, rows):
    """Stops on a store entry not in normal form, or one naming a dev_only
    capsule this seal does not carry: on a release, any dev_only capsule."""
    if capsules.DEVELOPMENT and capsules.SCOPE is None:
        sys.exit("  a development seal names the dev_only capsules it carries before its store")
    scope = capsules.SCOPE if capsules.DEVELOPMENT else set()
    away = [e for e in rows if e["slug"] not in scope]
    for group in wanted:
        for entry in groups[group]:
            path = entry["file"]
            norm = os.path.normpath(path)
            if norm != path or os.path.isabs(norm) or norm == ".." or norm.startswith("../"):
                sys.exit(f"  tools/nix/store.json [{group}]: {path} is not a path in normal form inside the tree")
            for e in away:
                if owns(e, norm):
                    sys.exit(f"  tools/nix/store.json [{group}]: {path} is a file of {e['slug']}, a dev_only "
                             "capsule this seal does not carry")
