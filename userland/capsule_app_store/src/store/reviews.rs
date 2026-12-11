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

//! The reviews of a listing as its card says them. Every record the market
//! serves is read and checked again here (nonos_review): one refused, or of
//! another listing, is not counted or shown. A review not of the release
//! shown says so, and so does every review while no release is known. The
//! review written on this machine comes first and says so; the words under
//! the reviews say the others were not checked here.

use alloc::vec::Vec;

use nonos_review::read;

/// How many of the newest reviews the card shows.
pub const SHOWN: usize = 3;
pub const HEADING: &str = "Reviews";
pub const SIGNED: &str = "From other machines, not checked on this machine. Each is signed by the \
                          machine that wrote it, so it is not anonymous.";
const NONE_YET: &[u8] =
    b"No reviews yet: a review is written on a machine that installed this app.";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Said {
    pub stars: u8,
    pub text: Vec<u8>,
    /// Not of the release shown, or no release is known to be shown.
    pub other_release: bool,
    /// Written on this machine.
    pub here: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Reviews {
    pub count: usize,
    /// How many came from other machines.
    pub others: usize,
    /// The average stars in tenths, rounded: 43 is 4.3.
    pub tenths: usize,
    pub newest: Vec<Said>,
}

/// The reviews of `listing` among `records` as served, the first `mine`
/// written here, read again; `package` is the release the card shows.
pub fn summed(
    records: &[&[u8]],
    mine: usize,
    listing: &[u8],
    package: Option<[u8; 32]>,
) -> Reviews {
    let read: Vec<_> = records
        .iter()
        .enumerate()
        .filter_map(|(i, r)| read(r).ok().map(|r| (i < mine, r)))
        .filter(|(_, r)| r.listing == listing)
        .collect();
    let count = read.len();
    let others = read.iter().filter(|(here, _)| !here).count();
    let stars: usize = read.iter().map(|(_, r)| usize::from(r.stars)).sum();
    let tenths = match count {
        0 => 0,
        n => (stars.saturating_mul(10).saturating_add(n / 2)) / n,
    };
    let newest = read
        .into_iter()
        .take(SHOWN)
        .map(|(here, r)| Said {
            stars: r.stars,
            other_release: package != Some(r.release),
            text: r.text.replace('\n', " ").into_bytes(),
            here,
        })
        .collect();
    Reviews { count, others, tenths, newest }
}

/// "4.3 of 5 stars from 12 reviews", or what an empty list means.
/// Whether the reviews show one written here with these stars and words.
pub fn shows(r: Option<&Reviews>, (stars, text): &(u8, Vec<u8>)) -> bool {
    let mine = |s: &Said| s.here && s.stars == *stars && s.text == *text;
    r.is_some_and(|r| r.newest.iter().any(mine))
}

pub fn headline(r: &Reviews) -> Vec<u8> {
    if r.count == 0 {
        return NONE_YET.to_vec();
    }
    let noun: &[u8] = if r.count == 1 { b" review" } else { b" reviews" };
    let average = alloc::format!("{}.{} of 5 stars from {}", r.tenths / 10, r.tenths % 10, r.count);
    [average.as_bytes(), noun].concat()
}

/// "5 stars: Quick to open.", marked when written here and when it is not
/// of the release shown.
pub fn said_line(s: &Said) -> Vec<u8> {
    let stars: &[u8] = if s.stars == 1 { b" star" } else { b" stars" };
    let here: &[u8] = if s.here { b" (written here)" } else { b"" };
    let other: &[u8] = if s.other_release { b" (not the release shown)" } else { b"" };
    [&[b'0' + s.stars.min(9)][..], stars, here, other, b": ", &s.text].concat()
}
