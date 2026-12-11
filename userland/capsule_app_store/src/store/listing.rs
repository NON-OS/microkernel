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

//! One row of the catalogue.

use alloc::vec::Vec;

use super::market::{Detail, Readiness, Release};
use super::price::Price;

pub use super::source::Source;

pub struct Listing {
    pub id: Vec<u8>,
    pub measurement: [u8; 32],
    pub name: Vec<u8>,
    /// The verdict of the market capsule across every install gate, taken as given.
    pub ready: bool,
    pub source: Source,
    /// Where an install of it stands, as the system last said.
    pub progress: super::progress::Progress,
    /// The last thing asked for it was an uninstall, so a failure is the
    /// uninstall and Retry asks to uninstall again.
    pub removing: bool,
    /// What the market said about it beyond the list, asked once per
    /// catalogue and kept: selecting it again, or typing a search, asks
    /// nothing.
    pub known: Known,
}

/// The answers kept for one listing. Each is asked once; a None after
/// asking is the silence of the market, shown as such rather than asked again
/// on every frame.
#[derive(Default)]
pub struct Known {
    /// Publisher and description. Asked for every listing in turn, so a
    /// search can match descriptions.
    pub detail: Option<Detail>,
    pub described: bool,
    /// The logo of a Linux listing, asked with the description (OP_GET_LOGO).
    pub logo: Option<super::market::Logo>,
    /// The default release and the install gates, asked when the listing
    /// is first selected.
    pub release: Option<Release>,
    /// The release names this machine as its validator: the person trusted
    /// the developer key that signed it.
    pub vouched: bool,
    pub readiness: Option<Readiness>,
    /// The package hash of the release shown, which its reviews name.
    pub package: Option<[u8; 32]>,
    /// The reviews of the listing, read and checked here (reviews.rs).
    pub reviews: Option<super::reviews::Reviews>,
    /// What the release sells and how, from OP_GET_COMMERCE.
    pub price: Option<Price>,
    /// Whether bonded machines rebuilt the release elsewhere (OP_GET_REBUILT).
    pub rebuilt: Option<nonos_market_proto::Rebuilt>,
    pub judged: bool,
    /// When to ask the gates again while the market reads the bond, and
    /// how many times it has been asked so (fill_order::RECHECKS at most).
    pub recheck_at: Option<u64>,
    /// A work sale handed to the wallet: its gates are asked again until
    /// the market reads the purchase (fill_order::BUY_RECHECKS at most).
    pub buying: bool,
    /// The trust prompt for its developer key is up: the release is read
    /// again on each recheck until it reads as vouched for.
    pub trusting: bool,
    /// The prompt to stop trusting it is up: read again on each recheck
    /// until the release no longer reads as vouched for.
    pub untrusting: bool,
    /// The stars and words of a review the shell was asked to post: the
    /// reviews are read again on each recheck until they show it.
    pub posting: Option<(u8, Vec<u8>)>,
    pub rechecks: u8,
}

impl Listing {
    pub fn new(id: Vec<u8>, measurement: [u8; 32], name: Vec<u8>, ready: bool) -> Listing {
        let source = Source::of(&id);
        let progress = super::progress::Progress::Idle;
        let known = Known::default();
        Listing { id, measurement, name, ready, source, progress, removing: false, known }
    }
}
