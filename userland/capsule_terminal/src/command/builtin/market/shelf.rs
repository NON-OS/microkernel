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

//! The catalogue as the world's market keeper shows it: every listing with
//! where it stands on this machine, in the words `market list` uses, read
//! over the same call.

use alloc::vec::Vec;

use nonos_market_proto::{parse_list, OP_LIST_APPS};

use super::call::call;
use super::list::standing;

pub struct Ware {
    pub id: Vec<u8>,
    pub name: Vec<u8>,
    /// `installed`, `ready`, `installing`, `failed` and the rest.
    pub standing: &'static str,
}

/// The listings, or why there are none to show.
pub fn wares() -> Result<Vec<Ware>, &'static str> {
    let body = call(OP_LIST_APPS, &[]).map_err(|_| "the market is not answering")?;
    let entries = parse_list(&body).ok_or("the market's answer did not read")?;
    let ware = |e: &nonos_market_proto::Entry| Ware {
        id: e.id.clone(),
        name: e.name.clone(),
        standing: standing(e),
    };
    Ok(entries.iter().map(ware).collect())
}
