#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The kind table of the OS calls functions these contracts have.

userland/settle_proto/src/kinds.rs lists, for each kind of transaction the
wallet signs, the contract slot it is sent to and the (signature, selector)
pairs it may carry. For the five slots version 1 fills, every selector must
be a function of the contract of that slot, by `forge inspect <contract>
methodIdentifiers`, and its signature must be that of that function. Kinds whose
calls belong to a contract version 1 does not deploy in that slot are listed
in LEGACY with the reason; listing one that has become valid also fails.

Usage: kinds_parity.py [KINDS_RS] (after forge build), KINDS_RS defaulting
to those of settle_proto.
"""
import json
import pathlib
import re
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent.parent
KINDS = HERE.parents[2] / "userland" / "settle_proto" / "src" / "kinds.rs"
SLOTS = {"B": "NoxMachineBond", "S": "NoxWorkSettlement", "J": "NoxJury",
         "Q": "NoxProofBounty", "G": "NoxReleaseRegistry"}
LEGACY = {
    # The calls of an earlier publisher bond, still addressed to the slot
    # NoxMachineBond fills (abi/NOX_WORK_V1.md section 1); on version 1
    # each reverts and moves nothing. Kinds 27 and 28 are the bond.
    2: "bond(bytes32,uint256)", 3: "setDeliveryAgent(bytes32,address)",
    4: "requestUnbond(bytes32)", 5: "withdraw(bytes32)",
}
ROW = re.compile(r"k\(\s*(\d+),\s*([A-Z]),\s*&\[(.*?)\]\s*,?\s*\)", re.S)
CALL = re.compile(r'\("([^"]+)",\s*0x([0-9a-f]{8})\)')


def methods(contract: str) -> dict:
    out = subprocess.run(["forge", "inspect", contract, "methodIdentifiers", "--json"],
                         cwd=HERE, check=True, capture_output=True, text=True).stdout
    return {sel: sig for sig, sel in json.loads(out).items()}


def main() -> int:
    table = (pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else KINDS).read_text()
    rows = [(int(k), slot, sig, sel)
            for k, slot, calls in ROW.findall(table[table.index("pub const KINDS"):])
            for sig, sel in CALL.findall(calls) if slot in SLOTS]
    have = {slot: methods(c) for slot, c in SLOTS.items()}
    bad, checked = [], 0
    for kind, slot, sig, sel in rows:
        found = have[slot].get(sel)
        if kind in LEGACY:
            if found is not None:
                bad.append(f"kind {kind}: listed as legacy but {SLOTS[slot]} has 0x{sel}")
            continue
        checked += 1
        if found is None:
            bad.append(f"kind {kind}: 0x{sel} ({sig}) is not a function of {SLOTS[slot]}")
        elif "(" in sig and not any(t in sig for t in "LMGPV") and found != sig:
            bad.append(f"kind {kind}: 0x{sel} is {found} on {SLOTS[slot]}, not {sig}")
    for line in bad:
        print(line)
    if bad:
        return 1
    print(f"kinds parity: {checked} selectors on their contracts, "
          f"{len(LEGACY)} legacy kinds listed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
