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
"""cap_audit_local_sign self-test: the real tree passes, and each plant, one
more holder of LocalSign or one fewer in a copy of it, is caught: a fourth
holder kind, a third registered tool, a Capsule.mk (with a trailing comment
too) or a row of the release or development catalogue carrying the bit, a
file of src/ naming it by the enum, by the const or by a shift, a caps
line of a Capsule.mk in a form not read or an include, and a holder gone."""

TOOLS = "src/userspace/tool_capsules"
KIND = "src/security/local_build/holder_kind.rs"
EXTRA = "    /// A planted kind.\n    Planted,\n"
PLANTS = [
    (KIND, "    SpawnProof,\n", "    SpawnProof,\n" + EXTRA),
    (KIND, "    SpawnProof,\n", ""),
    (f"{TOOLS}/lang_tests.rs", "\"ruby-test\",\n            super::spec::SANDBOX_CAPS",
     "\"ruby-test\",\n            tool_start_caps() | super::spec::SANDBOX_CAPS"),
    (f"{TOOLS}/lang_tests.rs", "serial_debug_cap() | tool_start_caps()", "serial_debug_cap()"),
    ("userland/capsule_lua_test/Capsule.mk", "CAPSULE_OPTIONAL_CAPS", "CAPSULE_DEV_OPTIONAL_CAPS := 0x200000000\nCAPSULE_OPTIONAL_CAPS"),
    ("userland/capsule_rustc_test/Capsule.mk", "CAPSULE_DEV_OPTIONAL_CAPS  := 0x100200000000", ""),
    ("userland/capsule_go_test/Capsule.mk", "CAPSULE_DEV_OPTIONAL_CAPS  := 0x100200000000", ""),
    ("tools/nix/capsules.json", '"0x159",\n  "version": "0.1.0",\n  "serial": "1",\n  "metadata": "the go',
     '"0x200000159",\n  "version": "0.1.0",\n  "serial": "1",\n  "metadata": "the go'),
    ("userland/capsule_lua_test/Capsule.mk", "CAPSULE_OPTIONAL_CAPS",
     "CAPSULE_DEV_OPTIONAL_CAPS := 0x200000000 # dev seal\nCAPSULE_OPTIONAL_CAPS"),
    ("tools/nix/capsules.json", '"optional_caps": "0x100"', '"optional_caps": "0x200000100"'),
    ("tools/nix/capsules-dev.json", '"dev_optional_caps": "0x2000000000000"', '"dev_optional_caps": "0x2000200000000"'),
    ("tools/nix/capsules-dev.json", '"dev_optional_caps": "0x100200000000"', '"dev_optional_caps": ""'),
    ("src/userspace/capsule_desktop_shell/spawn.rs", "Capability::SpawnWindow.bit()",
     "Capability::SpawnWindow.bit() | Capability::LocalSign.bit()"),
    ("src/userspace/capsule_desktop_shell/spawn.rs", "Capability::SpawnWindow.bit()",
     "Capability::SpawnWindow.bit() | crate::security::local_build::start_rule::LOCAL_SIGN"),
    ("src/userspace/capsule_desktop_shell/spawn.rs", "Capability::SpawnWindow.bit()",
     "Capability::SpawnWindow.bit() | (1 << 33)"),
    ("src/userspace/capsule_terminal/spawn.rs", "Capability::LocalSign.bit() | ", ""),
    ("userland/capsule_lua_test/Capsule.mk", "CAPSULE_OPTIONAL_CAPS", "override CAPSULE_OPTIONAL_CAPS := 0x200000000\nCAPSULE_OPTIONAL_CAPS"),
    ("userland/capsule_lua_test/Capsule.mk", "include nonos-mk/capsule.mk", "include nonos-mk/capsule.mk\ninclude caps.mk"),
]


def self_test(clean: dict, holders) -> int:
    bad = [line for line in holders(clean) if line[0] == "!"]
    assert not bad, bad
    for path, old, new in PLANTS:
        assert old in clean[path], f"the plant on {path} no longer applies: {old}"
        found = holders({**clean, path: clean[path].replace(old, new, 1)})
        assert any(line[0] == "!" for line in found), f"a plant on {path} was not caught: {new or old}"
    print(f"cap-audit-local-sign: self-test passed, {len(PLANTS)} plants caught")
    return 0
