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
"""check_tool_start_caps self-test: the real tree passes, and each plant,
one change to a copy of it, is caught: an entry that reaches LocalSign or
ProcessSpawn outside a nonos-dev-attest gate or other than through
tool_start_caps, a block of a tool list that grants either bit under no gate
or a not() of it, the bits written as a literal, a shift or a const, a
tool_start_caps that is not the pair or a module with no gate, and the bits
in a release field of a Capsule.mk, after a comment or as no number, or of
the release catalogue."""

from pathlib import Path

from tool_entries import TOOL_LISTS, load

START = f"{TOOL_LISTS}/start_caps.rs"
MOD = f"{TOOL_LISTS}/mod.rs"
CC = '#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-cc-test"))]'
RUBY = '"ruby-test",\n            super::spec::SANDBOX_CAPS'
NOT_DEV = '    #[cfg(not(feature = "nonos-dev-attest"))]\n    tools'
EVERY = ("{\n        let mut tools = tools;\n        for t in tools.iter_mut() {\n            t.caps |= "
         "crate::capabilities::Capability::ProcessSpawn.bit();\n        }\n        tools\n    }")
PAIR = "Capability::LocalSign.bit() | Capability::ProcessSpawn.bit()"
REQ = "CAPSULE_REQUIRED_CAPS      := 0x59"
PLANTS = [
    (f"{TOOL_LISTS}/lang_tests.rs", CC, '#[cfg(feature = "nonos-capsule-cc-test")]'),
    (f"{TOOL_LISTS}/lang_tests.rs", CC + "\n", ""),
    (f"{TOOL_LISTS}/lang_tests.rs", CC, CC.replace('feature = "nonos-dev-attest"', 'not(feature = "nonos-dev-attest")')),
    (f"{TOOL_LISTS}/lang_tests.rs", CC, CC.replace("all(", "any(")),
    (f"{TOOL_LISTS}/lang_tests.rs", "| tool_start_caps()", "| 0x200000000"),
    (f"{TOOL_LISTS}/lang_tests.rs", RUBY, RUBY + " | (1 << 44)"),
    (f"{TOOL_LISTS}/lang_tests.rs", RUBY, RUBY + " | crate::security::local_build::start_rule::LOCAL_SIGN"),
    (f"{TOOL_LISTS}/lang_tests.rs", "| tool_start_caps()", "| Capability::LocalSign.bit()"),
    (f"{TOOL_LISTS}/dev_tools.rs", "SANDBOX_CAPS", "SANDBOX_CAPS | crate::capabilities::Capability::LocalSign.bit()"),
    (f"{TOOL_LISTS}/dev_tools.rs", '    #[cfg(feature = "nonos-dev-attest")]\n    {', "    {"),
    (f"{TOOL_LISTS}/dev_tools.rs", NOT_DEV, NOT_DEV[:-5] + EVERY),
    (START, PAIR, PAIR + " | Capability::Debug.bit()"),
    (MOD, '    feature = "nonos-dev-attest",\n    any(feature = "nonos-capsule-cc-test"',
     '    any(feature = "nonos-capsule-cc-test"'),
    ("userland/capsule_cc_test/Capsule.mk", REQ, "CAPSULE_REQUIRED_CAPS      := 0x100200000059"),
    ("userland/capsule_cc_test/Capsule.mk", REQ, "CAPSULE_REQUIRED_CAPS      := 0x100200000059 # x"),
    ("userland/capsule_cc_test/Capsule.mk", REQ, REQ + "\nCAPSULE_OPTIONAL_CAPS += $(EXTRA_CAPS)"),
    ("userland/capsule_rustc_test/Capsule.mk", "CAPSULE_CAPS_CEILING       := 0x159", "CAPSULE_CAPS_CEILING       := 0x200000159"),
    ("userland/capsule_cc_test/Capsule.mk", "CAPSULE_DEV_OPTIONAL_CAPS  := 0x100200000000", ""),
    ("tools/nix/capsules.json", '"0x159",\n  "version": "0.1.0",\n  "serial": "1",\n  "metadata": "clang',
     '"0x100000000159",\n  "version": "0.1.0",\n  "serial": "1",\n  "metadata": "clang'),
]


def self_test(root: Path, problems) -> int:
    clean = load(root)
    assert not problems(clean), problems(clean)
    for path, old, new in PLANTS:
        assert old in clean[path], f"the plant on {path} no longer applies: {old}"
        found = problems({**clean, path: clean[path].replace(old, new, 1)})
        assert found, f"a plant on {path} was not caught: {new or 'removed'}"
    print(f"tool-start-caps: self-test passed, {len(PLANTS)} plants caught")
    return 0
