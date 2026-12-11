#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Rewrite the apostrophe s forms that have one safe rewrite, on the lines
of pages under docs/ that changed since a base, and print the rest for a
person.

  contraction        it is -> it is, that is -> that is, there is -> there is
  attributive owner  the heap of the kernel -> the kernel heap, for an owner on
                     the list below: a system part named as a kind
  proper the chip table of name Linux -> the Linux chip table

Usage: apos.py BASE [PAGE...]
"""
import re
import subprocess
import sys

CONTRACT = {"it's": "it is", "It's": "It is", "that's": "that is", "That's": "That is",
            "there's": "there is", "There's": "There is", "what's": "what is", "What's": "What is",
            "here's": "here is", "Here's": "Here is", "who's": "who is", "Who's": "Who is"}
KINDS = ("kernel|loader|bootloader|driver|capsule|machine|image|release|system|device|TPM|host|guest|"
         "broker|installer|wallet|desktop|shell|terminal|browser|network|server|client|signer|"
         "publisher|app|package|store|verifier|prover|platform|firmware|controller|chip|card|"
         "compositor|router|daemon|service|enclave|vault|catalogue|marketplace|ledger|seal|"
         "tree|crate|flake|proof|manifest|module|library|toolkit|panel|window|screen|display|"
         "disk|drive|volume|stick|board|CPU|processor|core|bus|bridge|port|slot|session|profile")
OWNER = re.compile(rf"\b(the|a|an|each|every|this|that|its|no|one|The|A|An|Each|Every|This|That|Its|No|One)(\s+(?:\w+\s+)?)({KINDS})[\x27’]s\b(?!\s+own\b)(?=\s+[\w`\[])")
NAME = re.compile(r"(?<![\w`.\x27’-])(Linux|QEMU|Intel|AMD|Apple|Nvidia|Realtek|Microsoft|Windows|macOS|GitHub|Tor|Nym|SimpleX|Monero|Zcash|Ethereum|Python|Rust|Go)[\x27’]s\b")
APOS = re.compile(r"[^\s'\"(\[‘][\x27’]s\b")


def added(base, page):
    diff = subprocess.run(["git", "diff", "-U0", base, "--", page], capture_output=True, text=True).stdout
    out, n = set(), 0
    for l in diff.splitlines():
        if l.startswith("@@"):
            n = int(l.split("+")[1].split(",")[0].split()[0]) - 1
        elif l.startswith("+") and not l.startswith("+++"):
            n += 1
            out.add(n)
    return out


def fix_line(l):
    for a, b in CONTRACT.items():
        l = re.sub(rf"(?<![\w`]){re.escape(a)}", b, l)
    l = OWNER.sub(lambda m: m.group(1) + m.group(2) + m.group(3), l)

    def name(m):
        pre = l[: m.start()].rstrip()
        det = "" if re.search(r"\b(the|a|an|The|A|An)$", pre) else ("The " if not pre or pre.endswith((".", ":", "|", "-")) else "the ")
        return det + m.group(1)

    return NAME.sub(name, l)


def main(argv):
    base, pages = argv[0], argv[1:]
    left = 0
    for page in pages:
        lines = open(page).read().split("\n")
        for n in sorted(added(base, page)):
            l = lines[n - 1]
            if not APOS.search(l):
                continue
            lines[n - 1] = fix_line(l)
            for m in APOS.finditer(lines[n - 1]):
                print(f"{page}:{n}: {lines[n - 1][max(0, m.start() - 45): m.end() + 35]}")
                left += 1
        open(page, "w").write("\n".join(lines))
    print(f"apos: {left} left for a person", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv[1:])
