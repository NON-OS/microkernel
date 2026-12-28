# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The install medium of a full image: the app images of the toolchain
listings, laid in NONOS-TOOLS as the bundle `linux`, so vfs serves them at
/toolchains/linux with the names the mirror gives them (<pin>.image,
<pin>.chunks, and <pin>.tar for a catalogue content) and the Linux personality installs each from the stick
before it asks the network (userland/capsule_linux/src/linux/install/image/
medium.rs). The files come from the folder tools/nonos-mirror-folder makes,
each held to its pin under nonos-data/market/images before any long step;
the copy's records file is written from the bundle (toolchain_records.py),
the road a release takes with the records file of the tree."""

import json
import os
import shutil
import sys
from pathlib import Path

# The listings whose images a full image carries: the languages of its Terminal.
LISTINGS = ("gcc", "clang23", "go", "rust", "nodejs", "python3")
# The folder tools/nonos-mirror-folder makes, by default; its linux/ holds the files.
FOLDER = "target/mirror"
# The tree packed as the bundle `linux`: links to those files, nothing copied.
TREE = "target/dev/medium-linux"
BUNDLE = "linux"


def wanted(root, listings=LISTINGS):
    """The image and chunk list File of each of `listings`, and the content
    tar of each that is a recipe of the sources lock, from the pins of the
    tree. The Debian packages a content pins are laid by medium_debs.py."""
    sys.path.insert(0, str(Path(root) / "tools"))
    from nonos_mirror_folder import pins
    return [f for f in pins.pinned(Path(root)) if f.package in listings]


def problems(root, folder=FOLDER, listings=LISTINGS):
    """[(File, why)] for each file of `listings` that is not its pin in `folder`."""
    from nonos_mirror_folder.main import checked
    return checked(Path(root) / folder / "linux", wanted(root, listings))


def command(folder=FOLDER, packages=LISTINGS):
    """The command that makes the files of `packages` in `folder`."""
    return "tools/nonos-mirror-folder --out " + folder + "".join(f" --only {p}" for p in sorted(packages))


# What a person reads after the files a full image lacks.
WHAT = "the languages of the Terminal ship on the stick"
WITHOUT = "or build without them: tools/nonos-full --without-languages"


def lines(root, folder=FOLDER, listings=LISTINGS, what=WHAT, without=WITHOUT):
    """What a person reads when the folder lacks a file: each file and why,
    then the command that makes them and `without`; [] when every file holds
    its pin."""
    bad = problems(root, folder, listings)
    if not bad:
        return []
    out = [f"{f.package}: {folder}/linux/{f.name}: {why}" for f, why in bad]
    out.append(f"{what}; make them with: " + command(folder, {f.package for f, _ in bad}))
    out.append(without)
    return out


def lay(root, folder=FOLDER, tree=TREE, listings=LISTINGS):
    """The tree of the bundle: a link to each file of `listings`, made new.
    The caller has held the folder to its pins (problems)."""
    root = Path(root)
    at = root / tree
    shutil.rmtree(at, ignore_errors=True)
    at.mkdir(parents=True)
    for f in wanted(root, listings):
        src = root / folder / "linux" / f.name
        try:
            os.link(src, at / f.name)
        except OSError:
            shutil.copyfile(src, at / f.name)
    return at


def spec(tree=TREE):
    """The --toolchain word that lays `tree` as the bundle `linux`."""
    return f"{BUNDLE}={tree}"


# What each listing is to a person, and the words of the Terminal that run it
# (capsule_terminal command/builtin/language.rs).
SAID = {
    "gcc": ("C and C++ (GCC)", "cc, gcc, make"),
    "clang23": ("C and C++ (Clang)", "clang"),
    "go": ("Go", "go"),
    "rust": ("Rust", "cargo, rustc"),
    "nodejs": ("JavaScript (Node.js)", "node, npm, npx"),
    "python3": ("Python 3", "python, python3"),
}


def languages(root):
    """(listing, what it is, its words, version, image bytes) of each
    language the stick carries, from its pin under nonos-data/market/images."""
    out = []
    for p in LISTINGS:
        entry = json.loads((Path(root) / f"nonos-data/market/images/linux.nonos-image-{p}.json").read_text())
        what, words = SAID[p]
        out.append((p, what, words, entry["version"], entry["image_size"]))
    return out


# What making each image costs on a build host of 4 cores, each built from
# Alpine v3.25 fetched over the network and its own build reproducing its pin:
# (minutes, MB on disk while it is made: the image and the Alpine packages it
# is built from, kept in the folder's cache; for Rust also the ripgrep source
# it ships). All six: about 36 min and 1.2 GB.
MAKING = {
    "gcc": (4, 156),
    "python3": (1, 42),
    "nodejs": (1, 60),
    "go": (14, 206),
    "rust": (9, 455),
    "clang23": (7, 304),
}


def room_mb(root, folder=FOLDER):
    """The MB the language images take on this machine during a build, from
    the sizes their pins name: the making of each one `folder` lacks or holds
    at another size, and the copies a build lays of every image, its pack in
    the seal's work and the tools region of the stick. Sizes only, so it reads
    no image; the doctor stage holds each to its pin."""
    files = wanted(root)
    at = Path(root) / folder / "linux"
    lacking = {f.package for f in files if not ((at / f.name).is_file() and (at / f.name).stat().st_size == f.size)}
    laid = 2 * sum(f.size for f in files)
    return sum(MAKING[p][1] for p in lacking) + -(-laid // 1_000_000)
