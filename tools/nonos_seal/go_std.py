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
"""Further go-std batches in a development image.

nonos.toml [store] go_std names one or more batches of
userland/nonos_go/std/batches.txt (tools/nonos_go_std/spec.py). The first is
the kernel tool go-std. Each further batch K is the program go-std-batch-K
of the flake, carried at /capsules/go-std-K.* and signed as a variant of
go-std: its certificate, namespace, capabilities and its one endpoint pair,
5266/5267, which the kernel tool holds too. So only one go-std program runs
at a time, and a person starts batch K from the Terminal with
`install go-std-K resume`. At the top of /capsules/ any peer of the
installer can load it by name, as the installer cannot name the directory
go_tests keeps its programs in; development images alone carry it.

One batch, the default every profile carries, adds nothing here."""

import os
import sys

from nonos_go_std import batches, spec

from . import capsules
from .run import say

SLUG = "go-std"
FEATURE = "nonos-capsule-go-std"
BATCHES = "userland/nonos_go/std/batches.txt"


def named(value):
    """The batches the setting names, or the build stops with why."""
    with open(BATCHES, encoding="utf-8") as f:
        count = len(batches.read(f.read()))
    try:
        return spec.parse(value, count)
    except spec.SpecError as e:
        sys.exit(f"  nonos.toml: [store] {e}")


def prepare(step, cfg, out, nix_build, nix_json):
    """Names each further batch as a variant of go-std for the capsule seal,
    and answers the store entries that carry them."""
    ks = named(cfg["store"].get("go_std", 1))
    if len(ks) == 1:
        return []
    if cfg["release"] or not capsules.DEVELOPMENT:
        sys.exit("  nonos.toml: [store] go_std of more than one batch is for development images only")
    if FEATURE not in cfg["enabled"]:
        sys.exit(f"  nonos.toml: [store] go_std of more than one batch needs the {FEATURE} feature")
    built = nix_json(step, "upstream-go-std.name")
    if built != f"nonos-upstream-go-std-{ks[0]}":
        sys.exit(f"  the kernel tool go-std is {built}, not batch {ks[0]}, the first go_std names")
    entry = {e["slug"]: e for e in capsules.catalogue()}.get(SLUG)
    if entry is None:
        sys.exit(f"  no {SLUG} capsule in the catalogue")
    work = os.path.join(out, "go_std")
    os.makedirs(work, exist_ok=True)
    entries, size = [], 0
    for k in ks[1:]:
        elf = os.path.join(nix_build(step, f"go-std-batch-{k}"), "bin", "go-std")
        v = capsules.Variant(SLUG, elf, os.path.join(work, f"{k}.manifest.bin"), os.path.join(work, f"{k}.zk_trailer.bin"))
        capsules.VARIANTS.append(v)
        base = f"/capsules/go-std-{k}"
        entries += ["--entry", f"{base}.elf={elf}",
                    "--entry", f"{base}.nonos_id_cert.bin={entry['cert']}",
                    "--entry", f"{base}.manifest.bin={v.manifest}",
                    "--entry", f"{base}.zk_trailer.bin={v.trailer}"]
        size += os.path.getsize(elf)
    say(f"  go-std batches {', '.join(map(str, ks))}: {len(ks) - 1} in the store, {size} bytes")
    return entries
