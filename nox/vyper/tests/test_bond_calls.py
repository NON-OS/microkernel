# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The OS encodes its calls to the machine bond itself
(userland/nonos_nox_work/src/bond_calls.rs); its output for fixed inputs is
userland/nonos_nox_work/tests/fixtures/bond_calls.txt. Here the same inputs
are encoded from the ABI of the compiled bond, selector included, and must
equal that file byte for byte: a change to the register of the bond or reattest
signature that the OS does not follow fails here."""

import os

import boa
from eth_abi import encode
from eth_utils import keccak
from vyper.compiler.output import build_abi_output

from conftest import SRC

FIXTURE = os.path.join(os.path.dirname(__file__), "..", "..", "..", "userland", "nonos_nox_work",
                       "tests", "fixtures", "bond_calls.txt")


def _type(arg):
    if arg["type"] == "tuple":
        return "(" + ",".join(_type(c) for c in arg["components"]) + ")"
    return arg["type"]


def _abi():
    deployer = boa.load_partial(os.path.join(SRC, "NoxMachineBond.vy"))
    return {f["name"]: [_type(i) for i in f["inputs"]] for f in build_abi_output(deployer.compiler_data)
            if f.get("type") == "function"}


def _call(types, args, name):
    sig = f"{name}({','.join(types)})"
    return (keccak(text=sig)[:4] + encode(types, args)).hex()


def test_os_calls_match_the_compiled_bond():
    b = lambda x: bytes([x]) * 32  # noqa: E731
    posture = (b(0x5a), b(0x5b), 2, True, 0, 0)
    quote, sig = bytes([0xc0]) * 145, (b(0x12), b(0x34))
    registration = (b(0x77), b(0x88), b(0x99), "0x" + "11" * 20, "0x" + "22" * 20, b(0x33),
                    b(0x44), 21_000_123)
    abi = _abi()
    want = {
        "register": _call(abi["register"], [registration, posture, quote, *sig,
                                            [b(0xab), b(0xcd)], 10 ** 21], "register"),
        "reattest": _call(abi["reattest"], [b(0x55), b(0x66), b(0x00), 21_000_456, posture, quote,
                                            *sig], "reattest"),
    }
    with open(FIXTURE) as f:
        got = dict(line.split(" ", 1) for line in f.read().splitlines())
    assert got == want
