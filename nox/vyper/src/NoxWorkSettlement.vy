# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxWorkSettlement
@notice One escrow for what NONOS machines sell each other, with pull-only
        payouts. The fee is 10% of each payment, split 50% work, 20%
        creators, 30% the address of the team, fixed in code. No owner, admin,
        pause, proxy or upgrade path: every parameter is set here, once.
"""

from ethereum.ercs import IERC20
import nox_flow
import settle_ledger
import settle_pools
import settle_listings
import settle_orders
import settle_channels
import settle_channel_views
import settle_disputes
import settle_bounties
import settle_bounty_close
import eip712_sig
from . import INoxMachineBond
from . import INoxJuryOpen

initializes: nox_flow
initializes: settle_ledger
initializes: settle_pools[nox_flow := nox_flow, settle_ledger := settle_ledger]
initializes: settle_listings
initializes: settle_orders[nox_flow := nox_flow, settle_ledger := settle_ledger, settle_listings := settle_listings]
initializes: settle_channels[nox_flow := nox_flow, settle_ledger := settle_ledger, settle_listings := settle_listings]
initializes: settle_channel_views[settle_channels := settle_channels]
initializes: settle_disputes[nox_flow := nox_flow, settle_ledger := settle_ledger, settle_listings := settle_listings, settle_orders := settle_orders]
initializes: settle_bounties[nox_flow := nox_flow, settle_ledger := settle_ledger, settle_listings := settle_listings, settle_disputes := settle_disputes]
initializes: settle_bounty_close[settle_ledger := settle_ledger, settle_listings := settle_listings, settle_disputes := settle_disputes, settle_bounties := settle_bounties]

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
    settle_pools.withdraw_credit,
    settle_pools.claim_pool,
    settle_pools.roll_pool,
    settle_pools.pool_share,
    settle_pools.pool_claimed,
    settle_listings.bond,
    settle_listings.list,
    settle_listings.delist,
    settle_listings.listingOf,
    settle_orders.buy,
    settle_orders.buyEscrowed,
    settle_orders.confirm,
    settle_orders.collect,
    settle_orders.orderOf,
    settle_channels.open,
    settle_channels.topUp,
    settle_channels.settle,
    settle_channels.close,
    settle_channels.openNonce,
    settle_channel_views.channelOf,
    settle_channel_views.deposited,
    settle_channel_views.settled,
    settle_channel_views.expiryOf,
    settle_channel_views.closed,
    settle_disputes.jury,
    settle_disputes.juryFee,
    settle_disputes.scoreChallenges,
    settle_disputes.contest,
    settle_disputes.challengeScore,
    settle_bounties.post,
    settle_bounties.claimBounty,
    settle_bounties.openVault,
    settle_bounties.bountyOf,
    settle_bounty_close.lapseBounty,
    settle_bounty_close.onVerdict,
)


@deploy
def __init__(token: IERC20, bond_: INoxMachineBond, jury_: INoxJuryOpen, team: address,
             cap_start: uint256, cap_ceiling: uint256, jury_fee: uint256):
    self._r_not_paired(staticcall bond_.settlement() == self)
    self._r_not_paired(staticcall bond_.jury() == jury_.address)
    nox_flow.__init__(token)
    settle_ledger.__init__(team, cap_start, cap_ceiling)
    settle_listings.__init__(bond_)
    settle_disputes.__init__(jury_, jury_fee)


@external
@pure
def GRACE() -> uint256:
    """
    @notice Returns how long after the expiry of a channel its payee may still
            settle vouchers before anyone may close it.
    @return The grace period in seconds.
    """
    return settle_channels.GRACE


@external
@view
def eip712Domain() -> (bytes1, String[16], String[1], uint256, address, bytes32,
                       DynArray[uint256, 1]):
    """
    @notice Returns the EIP-712 domain vouchers are signed under (EIP-5267):
            its name, version, this chain and this contract, with no salt
            and no extensions.
    @return The fields bitmap 0x0f, name, version, chain id, verifying
            contract, salt and extensions.
    """
    return (0x0f, eip712_sig.NAME, eip712_sig.VERSION, chain.id, self, empty(bytes32), [])


@internal
@pure
def _r_not_paired(ok: bool):
    """
    @dev Reverts with "not paired" unless ok.
    """
    assert ok, "not paired"
