# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Where the development probe of the C library may be named (adr/0006,
the probe page), read over the text of the tree: the one --dev call of
tools/nonos-native-check, on the cc-test line of userland/nonos_llvm/build.sh,
and the dev list, the only files that may name the probe or the directory
it is built in. Every other file, a release image, capsule, seal or signing
list among them, names neither."""

import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PROBE = "nonos_dev_probe"
BUILD = "userland/nonos_llvm/build.sh"
# The dev list: the probe and its build, its one link, its check and the
# tests and pages that hold them.
DEV = {
    "userland/nonos_musl/overlay/dev/probe.c",
    "userland/nonos_musl/overlay/dev/nonos_dev_probe.h",
    "userland/nonos_musl/dev_probe.sh",
    "userland/nonos_musl/test/fake/probe_tests.c",
    "userland/nonos_musl/test/fake/reverts_probe.py",
    "userland/nonos_llvm/cc/CMakeLists.txt",
    "userland/nonos_llvm/cc/mark.c",
    "userland/capsule_cc_test/README.md",
    "tools/nonos-native-check",
    "tools/nonos_native_check/dev.sh",
    "tools/nonos_native_check/probe_cases.c",
    "tools/nonos_native_check/refuses_dev.sh",
    "tools/nonos_llvm/dev_probe_rules.py",
    "tools/nonos_llvm/runner_build.py",
    "tools/nonos_llvm/test_dev_probe.py",
    "tools/nonos_llvm/test_dev_probe_build.py",
    "tools/nonos_llvm/test_dev_probe_refuses.py",
}
# The rule and its tests, which spell calls in order to refuse them.
OWN = ("tools/nonos_llvm/dev_probe_rules.py", "tools/nonos_llvm/test_dev_probe.py",
       "tools/nonos_llvm/test_dev_probe_build.py", "tools/nonos_llvm/test_dev_probe_refuses.py",
       "tools/nonos_llvm/test_dev_probe_calls.py")
# The one call: the check named once in BUILD, then run on cc-test.
CHECK_SET = 'CHECK="$ROOT/tools/nonos-native-check"'
CC_TEST = re.compile(r'bash "\$CHECK" program x86_64 "\$B/bin/cc-test" "\$MUSL" --dev(?:\s|$)')
# --dev of other tools, each as its exact line: any other --dev word in
# code is a call of the check, however it is spelled.
OTHER = {
    ("tools/nonos-dev-floor-approve",
     'cmd = ["python3", str(ROOT / "tools/nonos-policy-approve"), "floor", "--dev",'),
    ("tools/nonos_policy/cli.py", 'p.add_argument("--dev", action="store_true",'),
    ("tools/nonos_policy/floor.py", "(--dev, which only `make dev-floor-approve` passes), and the loader logs it."),
}
WORD = re.compile(r"(?<![\w-])--dev(?![\w-])")
C_LIKE = (".c", ".h", ".cc", ".cpp", ".rs", ".go", ".java", ".js", ".ts")
# The directory the probe is built in: by the names of the library output
# anywhere, and by those of its own build in userland/nonos_musl.
MUSL_DEV = re.compile(r'(?:\$\{?(?:NONOS_)?MUSL\}?|nonos_musl)"?/dev(?![\w-])')
OUT_DEV = re.compile(r'(?:\$\{?(?:OUT|SRC|SYSROOT)\}?"?/|(?<![\w$/.-]))dev(?![\w-])'
                     r'(?!/(?:null|std|tty|zero|u?random|fd/))')


def tree(also=()):
    """Every file of the tree, tracked or new, that names the probe, --dev
    or a dev directory, and the paths of `also`, by path."""
    found = subprocess.run(["git", "grep", "-lzI", "--untracked", "-e", PROBE, "-e", "--dev", "-e", "dev/"],
                           cwd=ROOT, capture_output=True, check=True).stdout.decode().split("\0")
    files = {}
    for name in sorted(set(filter(None, found)) | set(also)):
        path = ROOT / name
        if path.is_file() and not path.is_symlink():
            files[name] = path.read_text(errors="replace")
    return files


def code_lines(path, text):
    """The lines of `text` a machine runs: whole comment lines dropped;
    prose and data (.md, .json) hold none."""
    if path.endswith((".md", ".json")):
        return []
    comment = ("//", "/*", "*") if path.endswith(C_LIKE) else ("#",)
    return [line.strip() for line in text.splitlines()
            if line.strip() and not line.strip().startswith(comment)]


def dev_calls(files):
    """(path, line), once per --dev word, of every call of the check: each
    --dev in code but those of OTHER. The check, its parts, the design pages
    and the rule with its tests make no call."""
    return [(path, line) for path, text in sorted(files.items())
            if path != "tools/nonos-native-check" and path not in OWN
            and not path.startswith(("tools/nonos_native_check/", "adr/"))
            for line in code_lines(path, text) if (path, line) not in OTHER
            for _ in WORD.findall(line)]


def call_problems(files):
    calls, build = dev_calls(files), files.get(BUILD, "")
    sets = [line for line in code_lines(BUILD, build) if re.match(r"(?:export\s+|readonly\s+)?CHECK=", line)]
    if len(calls) == 1 and calls[0][0] == BUILD and CC_TEST.match(calls[0][1]) and sets == [CHECK_SET]:
        return []
    return [f"--dev must be passed once, on the cc-test line of {BUILD}, to {CHECK_SET}; found: {calls}"]


def list_problems(files):
    """A file outside the dev list that names the probe or the directory it
    is built in; adr/ pages are design."""
    out = []
    for path, text in sorted(files.items()):
        if path in DEV or path.startswith("adr/"):
            continue
        local = path.startswith("userland/nonos_musl/") and not path.startswith("userland/nonos_musl/overlay/")
        if PROBE in text or MUSL_DEV.search(text) or (local and OUT_DEV.search(text)):
            out.append(f"{path} names the development probe or its directory and is not in the dev list")
    return out
