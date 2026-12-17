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

//! An Ethereum beacon light client for capsules. From one beacon block
//! root the image trusts, each sync committee is learned only from an
//! update the committee before it signed with a two thirds quorum, and a
//! header is believed only with such a signature. The execution header a
//! signed beacon header commits to gives the state root that storage
//! proofs (nonos_eth_proof) are checked against, so no RPC host is trusted
//! for what the chain says. No syscalls.

#![no_std]
#![deny(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]

extern crate alloc;

mod bls;
mod committee;
mod domain;
mod error;
mod gindex;
mod header;
mod json;
mod json_scan;
mod parse;
mod signed;
mod ssz;
mod store;
mod update;

pub use bls::QUORUM;
pub use committee::{SyncCommittee, COMMITTEE};
pub use domain::{fork_version, period, signing_root, GENESIS_VALIDATORS_ROOT};
pub use error::LightError;
pub use header::{BeaconHeader, ExecutionHeader, LightHeader};
pub use parse::{parse_bootstrap, parse_finality, parse_updates, UPDATES_MOST};
pub use store::Store;
pub use update::{Aggregate, Bootstrap, Update};
