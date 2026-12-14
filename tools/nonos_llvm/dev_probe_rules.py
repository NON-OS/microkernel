# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Where the development probe of the C library may be named (adr/0006,
the probe page), read over the text of the tree: the one --dev call of
tools/nonos-native-check, on the cc-test line of userland/nonos_llvm/build.sh,
and the dev list, the only files that may name the probe at all. Every
other file, a release image, capsule, seal or signing list among them,
names it never."""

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
}
# A run of the check in program mode, at the start of a command (a line, or
# after ; & | ( or a shell word that opens one), with --dev before any comment.
CALL = re.compile(r"(?:^|[;&|(`]|\b(?:then|do|else))\s*(?:bash\s+|sh\s+)?"
                  r"(?:\"?\$\{?CHECK\}?\"?|[\w./${}\"-]*nonos-native-check\"?)\s+program\b[^#]*?(?<![\w-])--dev(?![\w-])")


def tree(also=()):
    """Every file of the tree, tracked or new, that names the probe or --dev,
    and the paths of `also`, by path; no other file can break a rule."""
    found = subprocess.run(["git", "grep", "-lzI", "--untracked", "-e", PROBE, "-e", "--dev"],
                           cwd=ROOT, capture_output=True, check=True).stdout.decode().split("\0")
    files = {}
    for name in sorted(set(filter(None, found)) | set(also)):
        path = ROOT / name
        if path.is_file() and not path.is_symlink():
            files[name] = path.read_text(errors="replace")
    return files


def dev_calls(files):
    """(path, line) of every call of the check that passes --dev; the check
    itself and its parts define the word and make no such call."""
    return [(path, line.strip()) for path, text in sorted(files.items())
            if path != "tools/nonos-native-check" and not path.startswith(("tools/nonos_native_check/", "adr/"))
            for line in text.splitlines() if CALL.search(line)]


def call_problems(files):
    calls = dev_calls(files)
    if len(calls) == 1 and calls[0][0] == BUILD and '"$B/bin/cc-test"' in calls[0][1]:
        return []
    return [f"--dev must be passed once, on the cc-test line of {BUILD}; found: {calls}"]


def list_problems(files):
    """A file outside the dev list that names the probe; adr/ pages are design."""
    return [f"{path} names the development probe and is not in the dev list" for path, text in sorted(files.items())
            if PROBE in text and path not in DEV and not path.startswith("adr/")]
