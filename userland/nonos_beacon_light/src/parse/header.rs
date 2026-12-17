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

//! A light client header: {"beacon", "execution", "execution_branch"}.

use crate::error::LightError;
use crate::header::{BeaconHeader, ExecutionHeader, LightHeader};
use crate::parse::fields::{branch, dec_u256, dec_u64, hex, hex_bytes, text, value};

pub fn light_header(obj: &[u8]) -> Result<LightHeader, LightError> {
    Ok(LightHeader {
        beacon: beacon(value(obj, b"beacon")?)?,
        execution: execution(value(obj, b"execution")?)?,
        execution_branch: branch(obj, b"execution_branch")?,
    })
}

fn beacon(obj: &[u8]) -> Result<BeaconHeader, LightError> {
    Ok(BeaconHeader {
        slot: dec_u64(obj, b"slot")?,
        proposer_index: dec_u64(obj, b"proposer_index")?,
        parent_root: hex(obj, b"parent_root")?,
        state_root: hex(obj, b"state_root")?,
        body_root: hex(obj, b"body_root")?,
    })
}

fn execution(obj: &[u8]) -> Result<ExecutionHeader, LightError> {
    Ok(ExecutionHeader {
        parent_hash: hex(obj, b"parent_hash")?,
        fee_recipient: hex(obj, b"fee_recipient")?,
        state_root: hex(obj, b"state_root")?,
        receipts_root: hex(obj, b"receipts_root")?,
        logs_bloom: hex(obj, b"logs_bloom")?,
        prev_randao: hex(obj, b"prev_randao")?,
        block_number: dec_u64(obj, b"block_number")?,
        gas_limit: dec_u64(obj, b"gas_limit")?,
        gas_used: dec_u64(obj, b"gas_used")?,
        timestamp: dec_u64(obj, b"timestamp")?,
        extra_data: hex_bytes(text(obj, b"extra_data")?, 32)?,
        base_fee_per_gas: dec_u256(obj, b"base_fee_per_gas")?,
        block_hash: hex(obj, b"block_hash")?,
        transactions_root: hex(obj, b"transactions_root")?,
        withdrawals_root: hex(obj, b"withdrawals_root")?,
        blob_gas_used: dec_u64(obj, b"blob_gas_used")?,
        excess_blob_gas: dec_u64(obj, b"excess_blob_gas")?,
    })
}
