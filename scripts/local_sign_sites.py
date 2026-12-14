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
"""The holders of LocalSign (bit 33) that cap_audit_local_sign.py lists,
and the files of src/ that may name the bit without granting it, held apart
from the audit so each list reads on its own (ADR 0006, the entry page of
the plan)."""

import re

KIND = "src/security/local_build/holder_kind.rs"
# Holder kind: (spawn site that grants the bit, Capsule.mk, release slug or None).
KINDS = {
    "LinuxInstall": ("src/userspace/capsule_linux/roles.rs", "userland/capsule_linux/Capsule.mk", "linux"),
    "Terminal": ("src/userspace/capsule_terminal/spawn.rs", "userland/capsule_terminal/Capsule.mk", None),
    "SpawnProof": ("src/userspace/capsule_spawn_proof/spawn.rs",
                   "userland/capsule_spawn_proof/Capsule.mk", "spawn-proof"),
}
# Registered tool: its Capsule.mk; the site is tool_start_caps. The one list
# of them: check_tool_start_caps.py reads it too.
TOOLS = {
    "tool.cc-test": "userland/capsule_cc_test/Capsule.mk",
    "tool.rustc-test": "userland/capsule_rustc_test/Capsule.mk",
    "tool.go-test": "userland/capsule_go_test/Capsule.mk",
}
START = "src/userspace/tool_capsules/start_caps.rs"
# Development catalogue rows whose seal adds the bit: Terminal and the tools.
DEV_ROWS = {"terminal"} | {name.removeprefix("tool.") for name in TOOLS}
# Files that read the bit of a caller, define or export its const, or clear
# it in the mask of the install words or a release tool start
# (release_strip.rs, pinned), and grant it to no one.
LB = "src/security/local_build"
READERS = {f"{LB}/start_check.rs", f"{LB}/start_rule.rs", f"{LB}/rules_admit.rs", f"{LB}/rules.rs",
           f"{LB}/sign_mask.rs", "src/syscall/caps/checks/install_status.rs", "src/syscall/caps/checks/system.rs",
           "src/userspace/tool_capsules/release_strip.rs"}
NAMED = re.compile(r"Capability::LocalSign\b|\bLocalSign\.bit\(\)|Self::LocalSign\b|\bLOCAL_SIGN\b|<<\s*33\b")
