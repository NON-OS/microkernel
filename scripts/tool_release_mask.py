#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The release strip in the mask of the install words, pinned for
check_tool_start_caps.py (ADR 0006, the release mask page of the plan). A
release manifest of a tool may still offer LocalSign (bit 33) or
ProcessSpawn (bit 44): the release catalogue offers libc-test ProcessSpawn
as optional, and an install that asks no tool start (MkCapsuleLoad) or a
grant inside the bound would give it. So on a kernel without
nonos-dev-attest sign_mask.rs clears the pair of release_strip.rs from the
caps, bound and declared word of every process of a tool namespace, on
every route and whoever started it. Each release tool row offering either
bit is listed, and the strip of the mask must be there."""

from tool_code import flat
from tool_entries import BITS, catalogue

MASK = "src/security/local_build/sign_mask.rs"
TOOL_NS = "systems.nonos.tool."
FIELDS = ("required_caps", "optional_caps", "caps_ceiling")
PINS = ["use crate::userspace::tool_capsules::release_strip::start_request;",
        "let release = if tool_namespace { !start_request(u64::MAX) } else { 0 };",
        "if tool == Some(StartedBy::Caller) { return release; }",
        "sign | spawn | release }"]


def offers(tree: dict) -> list:
    """(slug, bits) of each release row of a tool namespace whose manifest
    offers LocalSign or ProcessSpawn, in any caps field."""
    out = []
    for row in catalogue(tree):
        if str(row.get("namespace") or "").startswith(TOOL_NS):
            bits = 0
            for f in FIELDS:
                bits |= int(row.get(f) or "0", 16) & BITS
            if bits:
                out.append((row["slug"], bits))
    return out


def named(bits: int) -> str:
    return " and ".join(f"bit {b}" for b in (33, 44) if bits >> b & 1)


def mask_problems(tree: dict) -> list:
    """Each pin of the release strip of the mask that is gone, naming the
    release tool rows it guards."""
    text = flat(tree.get(MASK, ""))
    rows = ", ".join(f"{s} ({named(b)})" for s, b in offers(tree)) or "none"
    return [f"{MASK}: the install mask strip is gone ({pin}); release tool rows offering it: {rows}"
            for pin in PINS if pin not in text]
