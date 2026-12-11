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

//! OP_SHARE_REVIEWS: the reviews written on this machine, for the City to
//! carry to the machines it meets. Asked `u16 from`, an index; answered
//! `u16 total` and then, as `reviews_body` lays them out, the records from
//! `from` on that fit one answer. The City asks again from where it got to.

use alloc::vec::Vec;

use crate::reviews::{parse_reviews, reviews_body};

pub fn share_ask(from: u16) -> [u8; 2] {
    from.to_le_bytes()
}

pub fn parse_share_ask(body: &[u8]) -> Option<u16> {
    Some(u16::from_le_bytes(body.try_into().ok()?))
}

pub fn share_answer(total: usize, records: &[&[u8]]) -> Option<Vec<u8>> {
    let total = u16::try_from(total).ok().filter(|t| usize::from(*t) >= records.len())?;
    Some([&total.to_le_bytes()[..], &reviews_body(records)?].concat())
}

/// The total, and the records of this page.
pub fn parse_share_answer(body: &[u8]) -> Option<(usize, Vec<&[u8]>)> {
    let total = usize::from(u16::from_le_bytes(body.get(..2)?.try_into().ok()?));
    let records = parse_reviews(body.get(2..)?)?;
    (records.len() <= total).then_some((total, records))
}
