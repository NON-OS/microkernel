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
    return settle_channels.channels[cid]


@external
@view
def deposited(cid: bytes32) -> uint256:
    return settle_channels.channels[cid].deposited


@external
@view
def settled(cid: bytes32) -> uint256:
    return settle_channels.channels[cid].settled


@external
@view
def expiryOf(cid: bytes32) -> uint64:
    return settle_channels.channels[cid].expiry


@external
@view
def closed(cid: bytes32) -> bool:
    return settle_channels.channels[cid].closed
