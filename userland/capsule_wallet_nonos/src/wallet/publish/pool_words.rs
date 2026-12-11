// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! ABI words for fee-pool reads.

/// Place a u64 in a uint256 ABI word.
pub(super) fn word(n: u64) -> [u8; 32] {
    let mut word = [0; 32];
    word[24..].copy_from_slice(&n.to_be_bytes());
    word
}

/// Read an epoch fitting u64. Larger values cannot represent an epoch
/// derived from a chain timestamp supported by this wallet.
pub(super) fn epoch_word(value: &[u8; 32]) -> Option<u64> {
    (value[..24] == [0; 24]).then_some(())?;
    Some(u64::from_be_bytes(value[24..].try_into().ok()?))
}

/// Place a wallet address in an ABI word.
pub(super) fn address_word(address: [u8; 20]) -> [u8; 32] {
    let mut word = [0; 32];
    word[12..].copy_from_slice(&address);
    word
}
