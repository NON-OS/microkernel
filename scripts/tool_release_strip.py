#!/usr/bin/env python3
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
"""The release strip of a tool start, pinned for check_tool_start_caps.py
(ADR 0006, the entry page of the plan). release_strip.rs takes LocalSign and
ProcessSpawn from what every tool start asks on a kernel without
nonos-dev-attest; each spawn request of the tool tree is formed by
start_request (spec.rs, which every registry entry takes, and the model
fetcher), and the MkToolRun bound of an entry and of the model fetcher
weighs the same request. Every `requested_caps` the tool tree names, in any
form (a field, a field init shorthand, a binding), must be such a request,
the value of its field exactly the call with nothing after it, and no
literal of the tool tree takes fields by a struct update (`..base`). These
read text, a second line behind the strip of the install mask
(tool_release_mask.py).
The module is built in every kernel and names each bit once, and the
development pair of start_caps.rs is held equal to it when built. Each pin is
read whatever its layout."""

import re

from tool_code import flat
from tool_entries import TOOL_LISTS
from tool_gates import BIT_NAMES

STRIP = f"{TOOL_LISTS}/release_strip.rs"
CALL = "release_strip::start_request("
PINS = {
    STRIP: ["pub(crate) const RELEASE_STRIPPED: u64 = Capability::LocalSign.bit() | Capability::ProcessSpawn.bit();",
            "pub(crate) const fn strip(caps: u64, dev: bool) -> u64 { if dev { caps } else { caps & !RELEASE_STRIPPED } }",
            'pub(crate) const fn start_request(caps: u64) -> u64 { strip(caps, cfg!(feature = "nonos-dev-attest")) }'],
    f"{TOOL_LISTS}/spec.rs": [f"requested_caps: super::{CALL}self.caps),"],
    f"{TOOL_LISTS}/model_fetch/spawn.rs": [f"requested_caps: super::super::{CALL}CAPS),",
                                           f"pub(in super::super) const REQUEST: u64 = super::super::{CALL}CAPS);"],
    f"{TOOL_LISTS}/run.rs": [f"super::bound::check(tool.manifest, super::{CALL}tool.caps), name)?;",
                             "super::bound::check(super::model_fetch::MANIFEST, super::model_fetch::REQUEST, name)?;"],
    f"{TOOL_LISTS}/start_caps.rs": ["const _: () = assert!(tool_start_caps() == super::release_strip::RELEASE_STRIPPED);"],
    f"{TOOL_LISTS}/mod.rs": ["mod registry; pub(crate) mod release_strip; mod run;"],
}
ASK = re.compile(r"requested_caps(?!:\s*(?:super::)+release_strip::start_request\()")
CALLED = re.compile(r"requested_caps:\s*(?:super::)+release_strip::start_request\(")
UPDATE = re.compile(r"[{,]\s*\.\.(?=\s*[A-Za-z_(])")


def after_call(text: str, at: int) -> str:
    """What follows the parenthesis that closes the call opened just before
    `at`."""
    depth = 1
    while at < len(text) and depth:
        depth += {"(": 1, ")": -1}.get(text[at], 0)
        at += 1
    return text[at:]


def closer(text: str, at: int) -> str:
    """The bracket that closes the innermost group around `at`."""
    depth = 0
    for c in text[at:]:
        depth += {"(": 1, "[": 1, "{": 1}.get(c, 0)
        if c in ")]}":
            if not depth:
                return c
            depth -= 1
    return ""


def strip_problems(tree: dict) -> list:
    """Each pin gone, and each `requested_caps` of the tool tree that is not
    a field set by start_request."""
    out = []
    for path, pins in PINS.items():
        text = flat(tree.get(path, ""))
        out += [f"{path}: the release strip pin is gone: {pin}" for pin in pins if pin not in text]
    for path in sorted(p for p in tree if p.startswith(TOOL_LISTS + "/")):
        if path == STRIP and len(BIT_NAMES.findall(flat(tree[path]))) != 2:
            out.append(f"{path}: names LocalSign or ProcessSpawn past the strip")
        text = flat(tree[path])
        if ASK.search(text) or any(not re.match(r"\s*[,}]", after_call(text, m.end()))
                                   for m in CALLED.finditer(text)):
            out.append(f"{path}: a tool start asks other than through start_request")
        if any(closer(text, m.end()) == "}" for m in UPDATE.finditer(text)):
            out.append(f"{path}: a struct update, which could carry requested_caps past the strip")
    return out
