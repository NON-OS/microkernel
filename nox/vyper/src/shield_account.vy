# pragma version 0.4.3
# pragma evm-version cancun
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The shielded pool as its own ERC-4337 account
@notice A batch is one UserOperation: `sender` is the pool, `callData` is
        execute(records, payee) in its one canonical ABI layout, and
        `signature` is the proof. Validation writes nothing persistent but
        the reserve: it claims nullifiers in transient storage, binds the gas
        words into the proof, requires the call-gas floor and fees covering
        the gas limits, and pays the prefund from the reserve. Execution
        cannot fail at or above the floor (docs/security/private-transfers/
        bundler-path.md): it applies the batch, adds the fees to the reserve
        and pays the tips.
"""

import shield_record as sr
import shield_reserve as gas
import shield_batch as batch
import shield_config as config

uses: (gas, batch, config)

struct PackedUserOperation:
    sender: address
    nonce: uint256
    initCode: Bytes[64]
    callData: Bytes[CALL_OFFSET + batch.RECORDS_MAX]
    accountGasLimits: bytes32
    preVerificationGas: uint256
    gasFees: bytes32
    paymasterAndData: Bytes[64]
    signature: Bytes[batch.PROOF_MAX]

CALL_OFFSET: constant(uint256) = 100
EXEC_BASE: constant(uint256) = 200000
EXEC_PER: constant(uint256) = 175000
PREFUND_GAS: constant(uint256) = 60000
LO: constant(uint256) = 2**128 - 1


@external
@nonreentrant
def validateUserOp(op: PackedUserOperation, op_hash: bytes32, missing: uint256) -> uint256:
    """The proof is the only authority of the operation."""
    config.only_entry()
    # execute() decodes callData by its ABI offsets; validation reads fixed
    # positions. Requiring the one canonical layout makes them the same bytes.
    assert slice(op.callData, 0, 4) == method_id("execute(bytes,address)"), "call"
    assert extract32(op.callData, 4, output_type=uint256) == 64, "call layout"
    assert extract32(op.callData, 36, output_type=uint256) < 2**160, "call layout"
    size: uint256 = extract32(op.callData, CALL_OFFSET - 32, output_type=uint256)
    n: uint256 = sr.count(size)
    assert len(op.callData) == CALL_OFFSET + (size + 31) // 32 * 32, "call layout"
    gl: uint256 = convert(op.accountGasLimits, uint256)
    assert gl & LO >= EXEC_BASE + EXEC_PER * n, "call gas"
    h: bytes32 = empty(bytes32)
    paid: uint256 = 0
    for i: uint256 in range(sr.NMAX):
        if i == n:
            break
        o: uint256 = CALL_OFFSET + i * sr.RECORD
        w: bytes32[12] = empty(bytes32[12])
        for k: uint256 in range(12):
            w[k] = extract32(op.callData, o + 32 * k)
        if i == 0:
            assert op.nonce == convert(w[1], uint256) >> 64 << 64, "nonce"
        assert convert(w[9], uint256) == 0, "deposit"
        paid += batch.admit(w)
        h = sr.link(h, keccak256(slice(op.callData, o, sr.RECORD)))
    gas_limit: uint256 = (gl >> 128) + (gl & LO) + op.preVerificationGas
    assert paid * sr.UNIT >= gas_limit * (convert(op.gasFees, uint256) & LO), "fee"
    payee: address = extract32(op.callData, 36, output_type=address)
    # Inline: an internal call would copy the proof, and memory costs grow
    # quadratically (it more than doubled the pool share of validation).
    d: bytes32 = sr.batch(h, sr.gasbind(op.accountGasLimits, op.preVerificationGas, op.gasFees), payee)
    assert staticcall batch.Verifier(config.VERIFIER).verify(op.signature, d), "proof"
    if missing > 0:
        gas.draw(missing)
        send(config.ENTRY, missing, gas=PREFUND_GAS)
    return 0


@external
@nonreentrant
def execute(records: Bytes[batch.RECORDS_MAX], payee: address):
    """Applies a batch validateUserOp admitted; fees join the reserve, tips go to `payee`."""
    config.only_entry()
    n: uint256 = sr.count(len(records))
    fees: uint256 = 0
    tips: uint256 = 0
    for i: uint256 in range(sr.NMAX):
        if i == n:
            break
        fees += extract32(records, i * sr.RECORD + sr.FEE, output_type=uint256)
        tips += extract32(records, i * sr.RECORD + sr.TIP, output_type=uint256)
    for i: uint256 in range(sr.NMAX):
        if i == n:
            break
        w: bytes32[12] = empty(bytes32[12])
        for k: uint256 in range(12):
            w[k] = extract32(records, i * sr.RECORD + 32 * k)
        batch.apply_one(w, slice(records, i * sr.RECORD, sr.RECORD))
    batch.close()
    gas.seed(fees * sr.UNIT)
    gas.pay(empty(address), payee, tips * sr.UNIT)
