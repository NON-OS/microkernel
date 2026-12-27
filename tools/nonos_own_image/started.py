# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Whether a boot log is a start of the very choice in .nonos-config.

The kernel prints `[IMAGE] features <count> sha256 <digest>` once at boot:
the digest of the features of the [features] table of Cargo.toml it was
built with (build_features_digest.rs). This computes the same digest from
the choice, the features make image builds closed over Cargo.toml, and
holds the log to it; and no capsule of the catalogue the choice leaves out
may be spawned. A driver whose device is absent, or an app nobody opened,
does not spawn, so the digest, not the spawns, says the choice is whole."""

import hashlib
import json
import re
from pathlib import Path

from . import guards

LINE = re.compile(r"\[IMAGE\] features (\d+) sha256 ([0-9a-f]{64})")
SPAWN = re.compile(r"\[SPAWN\] name=(\S+) pid=")
NUMBERED = re.compile(r"\d+$")


def enabled(root, features):
    """The features of the table a build of `features` turns on, sorted."""
    table = guards.table_of(root)
    return sorted(n for n in guards.closure(root, features) if n in table)


def digest(names):
    """The digest the kernel prints for these enabled features."""
    return hashlib.sha256("".join(n + "\n" for n in sorted(names)).encode()).hexdigest()


def handles(root, features=None):
    """The spawn names the capsules of `features` may take, or those of
    every capsule of the catalogue with none, numbered ones without their
    number."""
    on = None if features is None else set(guards.closure(root, features))
    rows = json.loads((Path(root) / "tools" / "nix" / "capsules.json").read_text(encoding="utf-8"))
    names = set()
    for row in rows:
        if on is None or row["feature"] in on:
            names.add(NUMBERED.sub("", row["handle"]))
            names.update(NUMBERED.sub("", e.split(":")[2]) for e in (row["instance_endpoints"] or "").split()
                         if e.startswith("service:"))
    return names


def started(root, features, log):
    """The lines that say `log` is not a start of `features`; [] when it is."""
    found = LINE.findall(log)
    if not found:
        return ["the log has no [IMAGE] line: boot the image make image built, or build it again with this tree"]
    count, seen = found[-1]
    names = enabled(root, features)
    if (int(count), seen) != (len(names), digest(names)):
        return [f"the image that started was built with {count} features, not the {len(names)} of this choice: "
                "run make image again, then boot it"]
    chosen, catalogue = handles(root, features), handles(root)
    strays = sorted({n for n in SPAWN.findall(log) if NUMBERED.sub("", n) in catalogue - chosen})
    return [f"{n} was spawned, and the choice carries no capsule of that name: report the log" for n in strays]
