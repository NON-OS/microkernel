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

//! Where the reviews and the review key are kept: the folder of the market,
//! which only the market reaches (capsule_vfs store/owned/trees.rs).

use nonos_review::MAX_LEN;

use super::book::TOTAL;
use super::mine::MINE_MAX;

pub const DIR: &[u8] = b"/nonos/marketplace/local";

/// A file of reviews: where it is, its side file, where a bad one is set
/// aside, its largest size, and what the log calls its records.
pub struct File {
    pub path: &'static [u8],
    pub side: &'static [u8],
    pub aside: &'static [u8],
    pub max: usize,
    pub what: &'static [u8],
}

pub const PEERS: File = File {
    path: b"/nonos/marketplace/local/reviews.nrvs",
    side: b"/nonos/marketplace/local/reviews.nrvs.new",
    aside: b"/nonos/marketplace/local/reviews.nrvs.bad",
    max: 2 + TOTAL * (2 + MAX_LEN),
    what: b"the reviews from other machines",
};

pub const MINE: File = File {
    path: b"/nonos/marketplace/local/reviews.mine.nrvs",
    side: b"/nonos/marketplace/local/reviews.mine.nrvs.new",
    aside: b"/nonos/marketplace/local/reviews.mine.nrvs.bad",
    max: 2 + MINE_MAX * (2 + MAX_LEN),
    what: b"the reviews written here",
};

pub const KEY: &[u8] = b"/nonos/marketplace/local/review.key";
pub const KEY_SIDE: &[u8] = b"/nonos/marketplace/local/review.key.new";
/// Where a kept key that is not 32 bytes is set aside, never written over.
pub const KEY_ASIDE: &[u8] = b"/nonos/marketplace/local/review.key.bad";
/// The most of a bad key file read to set it aside.
pub const KEY_READ_MOST: usize = 4096;
