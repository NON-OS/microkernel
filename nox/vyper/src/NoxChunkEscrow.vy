# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxChunkEscrow
@notice Encrypted package escrow over the settlement ledger. A buyer funds an
        order whose terms commit to the chunk tree of the package, the cipher
        tree made under a fresh key and the hash of that key; the ledger holds
        the amount. The payee reveals the key by `deliver` before the
        terms' deadline. After DISPUTE_WINDOW anyone releases the order and
        the payee is credited the amount less the 10% fee, split as
        fee_split.vy fixes it. A chunk proven bad inside the window, or no
        delivery by the deadline, refunds the whole amount, with no fee, to
        the refund address the terms commit to. An order can be funded
        from its own CREATE2 deposit address (NoxDepositForwarder). Every
        payout is a credit its holder withdraws. No owner, admin, pause,
        proxy of its own, setter or upgrade path: every parameter is fixed
        at deployment.
        Specification: formal/Formal/Nox/Escrow.lean, EscrowInv.lean,
        EscrowRun.lean, Forwarder.lean.
"""

from ethereum.ercs import IERC20
import nox_flow
import settle_ledger
import settle_pools
import escrow_chunk

initializes: nox_flow
initializes: settle_ledger
initializes: settle_pools[nox_flow := nox_flow, settle_ledger := settle_ledger]

exports: (
    nox_flow.nox,
    settle_ledger.team,
    settle_ledger.genesis,
    settle_ledger.cap_start,
    settle_ledger.cap_ceiling,
    settle_ledger.cap,
    settle_ledger.epoch_now,
    settle_ledger.credit,
    settle_ledger.total_credit,
    settle_ledger.held,
    settle_ledger.pooled,
    settle_ledger.pool_pot,
    settle_ledger.pool_weight,
    settle_ledger.weight_of,
    settle_pools.claim_pool,
    settle_pools.roll_pool,
    settle_pools.pool_share,
    settle_pools.pool_claimed,
)

interface Forwarder:
    def escrow() -> address: view
    def allow(token: IERC20, amount: uint256): nonpayable

# Seven days: the latest a delivery deadline may be after funding.
MAX_DELIVERY_S: constant(uint256) = 604800
# Three days: the window of the buyer to dispute a chunk after delivery.
DISPUTE_WINDOW_S: constant(uint256) = 259200
ORDER_TAG: constant(bytes32) = keccak256("NONOS.nox.order.v1")
REFUND_TAG: constant(bytes32) = keccak256("NONOS.nox.refund.v1")
NAME: constant(String[12]) = "NONOS Escrow"
VERSION: constant(String[1]) = "1"
# keccak256 of the runtime code of NoxDepositForwarder, its immutable data left
# out, under the pinned compiler (compiler.lock); tests/test_escrow.py
# recompiles it and compares.
FORWARDER_CODEHASH: constant(bytes32) = 0xd4109d40d20b992004b68e7fd6d33e9c75242a36a040d158b5cccc082b30644d
FORWARDER_RUNTIME: constant(uint256) = 485
# The create_minimal_proxy_to initcode of Vyper: a 9-byte loader, then the 45
# bytes of EIP-1167 with the implementation in the middle.
CLONE_LOADER: constant(Bytes[19]) = b"\x60\x2d\x3d\x81\x60\x09\x3d\x39\xf3\x36\x3d\x3d\x37\x3d\x3d\x3d\x36\x3d\x73"
CLONE_TAIL: constant(Bytes[15]) = b"\x5a\xf4\x3d\x82\x80\x3e\x90\x3d\x91\x60\x2b\x57\xfd\x5b\xf3"

# OrderState, as orderOf reports it to the OS: None, Funded, Delivered,
# Disputed, Released, Refunded.
FUNDED: constant(uint8) = 1
DELIVERED: constant(uint8) = 2
DISPUTED: constant(uint8) = 3
RELEASED: constant(uint8) = 4
REFUNDED: constant(uint8) = 5


struct OrderTerms:
    listingId: bytes32
    releaseId: bytes32
    bondId: bytes32
    payee: address
    token: address
    amount: uint256
    deliveryDeadline: uint64
    disputeWindow: uint64
    chunkRoot: bytes32
    contentLen: uint64
    cipherRoot: bytes32
    keyCommit: bytes32
    refundCommit: bytes32
    salt: bytes32


struct Order:
    state: uint8
    fundedAt: uint64
    deliveredAt: uint64
    amount: uint256
    key: bytes32


# the five words of orderOf: state, funded amount, extra, fundedAt, deliveredAt.
struct OrderView:
    state: uint8
    funded: uint256
    extra: uint256
    fundedAt: uint64
    deliveredAt: uint64


forwarder: public(immutable(address))  # paired: NoxDepositForwarder, the code of every deposit address
FORWARDER_INITCODE_HASH: public(immutable(bytes32))

orders: HashMap[bytes32, Order]

# Emitted when an order is funded, from the caller or its deposit address.
event Funded:
    orderId: indexed(bytes32)
    payer: indexed(address)
    amount: uint256
    deliveryDeadline: uint64

# Emitted when the payee reveals the key of the order: the OS reads it here.
event Delivered:
    orderId: indexed(bytes32)
    key: bytes32

# Emitted when a chunk is proven bad inside the dispute window.
event Disputed:
    orderId: indexed(bytes32)
    index: uint64

# Emitted when an order settles to its payee, less the fee.
event Released:
    orderId: indexed(bytes32)
    payee: indexed(address)
    amount: uint256

# Emitted when the whole amount of an order is credited to its refund address.
event Refunded:
    orderId: indexed(bytes32)
    refundTo: indexed(address)
    amount: uint256

# Emitted when NOX left at the deposit address of an order is credited to its
# refund address.
event Swept:
    orderId: indexed(bytes32)
    refundTo: indexed(address)
    amount: uint256

# Emitted when an account withdraws its credit.
event CreditWithdrawn:
    account: indexed(address)
    to: indexed(address)
    amount: uint256


@deploy
def __init__(token: IERC20, forwarder_: address, team: address, cap_start: uint256,
             cap_ceiling: uint256):
    # Every deposit address runs the code of the forwarder, so the escrow takes
    # only NoxDepositForwarder, byte for byte, naming this escrow.
    assert forwarder_.codesize == FORWARDER_RUNTIME + 32, "forwarder code"
    assert keccak256(slice(forwarder_.code, 0, FORWARDER_RUNTIME)) == FORWARDER_CODEHASH, \
        "forwarder code"
    assert staticcall Forwarder(forwarder_).escrow() == self, "not paired"
    nox_flow.__init__(token)
    settle_ledger.__init__(team, cap_start, cap_ceiling)
    forwarder = forwarder_
    FORWARDER_INITCODE_HASH = keccak256(concat(CLONE_LOADER, convert(forwarder_, bytes20),
                                               CLONE_TAIL))


@internal
@view
def _id(t: OrderTerms) -> bytes32:
    return keccak256(abi_encode(ORDER_TAG, chain.id, self, t))


@internal
@view
def _deposit(oid: bytes32) -> address:
    h: bytes32 = keccak256(concat(b"\xff", convert(self, bytes20), oid, FORWARDER_INITCODE_HASH))
    return convert(convert(slice(h, 12, 20), bytes20), address)


@internal
def _open(t: OrderTerms) -> bytes32:
    """Escrow.lean `fund`: a new order of a nonzero amount, held by the
    ledger under its cap. The deadline is the terms' own, within
    MAX_DELIVERY of funding."""
    assert t.token == nox_flow.nox.address, "wrong token"
    assert t.amount != 0, "zero amount"
    assert t.payee != empty(address), "zero address"
    assert convert(t.disputeWindow, uint256) == DISPUTE_WINDOW_S, "wrong window"
    deadline: uint256 = convert(t.deliveryDeadline, uint256)
    assert block.timestamp <= deadline and deadline <= block.timestamp + MAX_DELIVERY_S, \
        "bad deadline"
    oid: bytes32 = self._id(t)
    assert self.orders[oid].state == 0, "order exists"
    self.orders[oid] = Order(state=FUNDED, fundedAt=convert(block.timestamp, uint64),
                             deliveredAt=0, amount=t.amount, key=empty(bytes32))
    settle_ledger._hold(t.amount)
    return oid


@internal
def _forwarder(oid: bytes32) -> address:
    """The deposit address of the order, its clone deployed first if needed."""
    fwd: address = self._deposit(oid)
    if fwd.codesize == 0:
        made: address = create_minimal_proxy_to(forwarder, salt=oid)
        assert made == fwd, "deposit address"
    return fwd


@internal
def _take(oid: bytes32, amount: uint256):
    """Pulls `amount` from the deposit address of the order, whole."""
    fwd: address = self._forwarder(oid)
    extcall Forwarder(fwd).allow(nox_flow.nox, amount)
    nox_flow.pull(fwd, amount)


@external
@nonreentrant
def fund(t: OrderTerms) -> bytes32:
    """
    @notice Funds an order from the caller: the amount is pulled whole and
            held until the order is released or refunded.
    @param t the terms of the order.
    @return The order id, keccak256(abi_encode(ORDER_TAG, chain id, this
            escrow, t)).
    @dev Reverts if the token is not NOX, the amount or payee is zero, the
         dispute window is not DISPUTE_WINDOW, the deadline is past or more
         than MAX_DELIVERY away, the order exists, held funds would exceed
         the cap, or the pull fails or arrives short.
    """
    oid: bytes32 = self._open(t)
    nox_flow.pull(msg.sender, t.amount)
    log Funded(orderId=oid, payer=msg.sender, amount=t.amount, deliveryDeadline=t.deliveryDeadline)
    return oid


@external
@nonreentrant
def fundFrom(t: OrderTerms, amount: uint256) -> bytes32:
    """
    @notice Funds an order from its deposit address: the clone of the address is
            deployed if it has none, and exactly the amount of the order is
            pulled from it. Anyone may call it. NOX left at the address
            stays there until a refund sweeps it.
    @param t the terms of the order.
    @param amount The amount funded; must be the terms' amount.
    @return The order id.
    @dev Reverts if `amount` is not the terms' amount, for every reason
         `fund` reverts, or if the deposit address holds less than the
         amount.
    """
    assert amount == t.amount, "wrong amount"
    oid: bytes32 = self._open(t)
    self._take(oid, amount)
    log Funded(orderId=oid, payer=self._deposit(oid), amount=amount,
               deliveryDeadline=t.deliveryDeadline)
    return oid


@external
def deliver(t: OrderTerms, key: bytes32):
    """
    @notice Reveals the key of the order: the delivery of the payee. The dispute
            window starts now.
    @param t the terms of the order.
    @param key The key K with keccak256(K) equal to the terms' keyCommit.
    @dev Reverts if the caller is not the terms' payee, the order is not
         funded, the deadline has passed, or the key is not the committed
         one.
    """
    assert msg.sender == t.payee, "not payee"
    oid: bytes32 = self._id(t)
    assert self.orders[oid].state == FUNDED, "wrong state"
    assert block.timestamp <= convert(t.deliveryDeadline, uint256), "too late"
    assert keccak256(key) == t.keyCommit, "wrong key"
    self.orders[oid].state = DELIVERED
    self.orders[oid].deliveredAt = convert(block.timestamp, uint64)
    self.orders[oid].key = key
    log Delivered(orderId=oid, key=key)


@external
def dispute(t: OrderTerms, i: uint64, c: Bytes[escrow_chunk.CHUNK], plainHash: bytes32,
            cipherProof: DynArray[bytes32, escrow_chunk.MAX_DEPTH],
            leafProof: DynArray[bytes32, escrow_chunk.MAX_DEPTH]):
    """
    @notice Proves chunk `i` bad inside the dispute window: its cipher leaf
            is under the terms' cipherRoot, `plainHash` leaf is under the
            chunkRoot, and the chunk decrypted under the delivered key does
            not hash to `plainHash`. The order is then refunded whole by
            `refund`. Anyone may call it.
    @param t the terms of the order.
    @param i the index of the chunk.
    @param c The 1024-byte cipher chunk.
    @param plainHash The listed hash of plain chunk `i`.
    @param cipherProof The Merkle path of the cipher leaf.
    @param leafProof The Merkle path of the plain leaf.
    @dev Reverts if the order is not delivered, the window has closed, the
         chunk is not 1024 bytes or past the content, either path fails,
         or the chunk decrypts to `plainHash`.
    """
    oid: bytes32 = self._id(t)
    o: Order = self.orders[oid]
    assert o.state == DELIVERED, "wrong state"
    assert block.timestamp <= convert(o.deliveredAt, uint256) + DISPUTE_WINDOW_S, "too late"
    assert escrow_chunk._bad(t.chunkRoot, t.cipherRoot, t.contentLen, o.key, i, c, plainHash,
                             cipherProof, leafProof), "chunk is good"
    self.orders[oid].state = DISPUTED
    log Disputed(orderId=oid, index=i)


@external
def release(t: OrderTerms):
    """
    @notice Settles a delivered order once its dispute window has passed:
            the payee is credited the amount less the 10% fee, and the fee
            is split into the credit of the team and the pools of the epoch, both
            weighted to the payee. Anyone may call it.
    @param t the terms of the order.
    @dev Reverts if the order is not delivered or its window has not
         passed.
    """
    oid: bytes32 = self._id(t)
    o: Order = self.orders[oid]
    assert o.state == DELIVERED, "wrong state"
    assert convert(o.deliveredAt, uint256) + DISPUTE_WINDOW_S < block.timestamp, "too early"
    self.orders[oid].state = RELEASED
    settle_ledger._settle(oid, o.amount, t.payee, t.payee, t.payee)
    log Released(orderId=oid, payee=t.payee, amount=o.amount)


@external
@nonreentrant
def refund(t: OrderTerms, refundTo: address, refundSalt: bytes32):
    """
    @notice Credits the refund address the terms commit to. A disputed
            order, or a funded order past its deadline, is refunded its
            whole amount with no fee. Then any NOX at the order deposit
            address is swept to the same credit, in every state but
            Delivered, and for an order never funded once its deadline has
            passed. Anyone may call it.
    @param t the terms of the order.
    @param refundTo The refund address.
    @param refundSalt The salt of the commitment.
    @dev Reverts if refundTo is zero or keccak256(abi_encode(REFUND_TAG,
         refundTo, refundSalt)) is not the terms' refundCommit, if the order
         is delivered, if the deadline of a funded or unfunded order has not
         passed, or if there is nothing to credit.
    """
    assert refundTo != empty(address), "zero address"
    assert keccak256(abi_encode(REFUND_TAG, refundTo, refundSalt)) == t.refundCommit, \
        "not refundTo"
    oid: bytes32 = self._id(t)
    o: Order = self.orders[oid]
    assert o.state != DELIVERED, "wrong state"
    if o.state == FUNDED or o.state == 0:
        assert convert(t.deliveryDeadline, uint256) < block.timestamp, "too early"
    paid: uint256 = 0
    if o.state == FUNDED or o.state == DISPUTED:
        self.orders[oid].state = REFUNDED
        settle_ledger._refund(refundTo, o.amount)
        paid = o.amount
        log Refunded(orderId=oid, refundTo=refundTo, amount=o.amount)
    left: uint256 = staticcall nox_flow.nox.balanceOf(self._deposit(oid))
    if left != 0:
        self._take(oid, left)
        settle_ledger._credit(refundTo, left)
        log Swept(orderId=oid, refundTo=refundTo, amount=left)
    assert paid + left != 0, "nothing to refund"


@external
@nonreentrant
def withdrawCredit(to: address):
    """
    @notice Sends all of the credit of the caller to an address.
    @param to The recipient.
    @dev Reverts if to is the zero address, the caller has no credit, or the
         transfer fails or moves a different amount.
    """
    assert to != empty(address), "zero address"
    amount: uint256 = settle_ledger._debit_all(msg.sender)
    assert amount != 0, "nothing to withdraw"
    nox_flow.send(to, amount)
    log CreditWithdrawn(account=msg.sender, to=to, amount=amount)


@external
@view
def orderOf(orderId: bytes32) -> OrderView:
    """
    @notice Returns an order as the OS reads it: state (0 None, 1 Funded,
            2 Delivered, 3 Disputed, 4 Released, 5 Refunded), the funded
            amount, extra (always zero: fundFrom takes exactly the amount),
            and the funding and delivery times.
    @param orderId The order id.
    @return The five words, all zero for an order never funded.
    """
    o: Order = self.orders[orderId]
    return OrderView(state=o.state, funded=o.amount, extra=0, fundedAt=o.fundedAt,
                     deliveredAt=o.deliveredAt)


@external
@view
def keyOf(orderId: bytes32) -> bytes32:
    """
    @notice Returns the key the payee delivered for an order.
    @param orderId The order id.
    @return The key, zero before delivery.
    """
    return self.orders[orderId].key


@external
@view
def orderId(t: OrderTerms) -> bytes32:
    """
    @notice Returns the id of the order these terms make on this escrow.
    @param t the terms of the order.
    @return keccak256(abi_encode(ORDER_TAG, chain id, this escrow, t)).
    """
    return self._id(t)


@external
@view
def depositAddress(orderId: bytes32) -> address:
    """
    @notice Returns the deposit address of an order: CREATE2 by this escrow, salt
            the order id, of FORWARDER_INITCODE_HASH. NOX sent there funds
            the order through fundFrom or returns through refund.
    @param orderId The order id.
    @return The deposit address.
    """
    return self._deposit(orderId)


@external
@pure
def MAX_DELIVERY() -> uint256:
    """
    @notice Returns the latest a delivery deadline may be after funding.
    @return 604,800 seconds.
    """
    return MAX_DELIVERY_S


@external
@pure
def DISPUTE_WINDOW() -> uint256:
    """
    @notice Returns how long after delivery a chunk may be disputed.
    @return 259,200 seconds.
    """
    return DISPUTE_WINDOW_S


@external
@pure
def feeBps() -> uint256:
    """
    @notice Returns the fee a release takes, in basis points.
    @return 1000: a tenth, fee_split.FEE_DIVISOR.
    """
    return 10000 // 10


@external
@view
def eip712Domain() -> (bytes1, String[12], String[1], uint256, address, bytes32,
                       DynArray[uint256, 1]):
    """
    @notice Returns the EIP-712 domain the OS checks this escrow by
            (EIP-5267): "NONOS Escrow", version 1, this chain and this
            contract, no salt and no extensions. The escrow verifies no
            signature.
    @return The fields bitmap 0x0f, name, version, chain id, verifying
            contract, salt and extensions.
    """
    return (0x0f, NAME, VERSION, chain.id, self, empty(bytes32), [])
