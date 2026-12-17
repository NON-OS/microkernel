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

//! The beacon hosts settle asks for light client data on mainnet, run by
//! different operators. Nothing they send is believed unsigned, so any one
//! honest host is enough; a host is asked over the same route as RPC.

use alloc::vec::Vec;

use nonos_settle_proto::EINVAL;

use super::https::get;

pub const BEACON_HOSTS: [&str; 2] =
    ["ethereum-beacon-api.publicnode.com", "lodestar-mainnet.chainsafe.io"];

/// The most a beacon answer may hold: sixteen updates of about 57 KiB.
const BEACON_ANSWER_MAX: usize = 2 * 1024 * 1024;

/// A GET of `path` on beacon host number `host`.
pub fn beacon_get(host: usize, path: &str) -> Result<Vec<u8>, i32> {
    get(BEACON_HOSTS.get(host).ok_or(EINVAL)?, path, BEACON_ANSWER_MAX)
}
