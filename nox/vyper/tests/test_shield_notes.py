# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The wallet note hashes against NON-OS/STARKs' pinned vectors."""

import json
import os

import shield_notes as sn
import shield_poseidon as pos
from conftest import HERE


def test_the_note_hashes_match_the_transfer_air():
    """NON-OS/STARKs' vectors for nk, pk, cm, nf and the nf of a dummy, as its
    transfer AIR computes them; the hashes of the wallet give the same."""
    with open(os.path.join(HERE, "vectors", "shield", "vectors.json")) as f:
        v = json.load(f)
    for c in v["notes"]:
        nk, pk = sn.keys(c["sk"])
        asset = sum(x << (32 * i) for i, x in enumerate(c["asset"])).to_bytes(20, "big")
        cm = sn.commit(pk, c["v"], asset, c["rho"])
        assert [nk, pk, pos.from_word(cm)] == [c["nk"], c["pk"], c["cm"]]
        assert pos.from_word(sn.nullifier(nk, cm, c["pos"])) == c["nf"]
    for c in v["dummies"]:
        assert pos.from_word(sn.dummy_nullifier(c["seed"])) == c["nf"]
    assert len(v["notes"]) >= 3 and any(any(c["asset"]) for c in v["notes"])
