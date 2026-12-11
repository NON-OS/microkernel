# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The kind and view tables of the OS call functions the Vyper set has.

userland/settle_proto/src/kinds.rs and kinds_work.rs list, for each kind of
transaction the wallet signs, the contract slot it is sent to and the
(signature, selector) pairs it may carry; views.rs lists each view the same
way. For every slot a
contract in src/ serves, each selector must be a function of that contract
by `vyper -f method_identifiers`, under exactly the signature the table
gives once its tuple letters (T, V, L, M, G, P, defined in tuples.rs) are
expanded. The kinds and views of the Listing market bond, which shares the
bond slot and has no source here, must stay absent from NoxMachineBond. A
call whose ABI type Vyper cannot declare is served by a twin of the same
calldata (DISPATCHED); the twin must exist. tests/test_os_abi.py holds the
same tables to events and argument forms as well.

Usage: kinds_parity.py [KINDS_RS [VIEWS_RS]], each defaulting to
those of settle_proto; kinds_work.rs and tuples.rs are read beside
KINDS_RS. Exit 1 on any mismatch.
"""
import json
import pathlib
import re
import subprocess
import sys

VYPER = pathlib.Path(__file__).resolve().parent.parent
SRC = VYPER / "src"
PROTO = VYPER.parents[1] / "userland" / "settle_proto" / "src"
SLOTS = {"B": "NoxMachineBond", "S": "NoxWorkSettlement", "J": "NoxJury",
         "Q": "NoxProofBounty", "G": "NoxReleaseRegistry", "E": "NoxChunkEscrow",
         "R": "NoxListingRegistry", "P": "NoxProofAnchor",
         "C": "NoxTpmChallenge"}
LISTING_BOND_KINDS = {2, 3, 4, 5}
LISTING_BOND_VIEWS = {30, 32, 33}
DISPATCHED = {"seal(bytes32,bytes32,bytes[5])":
              "seal(bytes32,bytes32,(bytes,bytes,bytes,bytes,bytes))"}
TUPLES = {"T": "ORDER_TERMS_TUPLE", "V": "VOUCHER_TUPLE", "L": "LISTING_TUPLE",
          "M": "STATEMENT_TUPLE", "G": "REGISTRATION_TUPLE", "P": "POSTURE_TUPLE"}
HEAD = re.compile(r"\bk\(\s*(\d+),\s*([A-Z]),")
CALL = re.compile(r'\("([^"]+)",\s*0x([0-9a-f]{8})\)')
VIEW = re.compile(r'v\((\d+), ([A-Z]), "([^"]+)", 0x([0-9a-f]{8})')


def tuples(kinds: str) -> dict:
    """Each tuple letter and the type it stands for, read from tuples.rs."""
    out = {}
    for letter, name in TUPLES.items():
        m = re.search(rf"pub const {name}: &str =\s*((?:\"[^\"]*\"\s*)+);", kinds)
        if not m:
            raise SystemExit(f"kinds_parity: {name} not found in tuples.rs")
        out[letter] = re.sub(r"\\\n\s*", "", "".join(re.findall(r'"([^"]*)"', m.group(1))))
    return out


def expand(sig: str, t: dict) -> str:
    return re.sub(r"(?<=[(,])([TVLMGP])(?=[,)\[])", lambda m: t[m.group(1)], sig)


def kind_rows(kinds: str, work: str) -> list:
    """Each kind of the KINDS table, the FIRST of kinds.rs then the WORK of
    kinds_work.rs: its number, slot and the text of its calls, up to the
    next kind. A signature may hold brackets, so a row is cut at the next
    k( and never at a bracket."""
    body = ""
    for text, name in ((kinds, "const FIRST"), (work, "const WORK")):
        part = text[text.index(name):]
        body += part[:part.index("\n];")]
    heads = list(HEAD.finditer(body))
    ends = [h.start() for h in heads[1:]] + [len(body)]
    rows = [(h.group(1), h.group(2), body[h.end():e]) for h, e in zip(heads, ends)]
    declared = int(re.search(r"pub const KINDS: \[Kind; (\d+)\]", kinds).group(1))
    if len(rows) != declared:
        raise SystemExit(f"kinds_parity: read {len(rows)} kinds, KINDS declares {declared}")
    return rows


def methods(contract: str) -> dict:
    out = subprocess.run(["vyper", "-p", str(SRC), "-f", "method_identifiers",
                          str(SRC / f"{contract}.vy")],
                         check=True, capture_output=True, text=True).stdout
    return {int(sel, 16): sig for sig, sel in json.loads(out).items()}


def main() -> int:
    kinds_rs = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else PROTO / "kinds.rs"
    kinds = kinds_rs.read_text()
    work = (kinds_rs.parent / "kinds_work.rs").read_text()
    views = (pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else PROTO / "views.rs").read_text()
    t = tuples((kinds_rs.parent / "tuples.rs").read_text())
    have = {slot: methods(c) for slot, c in SLOTS.items()}
    rows = [(f"kind {k}", int(k), slot, sig, int(sel, 16))
            for k, slot, calls in kind_rows(kinds, work) for sig, sel in CALL.findall(calls)
            if slot in SLOTS]
    rows += [(f"view {v}", int(v), slot, sig, int(sel, 16))
             for v, slot, sig, sel in VIEW.findall(views) if slot in SLOTS]
    bad, checked = [], 0
    for name, n, slot, sig, sel in rows:
        contract, found = SLOTS[slot], have[slot].get(sel)
        listing_bond = slot == "B" and n in (LISTING_BOND_KINDS if name.startswith("kind")
                                            else LISTING_BOND_VIEWS)
        if listing_bond:
            if found is not None:
                bad.append(f"{name}: a Listing bond call, but {contract} has 0x{sel:08x}")
            continue
        checked += 1
        full = expand(sig, t)
        if full in DISPATCHED:
            if DISPATCHED[full] not in have[slot].values():
                bad.append(f"{name}: {contract} has no twin {DISPATCHED[full]} for {full}")
        elif found is None:
            bad.append(f"{name}: 0x{sel:08x} ({full}) is not a function of {contract}")
        elif found != full:
            bad.append(f"{name}: 0x{sel:08x} is {found} on {contract}, not {full}")
    for line in bad:
        print(line)
    if bad:
        return 1
    print(f"kinds_parity: {checked} selectors on the Vyper set, "
          f"{len(LISTING_BOND_KINDS)} Listing bond kinds and {len(LISTING_BOND_VIEWS)} views absent")
    return 0


if __name__ == "__main__":
    sys.exit(main())
