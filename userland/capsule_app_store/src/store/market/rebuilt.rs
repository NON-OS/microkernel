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
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! Whether bonded machines rebuilt the package of the default release to
//! its exact bytes, as the release registry on `chain_id` says.

use nonos_market_proto::{ready_body, Rebuilt, OP_GET_REBUILT};

use super::failure::Failure;
use super::wire::exchange;

pub fn fetch(
    port: u32,
    request_id: u32,
    listing: &[u8],
    chain_id: u64,
) -> Result<Rebuilt, Failure> {
    let body = ready_body(listing, b"", chain_id).ok_or(Failure::Malformed)?;
    let answer = exchange(port, OP_GET_REBUILT, request_id, &body)?;
    Rebuilt::parse(&answer).ok_or(Failure::Malformed)
}
