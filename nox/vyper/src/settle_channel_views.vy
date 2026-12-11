# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title settle_channel_views
@notice What the OS reads of a pay-per-use channel, under the reference
        names (userland/settle_proto/src/views.rs).
"""

import settle_channels

uses: settle_channels


@external
@view
def channelOf(cid: bytes32) -> settle_channels.Channel:
    """
    @notice The stored channel, empty if unknown.
    @param cid The channel id.
    @return The channel.
    """
    return settle_channels.channels[cid]


@external
@view
def deposited(cid: bytes32) -> uint256:
    """
    @notice The total deposited into a channel.
    @param cid The channel id.
    @return The deposit.
    """
    return settle_channels.channels[cid].deposited


@external
@view
def settled(cid: bytes32) -> uint256:
    """
    @notice The cumulative amount a channel has settled.
    @param cid The channel id.
    @return The settled amount.
    """
    return settle_channels.channels[cid].settled


@external
@view
def expiryOf(cid: bytes32) -> uint64:
    """
    the expiry time of @notice A channel.
    @param cid The channel id.
    @return The expiry.
    """
    return settle_channels.channels[cid].expiry


@external
@view
def closed(cid: bytes32) -> bool:
    """
    @notice Whether a channel is closed.
    @param cid The channel id.
    @return True once closed.
    """
    return settle_channels.channels[cid].closed
