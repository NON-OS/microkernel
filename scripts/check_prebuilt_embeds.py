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
"""Every tool the kernel embeds is there under the prebuilt set of the flake.

src/userspace/tool_capsules/apps.rs include_bytes each tool from
target/upstream-<bin>/bin/<bin>. A lane that sets NONOS_CAPSULE_BINS takes
the binary of each capsule from the set of the flake instead, so make builds no file
at that path. nonos-mk/capsule.mk lists each such tool in
NONOS_PREBUILT_EMBEDS, and nonos_kernel_build (mk/20-build.mk) copies the
flake binary there first: the bytes the seal enrolled are the bytes the
kernel embeds. This holds every embedded path to a capsule whose prebuilt
binary is that upstream build, and the copy to the kernel build.

    scripts/check_prebuilt_embeds.py              the tree
    scripts/check_prebuilt_embeds.py --self-test  each rule bites
"""

import glob
import re
import sys

REGISTRY = "src/userspace/tool_capsules/apps.rs"
DEV_TOOLS = "src/userspace/tool_capsules/dev_tools.rs"
LANG_TESTS = "src/userspace/tool_capsules/lang_tests.rs"
COMPILED_TESTS = "src/userspace/tool_capsules/compiled_tests.rs"
TEMPLATE = "nonos-mk/capsule.mk"
BUILD = "mk/20-build.mk"
EMBEDDED = re.compile(r'"\.\./\.\./\.\./target/upstream-([\w-]+)/bin/([\w-]+)"')


def expand(value, text):
    """`value` with each $(NAME) the same file sets replaced by its value, and
    any other, such as the suffix of a variant left unset, by nothing."""
    for _ in range(8):
        def one(m):
            v = re.search(rf"^{re.escape(m.group(1))}\s*:?=\s*(.*)$", text, re.M)
            return v.group(1).strip() if v else ""
        value = re.sub(r"\$\((\w+)\)", one, value)
    return value


def capsules():
    """Each Capsule.mk bin name and prebuilt path, as make expands it."""
    out = {}
    for path in glob.glob("userland/*/Capsule.mk"):
        text = open(path).read()
        name = re.search(r"^CAPSULE_BIN_NAME\s*:=\s*(\S+)", text, re.M)
        pre = re.search(r"^CAPSULE_PREBUILT_BIN\s*:=\s*(\S+)", text, re.M)
        if name:
            out[name.group(1)] = (path, expand(pre.group(1), text) if pre else "")
    return out


def problems(registry, capsule_map, template, build):
    bad = []
    for d, b in EMBEDDED.findall(registry):
        if d != b:
            bad.append(f"{REGISTRY} embeds target/upstream-{d}/bin/{b}: the directory is not the bin")
            continue
        path, pre = capsule_map.get(b, ("", ""))
        if not path:
            bad.append(f"{REGISTRY} embeds {b}, which no Capsule.mk names as CAPSULE_BIN_NAME")
        elif "upstream-" not in pre:
            bad.append(f"{path}: {b} is embedded, but its CAPSULE_PREBUILT_BIN is not an upstream build")
    if "NONOS_PREBUILT_EMBEDS := $(NONOS_PREBUILT_EMBEDS)" not in template:
        bad.append(f"{TEMPLATE} lists no embedded tool in NONOS_PREBUILT_EMBEDS")
    kernel = build.split("define nonos_kernel_build", 1)[-1].split("endef", 1)[0]
    if "NONOS_PREBUILT_EMBEDS" not in kernel:
        bad.append(f"{BUILD}: nonos_kernel_build does not copy NONOS_PREBUILT_EMBEDS before the kernel")
    return bad


def self_test():
    reg = '"../../../target/upstream-tokei/bin/tokei"'
    good = {"tokei": ("userland/capsule_tokei/Capsule.mk", "target/upstream-tokei/bin/tokei")}
    tpl, mk = "NONOS_PREBUILT_EMBEDS := $(NONOS_PREBUILT_EMBEDS) x", "define nonos_kernel_build\n$(NONOS_PREBUILT_EMBEDS)\nendef"
    cases = [
        (problems(reg, good, tpl, mk), 0),
        (problems(reg, {}, tpl, mk), 1),
        (problems(reg, {"tokei": ("p", "userland/x/tokei")}, tpl, mk), 1),
        (problems(reg, good, "", mk), 1),
        (problems(reg, good, tpl, "define nonos_kernel_build\nendef"), 1),
        (problems('"../../../target/upstream-a/bin/b"', good, tpl, mk), 1),
    ]
    if expand("$(OUT)/bin/x", "OUT := target/upstream-x$(SUFFIX)\n") != "target/upstream-x/bin/x":
        sys.exit("prebuilt-embeds: self-test, a variable the file sets is not expanded")
    for i, (got, want) in enumerate(cases):
        if len(got) != want:
            sys.exit(f"prebuilt-embeds: self-test case {i} found {got}, wanted {want} problem(s)")
    print(f"prebuilt-embeds: self-test, {len(cases)} cases bite")


def main():
    if "--self-test" in sys.argv:
        return self_test()
    registry = open(REGISTRY).read() + open(DEV_TOOLS).read() + open(LANG_TESTS).read()
    registry += open(COMPILED_TESTS).read()
    bad = problems(registry, capsules(), open(TEMPLATE).read(), open(BUILD).read())
    for b in bad:
        print(f"prebuilt-embeds: {b}", file=sys.stderr)
    if bad:
        sys.exit(1)
    n = len(EMBEDDED.findall(registry))
    print(f"prebuilt-embeds: the {n} embedded tools are copied from the flake's set before the kernel builds")


if __name__ == "__main__":
    main()
