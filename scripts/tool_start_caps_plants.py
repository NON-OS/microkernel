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
the release catalogue. A gate read where none holds: one in a block
comment, in a string of a doc attribute, on a sibling match arm or on a
parameter. A caps line of a Capsule.mk in a form not read (override,
export, ::=, !=, define, an include, a continued line). The release strip
reverted: its body, its cfg, its module line, its tie to start_caps.rs, a
start route or a bound asking past it, or a `requested_caps` in another
form (a field init shorthand, a space before the colon, an OR after the
call, a struct update). The strip of the install mask reverted."""

from pathlib import Path

from tool_entries import TOOL_LISTS, load
from tool_release_mask import MASK

START = f"{TOOL_LISTS}/start_caps.rs"
BOX, AGENT_MK = f"{TOOL_LISTS}/box_cap.rs", "userland/tool_agent/Capsule.mk"
AGENT = '#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-agent"))]'
MOD = f"{TOOL_LISTS}/mod.rs"
CC = '#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-cc-test"))]'
GO = CC.replace("cc-test", "go-test")
RUBY = '"ruby-test",\n            super::spec::SANDBOX_CAPS'
NOT_DEV = '    #[cfg(not(feature = "nonos-dev-attest"))]\n    tools'
EVERY = ("{\n        let mut tools = tools;\n        for t in tools.iter_mut() {\n            t.caps |= "
         "crate::capabilities::Capability::ProcessSpawn.bit();\n        }\n        tools\n    }")
PAIR = "Capability::LocalSign.bit() | Capability::ProcessSpawn.bit()"
REQ = "CAPSULE_REQUIRED_CAPS      := 0x59"
FN = "pub(super) fn configure_embedded(tools: Vec<ToolCapsule>)"
ARM = ("match 0 {\n        #[cfg(feature = \"nonos-dev-attest\")]\n        1 => tools,\n        _ => "
       + EVERY + "\n    }")
FORMS = ["override CAPSULE_OPTIONAL_CAPS := 0x100000000000", "export CAPSULE_OPTIONAL_CAPS = 0x100000000000",
       "CAPSULE_OPTIONAL_CAPS ::= 0x100000000000", "CAPSULE_OPTIONAL_CAPS != printf 0x100000000000",
       "define CAPSULE_OPTIONAL_CAPS\n0x100000000000\nendef", "include userland/capsule_cc_test/caps.mk",
       "CAPSULE_OPTIONAL_CAPS := \\\n0x100000000000"]
SPEC = "super::release_strip::start_request(self.caps)"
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
    (BOX, "    Capability::ProcessSpawn.bit()", "    " + PAIR),
    (BOX, "/// ProcessSpawn.", "const X: u64 = Capability::LocalSign.bit();\n/// ProcessSpawn."),
    (MOD, AGENT + "\nmod box_cap;", "mod box_cap;"),
    (f"{TOOL_LISTS}/dev_tools.rs", AGENT, '#[cfg(feature = "nonos-capsule-agent")]'),
    (f"{TOOL_LISTS}/dev_tools.rs", "super::box_cap::tool_box_cap()", "super::box_cap::tool_box_cap() | (1 << 33)"),
    (f"{TOOL_LISTS}/lang_tests.rs", RUBY, RUBY + " | super::box_cap::tool_box_cap()"),
    (AGENT_MK, "CAPSULE_DEV_OPTIONAL_CAPS  := 0x100000000000", "CAPSULE_DEV_OPTIONAL_CAPS  := 0x100200000000"),
    (AGENT_MK, "CAPSULE_REQUIRED_CAPS      := 0x59", "CAPSULE_REQUIRED_CAPS      := 0x100000000059"),
    (MOD, '    feature = "nonos-dev-attest",\n    any(\n        feature = "nonos-capsule-cc-test"',
     '    any(\n        feature = "nonos-capsule-cc-test"'),
    ("userland/capsule_cc_test/Capsule.mk", REQ, "CAPSULE_REQUIRED_CAPS      := 0x100200000059"),
    ("userland/capsule_cc_test/Capsule.mk", REQ, "CAPSULE_REQUIRED_CAPS      := 0x100200000059 # x"),
    ("userland/capsule_cc_test/Capsule.mk", REQ, REQ + "\nCAPSULE_OPTIONAL_CAPS += $(EXTRA_CAPS)"),
    ("userland/capsule_rustc_test/Capsule.mk", "CAPSULE_CAPS_CEILING       := 0x159", "CAPSULE_CAPS_CEILING       := 0x200000159"),
    ("userland/capsule_go_test/Capsule.mk", REQ, "CAPSULE_REQUIRED_CAPS      := 0x100200000059"),
    (f"{TOOL_LISTS}/lang_tests.rs", GO, '#[cfg(feature = "nonos-capsule-go-test")]'),
    ("userland/capsule_cc_test/Capsule.mk", "CAPSULE_DEV_OPTIONAL_CAPS  := 0x100200000000", ""),
    (f"{TOOL_LISTS}/dev_tools.rs", NOT_DEV, NOT_DEV[:-5] + '/* #[cfg(feature = "nonos-dev-attest")] */\n    '
     + EVERY),
    (f"{TOOL_LISTS}/dev_tools.rs", NOT_DEV, NOT_DEV[:-5] + '#[doc = r#"#[cfg(feature = "nonos-dev-attest")]"#]\n    '
     + EVERY),
    (f"{TOOL_LISTS}/dev_tools.rs", NOT_DEV, NOT_DEV[:-5] + ARM),
    (f"{TOOL_LISTS}/dev_tools.rs", FN, FN.replace("(tools", '(#[cfg(feature = "nonos-dev-attest")] _x: u8, tools'),
     (NOT_DEV, NOT_DEV[:-5] + EVERY)),
    *[("userland/capsule_cc_test/Capsule.mk", REQ, REQ + "\n" + line) for line in FORMS],
    (f"{TOOL_LISTS}/spec.rs", SPEC, "self.caps"),
    (f"{TOOL_LISTS}/run.rs", "super::release_strip::start_request(tool.caps)", "tool.caps"),
    (f"{TOOL_LISTS}/model_fetch/spawn.rs", "super::super::release_strip::start_request(CAPS)", "CAPS"),
    (f"{TOOL_LISTS}/release_strip.rs", "| Capability::ProcessSpawn.bit()", ""),
    (f"{TOOL_LISTS}/release_strip.rs", 'cfg!(feature = "nonos-dev-attest")', "true"),
    (f"{TOOL_LISTS}/release_strip.rs", "/// The bits", "pub(crate) const G: u64 = Capability::LocalSign.bit();\n/// The bits"),
    (MOD, "pub(crate) mod release_strip;", '#[cfg(feature = "nonos-dev-attest")]\npub(crate) mod release_strip;'),
    (f"{TOOL_LISTS}/linux_terminal.rs", "use ", "const _S: u8 = S { requested_caps: 0 }; use "),
    (f"{TOOL_LISTS}/linux_terminal.rs", "use ", "const _S: S = S { requested_caps }; use "),
    (f"{TOOL_LISTS}/linux_terminal.rs", "use ", "const _S: S = S { requested_caps : 0 }; use "),
    (f"{TOOL_LISTS}/run.rs", "super::model_fetch::REQUEST", "super::model_fetch::CAPS"),
    (f"{TOOL_LISTS}/model_fetch/spawn.rs", "u64 = super::super::release_strip::start_request(CAPS);", "u64 = CAPS;"),
    (START, "const _: () = assert!", "const _: () = core::hint::black_box"),
    (f"{TOOL_LISTS}/linux_terminal.rs", "use ",
     "const _S: S = S { requested_caps: super::release_strip::start_request(0) | EXTRA }; use "),
    (f"{TOOL_LISTS}/spec.rs", 'debug_tag: b"",', 'debug_tag: b"",\n            ..super::spec_base()'),
    (MASK, "!start_request(u64::MAX)", "LOCAL_SIGN"),
    (MASK, "!start_request(u64::MAX)", "start_request(u64::MAX)"),
    (MASK, "if tool_namespace {", "if tool_namespace && tree {"),
    (MASK, "return release;", "return 0;"),
    (MASK, "sign | spawn | release", "sign | spawn"),
    ("tools/nix/capsules.json", '"0x159",\n  "version": "0.1.0",\n  "serial": "1",\n  "metadata": "clang',
     '"0x100000000159",\n  "version": "0.1.0",\n  "serial": "1",\n  "metadata": "clang'),
    ("tools/nix/capsules.json", '"0x100",\n  "caps_ceiling": "0x159",\n  "version": "0.1.0",\n  "serial": "1",\n  "metadata": "the go',
     '"0x200000100",\n  "caps_ceiling": "0x159",\n  "version": "0.1.0",\n  "serial": "1",\n  "metadata": "the go'),
]


def self_test(root: Path, problems) -> int:
    clean = load(root)
    assert not problems(clean), problems(clean)
    for path, old, new, *also in PLANTS:
        text = clean[path]
        for was, now in [(old, new), *also]:
            assert was in text, f"the plant on {path} no longer applies: {was}"
            text = text.replace(was, now, 1)
        found = problems({**clean, path: text})
        assert found, f"a plant on {path} was not caught: {new or 'removed'}"
    print(f"tool-start-caps: self-test passed, {len(PLANTS)} plants caught")
    return 0
