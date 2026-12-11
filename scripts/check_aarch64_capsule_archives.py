#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Check the archives used by ARM capsule builds."""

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
    parser.add_argument("--browser", type=Path)
    parser.add_argument("--audio", type=Path)
    parser.add_argument("--mldsa65", type=Path)
    args = parser.parse_args()
    if args.browser or args.audio:
        if not (args.browser and args.audio):
            parser.error("--browser and --audio must be supplied together")
        check(args.browser, {"njs_new_runtime", "njs_eval_to_string", "njs_dispatch_mouse"})
        check(args.audio, {"mp3dec_init", "mp3dec_decode_frame"})
    elif not args.mldsa65:
        parser.error("supply --mldsa65 or both --browser and --audio")
    if args.mldsa65:
        check(args.mldsa65, {
            "PQCLEAN_MLDSA65_CLEAN_crypto_sign_keypair",
            "PQCLEAN_MLDSA65_CLEAN_crypto_sign_signature",
            "PQCLEAN_MLDSA65_CLEAN_crypto_sign_verify",
        })


if __name__ == "__main__":
    main()
