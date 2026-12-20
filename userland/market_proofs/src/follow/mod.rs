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
//! Following a publisher from the chain: which registry rows the market
//! fetches, once proven, and which fetched bytes it takes.

#[path = "../../../capsule_market/src/follow/page.rs"]
mod page;
#[path = "../../../capsule_market/src/follow/plan.rs"]
mod plan;
#[path = "../../../capsule_market/src/follow/rows.rs"]
mod rows;
#[path = "../../../capsule_market/src/follow/take.rs"]
mod take;
#[cfg(test)]
mod tests;

pub use page::Paged;
pub use plan::{Plan, FOLLOW_EVERY, FOLLOW_RETRY, ROWS_MAX, ROW_WAIT};
pub use rows::{Ask, Followed, Row};
pub use take::checked;
