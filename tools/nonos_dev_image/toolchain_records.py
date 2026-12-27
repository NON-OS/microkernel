# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The records file of the copy, written from the toolchains an image ships
(adr/0024): each tree given with --toolchain packed to its budget as the
seal packs it, and the records of those bundles written to
nonos-data/toolchains/records.bin of the copy and committed there, so the
kernel the seal builds bakes them and the seal lays the region it then
packs again. It is the road a release takes with the records file of the
tree; the copy alone is written, never the checkout, and the release
refusal of a records file named in NONOS_TOOLCHAIN_RECORDS is not touched."""

import shutil

from . import paths, tree

RECORDS = "nonos-data/toolchains/records.bin"
WORK = "target/dev-toolchain-records"


def commands(specs, work):
    """The nonos_toolchain commands that pack each of `specs`, as
    nonos_seal.toolchains.specs gives them, into `work`, and write the
    records of the copy; budgets are asked as each pack is made."""
    out, bundles = [], {}
    for name, src, parts in specs:
        bundles[name] = f"{work}/{name}.tc"
        out.append(("pack", name, src, bundles[name], [bundles[p] for p in parts]))
    out.append(("records", RECORDS, list(bundles.values())))
    return out


def write(host_tools, given):
    """Write and commit the copy's records file for the toolchains `given`
    (NAME=TREE[,PART...]); nothing when none is given."""
    if not given:
        return
    from nonos_seal.toolchains import specs
    tc = f"{host_tools}/bin/nonos_toolchain"
    work = paths.TREE / WORK
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    for step in commands(specs(given), work):
        if step[0] == "pack":
            _, name, src, bundle, parts = step
            budget = paths.sh(tc, "budget", name, capture=True)
            paths.sh(tc, "pack", name, src, bundle, budget, *[w for p in parts for w in ("--part", p)])
        else:
            paths.sh(tc, "records", step[1], *step[2])
    shutil.rmtree(work, ignore_errors=True)
    paths.sh("git", "add", "-f", RECORDS)
    tree.commit()
    print(f"nonos-dev-image: {RECORDS} of the copy holds the records of {', '.join(n for n, _, _ in specs(given))}")
