#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Check the archives from the native ARM Browser and audio player builds."""

import argparse
import re
import subprocess
from pathlib import Path


def tool(command, archive):
    return subprocess.check_output([*command, archive], text=True)


def check(archive, expected):
    members = tool(["llvm-ar", "t"], archive).splitlines()
    headers = tool(["llvm-readelf", "-h"], archive)
    machines = re.findall(r"^\s*Machine:\s*(.+)$", headers, re.MULTILINE)
    if not members or machines != ["AArch64"] * len(members):
        raise SystemExit(f"{archive.name}: expected an archive of AArch64 ELF objects")
    index = tool(["llvm-nm", "--print-armap"], archive).partition("\n\n")[0]
    symbols = set(re.findall(r"^(\S+) in .+$", index, re.MULTILINE))
    missing = expected - symbols
    if missing:
        raise SystemExit(f"{archive.name}: symbols absent from the archive index: {', '.join(sorted(missing))}")
    print(f"{archive.name}: AArch64 objects and expected archive symbols verified")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--browser", required=True, type=Path)
    parser.add_argument("--audio", required=True, type=Path)
    args = parser.parse_args()
    check(args.browser, {"njs_new_runtime", "njs_eval_to_string", "njs_dispatch_mouse"})
    check(args.audio, {"mp3dec_init", "mp3dec_decode_frame"})


if __name__ == "__main__":
    main()
