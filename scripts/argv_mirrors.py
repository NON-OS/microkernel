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
"""The clients of the argv bounds, for check_argv_bound.py: each that builds
a start blob refuses one past a bound of the kernel before it asks, with
E2BIG as the kernel would, so each bound must equal that of the kernel: the
blob at ARGV_BYTES_MAX, its words at ARGV_WORDS_MAX with two kept for the
hwcap words beside a header (the shell counts its tool header so too),
and in the C library the environment at the ENV_* bounds too. Each must
also still test its words. crt1 reads at most ARGV_WORDS_MAX words into a
table of slots with one for the terminator, so the two must agree, or
crt1 would drop words of an argv the kernel admitted."""

import re

ARGV = "src/process/core/argv_bound.rs"
ENV = "src/process/core/start_env.rs"
CRT1 = "userland/nonos_musl/overlay/crt/crt1.c"
DEV = "userland/nonos_dev/src/start.rs"
STD = "toolchain/nonos-std/sys/process/nonos/limits.rs"
STD_BLOB = "toolchain/nonos-std/sys/process/nonos/start_blob.rs"
C = "userland/nonos_musl/overlay/src/nonos/start_blob.c"
SHELL = "userland/nonos_shell/src/start_words.rs"
# (file, the pattern that reads its bound)
CLIENTS = [
    (DEV, r"pub const ARGV_MAX: usize = (\d+);"),
    (STD, r"pub\(super\) const ARGV_MAX: usize = (\d+);"),
    (C, r"#define START_MAX (\d+)\n"),
]
# (file, the pattern that reads its word bound)
WORD_CLIENTS = [
    (DEV, r"pub const WORDS_MAX: usize = (\d+);"),
    (STD, r"pub\(super\) const ARGV_WORDS: usize = (\d+) - 2;"),
    (C, r"#define WORDS_MAX (\d+)\n"),
    (SHELL, r"pub const ARGV_WORDS_MAX: usize = (\d+);"),
]
# Where each tests its words, as the text that does it.
WORD_TESTS = [
    (DEV, "(blob.len() <= bytes && words.len() <= count).then_some(blob)"),
    (DEV, "(HEADED_MAX, WORDS_MAX - 2)"),
    (STD_BLOB, "if words.len() > ARGV_WORDS || blob.len() > ARGV_MAX {"),
    (C, "\treturn 3 + envc + argc + HWCAP_COUNT > WORDS_MAX ? E2BIG : 0;\n"),
    (C, "#define HWCAP_COUNT 2\n"),
    (SHELL, "const HWCAP_COUNT: usize = 2;"),
    (SHELL, "let header = 2 + env.len() + HWCAP_COUNT;\n    if header + words <= ARGV_WORDS_MAX {"),
    (C, "\tif (envc > ENV_VARS_MAX || eb > ENV_BYTES_MAX) return E2BIG;\n"),
    (C, "\tint rc = fits(argv, envp);\n\tif (rc) return rc;\n\tchar *b = malloc(START_MAX);\n"),
]
WORDS = r"pub const ARGV_WORDS_MAX: usize = (\d+);"
SLOTS = r"#define MAX_SLOTS (\d+)\n"


def one(text, pattern):
    found = re.findall(pattern, text)
    return int(found[0]) if len(found) == 1 else None


def mirror_faults(text, kernel):
    """What breaks a rule, `text` reading a repository path, `kernel` the
    ARGV_BYTES_MAX of the kernel."""
    out = []
    for rel, pattern in CLIENTS:
        bound = one(text(rel), pattern)
        if bound is None or bound != kernel:
            out.append(f"{rel}: its blob bound {bound} is not ARGV_BYTES_MAX {kernel}")
    words, slots = one(text(ARGV), WORDS), one(text(CRT1), SLOTS)
    if words is None or slots != words + 1:
        out.append(f"{CRT1}: MAX_SLOTS {slots} is not ARGV_WORDS_MAX {words} and a terminator")
    for rel, pattern in WORD_CLIENTS:
        if one(text(rel), pattern) != words:
            out.append(f"{rel}: its word bound is not ARGV_WORDS_MAX {words}")
    for name in ("ENV_VARS_MAX", "ENV_BYTES_MAX"):
        kern = one(text(ENV), rf"pub const {name}: usize = (\d+);")
        if kern is None or one(text(C), rf"#define {name} (\d+)\n") != kern:
            out.append(f"{C}: {name} is not {kern} of start_env.rs")
    out += [f"{rel}: lost its test of the words" for rel, t in WORD_TESTS if t not in text(rel)]
    return out


MIRROR_DECOYS = [
    (DEV, "pub const ARGV_MAX: usize = 32768;", "pub const ARGV_MAX: usize = 4096;"),
    (STD, "pub(super) const ARGV_MAX: usize = 32768;", "pub(super) const ARGV_MAX: usize = 4096;"),
    (C, "#define START_MAX 32768\n", "#define START_MAX 4096\n"),
    (CRT1, "#define MAX_SLOTS 1025\n", "#define MAX_SLOTS 2049\n"),
    (ARGV, "pub const ARGV_WORDS_MAX: usize = 1024;", "pub const ARGV_WORDS_MAX: usize = 2048;"),
    (DEV, "pub const WORDS_MAX: usize = 1024;", "pub const WORDS_MAX: usize = 2048;"),
    (STD, "pub(super) const ARGV_WORDS: usize = 1024 - 2;", "pub(super) const ARGV_WORDS: usize = 2048 - 2;"),
    (C, "#define WORDS_MAX 1024\n", "#define WORDS_MAX 2048\n"),
    (C, "#define ENV_BYTES_MAX 16384\n", "#define ENV_BYTES_MAX 2048\n"),
    (C, "#define ENV_VARS_MAX 256\n", "#define ENV_VARS_MAX 64\n"),
    (C, "#define HWCAP_COUNT 2\n", "#define HWCAP_COUNT 0\n"),
    (SHELL, "pub const ARGV_WORDS_MAX: usize = 1024;", "pub const ARGV_WORDS_MAX: usize = 2048;"),
    (SHELL, "const HWCAP_COUNT: usize = 2;", "const HWCAP_COUNT: usize = 0;"),
    (STD_BLOB, "if words.len() > ARGV_WORDS || blob.len() > ARGV_MAX {", "if blob.len() > ARGV_MAX {"),
    (DEV, "(blob.len() <= bytes && words.len() <= count).then_some(blob)", "(blob.len() <= bytes).then_some(blob)"),
]
