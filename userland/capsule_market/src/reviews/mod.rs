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

//! The reviews of the Marketplace on this machine (abi/review.md).

mod book;
mod disk;
mod files;
mod keep;
mod key;
mod mine;
mod pool;
mod share;
mod state;
mod status;
mod vfs_disk;
mod writer;

pub use book::PER_LISTING;
pub use files::{MINE, PEERS};
pub use keep::save;
pub use mine::NotMine;
pub use pool::Pool;
pub use share::{page, HEAD};
pub use state::Reviews;
pub use status::{from_only, status};
pub use writer::{time_after, written, NotWritten};
