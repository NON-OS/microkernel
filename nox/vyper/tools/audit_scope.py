#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The frozen set an audit receives: every file of src/ in exactly one area
of docs/audit-scope.md, with its lines counted, and the sha256 of every
file in docs/audit-freeze.sha256, which `sha256sum -c` checks from
nox/vyper. A file in no area, or in two, stops the tool: nothing enters
the set unnamed. A change to any source changes the freeze file, so a
change to the audited set shows in the diff of the scope.

  python3 -I tools/audit_scope.py            writes the table and the file
  python3 -I tools/audit_scope.py --check    compares, exits 1 on any difference"""

import fnmatch
import hashlib
import os
import sys

VYPER = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(VYPER, "src")
SCOPE = os.path.join(VYPER, "docs", "audit-scope.md")
FREEZE = os.path.join(VYPER, "docs", "audit-freeze.sha256")
BEGIN, END = "<!-- audit_scope.py: begin -->", "<!-- audit_scope.py: end -->"

# Each area and the patterns of its files; a module is counted in the area
# of the contract it was written for.
AREAS = [
    ("STARK verifier", ["NoxV4Verifier.vy", "NoxV4Openings.vy", "v4_*.vy"]),
    ("quote check", ["NoxQuoteCheck.vy", "bond_tpm.vy", "bond_blake3.vy"]),
    ("machine bond", ["NoxMachineBond.vy", "bond_state.vy", "bond_admit.vy", "bond_exit.vy",
                      "bond_slash.vy", "bond_reward.vy", "bond_draw.vy"]),
    ("settlement", ["NoxWorkSettlement.vy", "settle_*.vy", "fee_split.vy", "nox_flow.vy",
                    "channel_vouchers.vy", "eip712_sig.vy"]),
    ("jury", ["NoxJury.vy", "jury_*.vy", "block_mix.vy"]),
    ("TPM challenge", ["NoxTpmChallenge.vy", "tpm_*.vy"]),
    ("release registry", ["NoxReleaseRegistry.vy", "registry_*.vy"]),
    ("listing registry", ["NoxListingRegistry.vy"]),
    ("proof anchor", ["NoxProofAnchor.vy"]),
    ("shielded pool", ["NoxShieldPool.vy", "shield_*.vy"]),
    ("chunk escrow", ["NoxChunkEscrow.vy", "NoxDepositForwarder.vy", "escrow_chunk.vy"]),
    ("proof bounty", ["NoxProofBounty.vy", "proof_*.vy"]),
    ("interfaces", ["*.vyi"]),
]


def areas(src=SRC):
    """Each area with its files, in order; raises on a file in no area or
    in two."""
    names = sorted(n for n in os.listdir(src) if n.endswith((".vy", ".vyi")))
    out = [(a, [n for n in names if any(fnmatch.fnmatch(n, p) for p in ps)]) for a, ps in AREAS]
    for n in names:
        held = [a for a, files in out if n in files]
        if len(held) != 1:
            raise SystemExit(f"audit_scope: {n} is in {len(held)} areas: {held}")
    return out


def lines(src, n):
    with open(os.path.join(src, n), "rb") as f:
        return f.read().count(b"\n")


def table(src=SRC):
    rows = ["| Area | Files | Lines |", "|---|---|---:|"]
    total = 0
    for a, files in areas(src):
        count = sum(lines(src, n) for n in files)
        total += count
        rows.append(f"| {a} | {', '.join(f'`{n}`' for n in files)} | {count:,} |")
    rows.append(f"| all | {sum(len(f) for _, f in areas(src))} files | {total:,} |")
    return "\n".join(rows) + "\n"


def freeze(src=SRC):
    out = []
    for n in sorted(n for _, files in areas(src) for n in files):
        with open(os.path.join(src, n), "rb") as f:
            out.append(f"{hashlib.sha256(f.read()).hexdigest()}  src/{n}\n")
    return "".join(out)


def scope_text(src=SRC):
    with open(SCOPE) as f:
        text = f.read()
    head, rest = text.split(BEGIN + "\n")
    _, tail = rest.split(END)
    digest = hashlib.sha256(freeze(src).encode()).hexdigest()
    body = table(src) + f"\nThe sha256 of `nox/vyper/docs/audit-freeze.sha256` is `{digest}`.\n"
    return head + BEGIN + "\n" + body + END + tail


def main(argv):
    want = {SCOPE: scope_text(), FREEZE: freeze()}
    if argv[1:] == ["--check"]:
        stale = []
        for path, text in want.items():
            with open(path) as f:
                if f.read() != text:
                    stale.append(os.path.relpath(path, VYPER))
        print("audit_scope: " + ("up to date" if not stale else "differs: " + ", ".join(stale)))
        return 1 if stale else 0
    for path, text in want.items():
        with open(path, "w") as f:
            f.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
