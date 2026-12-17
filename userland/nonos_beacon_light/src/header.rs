// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License

//! A beacon block header and the execution header it commits to, which
//! holds the state root a storage proof is checked against.

use alloc::vec;
use alloc::vec::Vec;

use crate::gindex::EXECUTION_PAYLOAD;
use crate::ssz::{branch, bytes_root, merkle, pair, u64_leaf};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BeaconHeader {
    pub slot: u64,
    pub proposer_index: u64,
    pub parent_root: [u8; 32],
    pub state_root: [u8; 32],
    pub body_root: [u8; 32],
}

impl BeaconHeader {
    pub fn root(&self) -> [u8; 32] {
        let mut leaves = vec![
            u64_leaf(self.slot),
            u64_leaf(self.proposer_index),
            self.parent_root,
            self.state_root,
            self.body_root,
        ];
        leaves.resize(8, [0; 32]);
        merkle(leaves)
    }
}

/// The execution payload header from Deneb on: seventeen fields.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ExecutionHeader {
    pub parent_hash: [u8; 32],
    pub fee_recipient: [u8; 20],
    pub state_root: [u8; 32],
    pub receipts_root: [u8; 32],
    pub logs_bloom: [u8; 256],
    pub prev_randao: [u8; 32],
    pub block_number: u64,
    pub gas_limit: u64,
    pub gas_used: u64,
    pub timestamp: u64,
    /// At most 32 bytes, held so where it is read.
    pub extra_data: Vec<u8>,
    /// uint256, little-endian.
    pub base_fee_per_gas: [u8; 32],
    pub block_hash: [u8; 32],
    pub transactions_root: [u8; 32],
    pub withdrawals_root: [u8; 32],
    pub blob_gas_used: u64,
    pub excess_blob_gas: u64,
}

impl ExecutionHeader {
    pub fn root(&self) -> [u8; 32] {
        let mut recipient = [0; 32];
        if let Some(head) = recipient.get_mut(..20) {
            head.copy_from_slice(&self.fee_recipient);
        }
        let extra_len = u64::try_from(self.extra_data.len()).unwrap_or(u64::MAX);
        let mut leaves = vec![
            self.parent_hash,
            recipient,
            self.state_root,
            self.receipts_root,
            bytes_root(&self.logs_bloom, 8),
            self.prev_randao,
            u64_leaf(self.block_number),
            u64_leaf(self.gas_limit),
            u64_leaf(self.gas_used),
            u64_leaf(self.timestamp),
            pair(&bytes_root(&self.extra_data, 1), &u64_leaf(extra_len)),
            self.base_fee_per_gas,
            self.block_hash,
            self.transactions_root,
            self.withdrawals_root,
            u64_leaf(self.blob_gas_used),
            u64_leaf(self.excess_blob_gas),
        ];
        leaves.resize(32, [0; 32]);
        merkle(leaves)
    }
}

/// A beacon header with its execution header and the branch that ties the
/// second into the body of the first.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LightHeader {
    pub beacon: BeaconHeader,
    pub execution: ExecutionHeader,
    pub execution_branch: [[u8; 32]; 4],
}

impl LightHeader {
    /// Whether the execution header is the one the beacon body holds.
    pub fn holds_execution(&self) -> bool {
        branch(
            self.execution.root(),
            &self.execution_branch,
            EXECUTION_PAYLOAD,
            &self.beacon.body_root,
        )
    }
}
