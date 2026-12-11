# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Which driver capsules the image of one build profile carries.

The image takes every capsule of tools/nix/capsules.json whose feature the
kernel enables (`shipped` in tools/nix/image.nix). The kernel features are
the closure, through the [features] table of Cargo.toml, of the `kernel`
list the profile names in tools/nix/config.nix, less its `drop` list.
"""
import json
import os
import re
import tomllib


def profile_roots(root, profile):
    """The kernel features a profile names, and the names its drop list holds."""
    text = open(os.path.join(root, "tools/nix/config.nix"), encoding="utf-8").read()
    body = re.search(r"\n    " + re.escape(profile) + r" = \{(.*?)\n    \};", text, re.S)
    if not body:
        raise SystemExit(f"matrix_check: no profile {profile} in tools/nix/config.nix")
    kernel = re.search(r"kernel = \[([^\]]*)\]", body.group(1))
    drop = re.search(r"drop = ([^;]*);", body.group(1))
    dropped = set()
    for name in re.findall(r"[A-Za-z]+Features", drop.group(1) if drop else ""):
        listed = re.search(r"\n  " + name + r" = \[([^\]]*)\]", text)
        dropped |= set(re.findall(r'"([^"]+)"', listed.group(1))) if listed else set()
    return re.findall(r'"([^"]+)"', kernel.group(1)), dropped


def enabled(root, profile):
    """Every kernel feature the profile turns on."""
    with open(os.path.join(root, "Cargo.toml"), "rb") as f:
        table = tomllib.load(f)["features"]
    roots, dropped = profile_roots(root, profile)
    seen, todo = set(), list(roots)
    while todo:
        name = todo.pop()
        if name in seen or name in dropped:
            continue
        seen.add(name)
        todo += [d for d in table.get(name, []) if "/" not in d and ":" not in d]
    return seen


def carried(root, profile):
    """{capsule directory name: whether the profile image carries it}."""
    on = enabled(root, profile)
    with open(os.path.join(root, "tools/nix/capsules.json"), encoding="utf-8") as f:
        catalogue = json.load(f)
    return {os.path.basename(c["dir"]): c["feature"] in on for c in catalogue}
