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

//! The reviews the market keeps for a listing (OP_GET_REVIEWS), read and
//! checked again here before anything of them is shown.

use nonos_market_proto::{listing_body, parse_reviews_answer, OP_GET_REVIEWS};

use super::failure::Failure;
use super::service::next_id;
use super::wire::exchange;
use crate::store::reviews::{summed, Reviews};

pub fn fetch(port: u32, listing: &[u8], package: Option<[u8; 32]>) -> Result<Reviews, Failure> {
    let asked = listing_body(listing).ok_or(Failure::Malformed)?;
    let body = exchange(port, OP_GET_REVIEWS, next_id(), &asked)?;
    let (mine, records) = parse_reviews_answer(&body).ok_or(Failure::Malformed)?;
    Ok(summed(&records, mine, listing, package))
}
