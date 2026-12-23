# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""SC-4: the artifact tree of the image, rebuilt by a second machine to the
same bytes.

The sealed image differs from one seal to the next by design: the seal draws
fresh randomness and signs. What two machines must agree on is the artifact
tree the image is sealed from (tools/nix/artifacts.nix). Each builder runs
`nix build .#PROFILE` at the commit and hands over the nonos-build.json it
wrote; the two agree when they resolved the same configuration and name the
same files with the same sha256. Only `config` and `artifacts` are compared:
`host` holds the store paths of each machine's toolchains and is expected to
differ. The tree here is first held to its own manifest, so the compare is
of the files the image was built from."""

import json
import os
import re
import sys

from .step import BLOCKED, FAILED, PASSED, Result

MANIFEST = "nonos-build.json"
SHORT = re.compile(r"[0-9a-f]{7,40}\Z")
# The most differing files a verdict names; the rest are counted.
SHOWN = 5


class RebuiltError(ValueError):
    pass


def manifest_of(text, where):
    """The parts of a nonos-build.json the compare reads, or RebuiltError."""
    try:
        m = json.loads(text)
    except ValueError as e:
        raise RebuiltError(f"{where}: not JSON ({e})")
    if not isinstance(m, dict) or m.get("format") != "nonos-build/1":
        raise RebuiltError(f"{where}: not a nonos-build/1 manifest")
    if not isinstance(m.get("config"), dict):
        raise RebuiltError(f"{where}: no config")
    arts = m.get("artifacts")
    if not isinstance(arts, dict) or not arts or not all(isinstance(v, str) for v in arts.values()):
        raise RebuiltError(f"{where}: no artifacts")
    return m


def differences(a, b):
    """The lines that say how manifest B differs from A; [] when they agree."""
    lines = []
    if a["config"] != b["config"]:
        keys = sorted(k for k in set(a["config"]) | set(b["config"]) if a["config"].get(k) != b["config"].get(k))
        lines.append("config differs at " + ", ".join(keys))
    files = sorted(k for k in set(a["artifacts"]) | set(b["artifacts"])
                   if a["artifacts"].get(k) != b["artifacts"].get(k))
    for k in files[:SHOWN]:
        if k not in b["artifacts"]:
            lines.append(f"{k}: only in this build")
        elif k not in a["artifacts"]:
            lines.append(f"{k}: only in the rebuild")
        else:
            lines.append(f"{k}: sha256 differs")
    if len(files) > SHOWN:
        lines.append(f"and {len(files) - SHOWN} more files differ")
    return lines


def of_commit(m, commit):
    """The manifest was built at COMMIT (the full sha of HEAD): its commit
    is a clean short form of it."""
    rev = m["config"].get("commit")
    return isinstance(rev, str) and SHORT.match(rev) is not None and commit.startswith(rev)


def rebuilt(ctx):
    """The tree of this image against the manifest a second machine wrote.
    The manifest is read as it is given: this compares the files and hashes
    it names, and cannot show that the machine named with --rebuilder built
    them, so the verdict says who is taken to have, and a manifest that is
    this build's own file is refused. In a live run the tree must be a
    release's, its kernel and loader built."""
    if not getattr(ctx.opts, "rebuilt", None):
        return Result(BLOCKED, ["no --rebuilt: the nonos-build.json of nix build .#PROFILE on a second machine at this commit"])
    if not getattr(ctx.opts, "artifacts", None):
        return Result(BLOCKED, ["no --artifacts: the artifact tree the image was built from (nix build .#PROFILE)"])
    who = getattr(ctx.opts, "rebuilder", None)
    if not who:
        return Result(BLOCKED, ["no --rebuilder: the machine that built the rebuild, which its manifest cannot say"])
    if not ctx.commit:
        return Result(BLOCKED, ["no commit: both trees are held to the commit of the run"])
    tools = os.path.join(ctx.root, "tools")
    if tools not in sys.path:
        sys.path.insert(0, tools)
    from nonos_sbom.image import ImageBomError, check_manifest, check_release, check_tree
    mine = os.path.join(ctx.opts.artifacts, MANIFEST)
    try:
        if os.path.samefile(mine, ctx.opts.rebuilt):
            return Result(FAILED, [f"{ctx.opts.rebuilt}: this build's own manifest, not a rebuild"])
        with open(mine, encoding="utf-8") as f:
            here = manifest_of(f.read(), "this build")
        with open(ctx.opts.rebuilt, encoding="utf-8") as f:
            there = manifest_of(f.read(), "the rebuild")
        check_manifest(here)
        if getattr(ctx.opts, "live", False):
            check_release(here)
        check_tree(ctx.opts.artifacts, here)
    except OSError as e:
        return Result(FAILED, [f"{e.filename}: {e.strerror}"])
    except (RebuiltError, ImageBomError) as e:
        return Result(FAILED, [str(e)])
    for m, side in ((here, "this build"), (there, "the rebuild")):
        if not of_commit(m, ctx.commit):
            return Result(FAILED, [f"{side} is of commit {m['config'].get('commit')!r}, not {ctx.commit[:12]}"])
    diff = differences(here, there)
    if diff:
        return Result(FAILED, diff)
    return Result(PASSED, [f"the rebuild by {who} names the same {len(here['artifacts'])} files with the same sha256",
                           f"taken as given: that {who} built it, which no manifest shows"])
