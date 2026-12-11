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

//! The records of the market feed (abi/market_feed.md): the logs of the five
//! work contracts the Agora of the City is drawn from, each read strictly or not
//! at all. A log with a topic or a data word more or fewer than its event
//! has, or a narrow field whose word has high bytes, is no record. Amounts
//! are read as at most 128 bits, as Purchased already is.

mod bond;
mod from;
mod jury;
mod proof;
mod record;
mod settle;
mod topics;
mod topics_bond;
mod words;

pub(crate) use words::*;

pub use from::From;
pub use record::Record;
pub use topics::*;
pub use topics_bond::*;
