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
//! The market work cache and gate, mounted from capsule_market: what it
//! reads, when, and the bond byte it answers for a Work sale.

#[path = "../../../capsule_market/src/work/cache.rs"]
mod cache;
#[path = "../../../capsule_market/src/work/gate.rs"]
mod gate;
#[path = "../../../capsule_market/src/work/listed.rs"]
mod listed;
#[path = "../../../capsule_market/src/work/owned.rs"]
mod owned;
#[path = "../../../capsule_market/src/work/rebuilt.rs"]
mod rebuilt;
#[path = "../../../capsule_market/src/work/rebuilt_read.rs"]
mod rebuilt_read;
#[path = "../../../capsule_market/src/work/refresh.rs"]
mod refresh;
#[cfg(test)]
mod tests;

pub use cache::{Read, WorkCache, NOT_OWNED_RECHECK, WORK_REFRESH_AFTER};
pub use gate::work_gate;
pub use listed::{ListedKey, OnChain, LISTED_REFRESH_AFTER, VIEW_RELEASE_OF};
pub use rebuilt::{REBUILT_MAX, REBUILT_REFRESH_AFTER};
pub use rebuilt_read::{REFUTED, VIEW_CLAIM, VIEW_REBUILT};
pub use refresh::{VIEW_LISTING, VIEW_ORDER};
