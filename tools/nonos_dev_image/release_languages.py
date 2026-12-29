# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The owner's step that makes a release ship the languages of the Terminal
(nonos-data/toolchains/README.md): the app images of the listings, made by
tools/nonos-mirror-folder and each held to its pin, laid as the bundle
`linux`, packed to its budget, and the records of that bundle written to
nonos-data/toolchains/records.bin, so the kernel a release builds serves them
and the Linux personality installs each from the stick with no network. With
the file empty a release ships none of them, and python3, cc, cargo and go
then need the network once on every machine.

`plan` is the list of steps, which the command takes one by one and
`--print` shows; nothing here signs, seals or commits."""

import json
from pathlib import Path

from . import medium

# The Terminal's words a release must start with no network: python3, cc,
# cargo and go (capsule_terminal command/builtin/language.rs).
LISTINGS = ("gcc", "go", "python3", "rust")
TREE = "target/medium-linux"
BUNDLE = "target/linux.tc"
RECORDS = "nonos-data/toolchains/records.bin"
MB = 1 << 20


def plan(listings=LISTINGS, folder=medium.FOLDER, tree=TREE):
    """The steps, in order: (what, the argv or call). The images are made,
    then held to their pins before the bundle is laid from them, the bundle
    is packed before its records are written, and the seal argument comes
    last."""
    only = [w for p in sorted(listings) for w in ("--only", p)]
    return [
        ("make", ["tools/nonos-mirror-folder", "--out", folder, *only]),
        ("hold", ("problems", sorted(listings))),
        ("lay", ("lay", tree, sorted(listings))),
        ("budget", ["nonos_toolchain", "budget", "linux"]),
        ("pack", ["nonos_toolchain", "pack", "linux", tree, BUNDLE]),
        ("records", ["nonos_toolchain", "records", RECORDS, BUNDLE]),
        ("seal", ["make", "release", f"SEAL_ARGS=--toolchain {medium.spec(tree)}"]),
    ]


def sizes(root, listings=LISTINGS):
    """(listing, image bytes, chunk list bytes, unpacked bytes) of each, from
    its pin, and the stick bytes of them all."""
    rows = []
    for p in sorted(listings):
        e = json.loads((Path(root) / f"nonos-data/market/images/linux.nonos-image-{p}.json").read_text())
        rows.append((p, e["image_size"], e["list_size"], sum(m["raw"] for m in e["members"])))
    return rows, sum(r[1] + r[2] for r in rows)


def need(root, listings=LISTINGS):
    """The bytes the step needs free under target/: what making each image
    keeps there (medium.MAKING), and the bundle packed from them, which is
    their size again."""
    _, stick = sizes(root, listings)
    return sum(medium.MAKING[p][1] for p in listings) * MB + stick
