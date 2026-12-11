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

//! The Mesh, the pairing of two machines on one local link.
//!
//! One machine shows an eight-digit code on its console ([`Shows`]) and its
//! user types it on the other ([`Types`]). The two exchange an X-Wing key
//! and then prove the code to each other one digit a round, under a key
//! only the two ends of that exchange hold, so a machine in the middle
//! proves nothing to either side. What comes out is a [`Pair`]: a name, a
//! sealed frame each way, and a door that admits the other machine alone.
//! [`carry`] and [`Gather`] move the image of a thought over the pair, and
//! [`split`] and [`send_states`] run one model across the two.
//! [`seal_backup`], [`lend`] and [`Shelf`] keep sealed backups of each
//! machine on the other, and [`open_backup`] takes one back.
//!
//! Every packet passes the local link rule before a byte of it is read
//! ([`Door`]): a link-local address, and the hop limit it was sent with.
//!
//! The crate does no input or output and draws no randomness: the caller
//! moves the bytes and hands in fresh random bytes for each attempt.

#![no_std]

extern crate alloc;

mod backup;
mod carry;
mod code;
mod commit;
mod error;
mod keys;
mod lend;
mod link;
mod pair;
mod shelf;
mod shows;
mod split;
mod states;
mod types;
mod waits;
mod wire;

pub use backup::{open_backup, seal_backup, NAME};
pub use carry::{carry, Gather, CHUNK, LAST, MOST, PART};
pub use code::{Code, DIGITS};
pub use error::MeshError;
pub use lend::{ask, given, kept, lend, ASK, GIVE, GIVE_END, KEEP, KEEP_END, KEPT};
pub use link::{Addr, Door, Seen, HOPS};
pub use pair::{Pair, Step};
pub use shelf::Shelf;
pub use shows::{Shows, ShowsFresh};
pub use split::{split, Machine};
pub use states::{gather_states, send_states, states, STATES, STATES_END};
pub use types::{Types, TypesFresh};

#[cfg(test)]
mod tests;
