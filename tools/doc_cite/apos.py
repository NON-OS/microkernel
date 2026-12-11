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
  one-word noun      the registers of the caller. -> the registers of the
                     caller., when the noun is one word and a stop
                     (punctuation, a preposition, a conjunction or a
                     verb such as is) follows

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


STOP = r"(?=[\s]*(?:[.,;:()]|$|\s(?:is|are|was|has|have|and|or|but|from|to|in|on|of|with|at|by|for|as|which|that|when|where|so|if|than|then|into|through|under|over|before|after|until|while|never|only|alone)\b))"
OF = re.compile(rf"\b(the|a|an|each|every|this|that|no|one|any|The|A|An|Each|Every|This|That|No|One|Any)\s+([A-Za-z][\w-]*|`[^`]+`)[\x27’]s\s+(own\s+)?([a-z][\w-]*|`[^`]+`){STOP}")


def of_form(m):
    det, owner, own, noun = m.group(1), m.group(2), m.group(3), m.group(4)
    lead = "The" if det[0].isupper() else "the"
    low = det.lower()
    return f"{lead} {noun} of {low} {owner}" + (" itself" if own and low == "the" else "")


def fix_line(l):
    for a, b in CONTRACT.items():
        l = re.sub(rf"(?<![\w`]){re.escape(a)}", b, l)
    l = OWNER.sub(lambda m: m.group(1) + m.group(2) + m.group(3), l)
    l = OF.sub(of_form, l)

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
