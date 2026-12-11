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

//! The wire format of the market service, from the side of the client: how a request
//! is framed, which replies are believed, and how each reply body reads.
//!
//! Every reader bounds every length by the bytes that arrived, never by
//! the length a field claims, and returns None rather than panicking.

#![no_std]
#![deny(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]

extern crate alloc;

pub mod app;
pub mod app_ids;
#[cfg(test)]
mod app_ids_tests;
pub mod body;
pub mod bond_code;
mod bytes;
pub mod commerce;
mod commerce_parse;
pub mod header;
pub mod install;
pub mod key_id;
pub mod linux_policy;
pub mod listing;
pub mod logo;
mod lp;
pub mod ops;
pub mod readiness;
#[cfg(test)]
mod readiness_tests;
pub mod reason;
mod rebuilt;
#[cfg(test)]
mod rebuilt_tests;
pub mod release;
mod release_anchors;
pub mod release_escrow;
pub mod reply;
pub mod request;
mod reviews;
#[cfg(test)]
mod reviews_tests;
mod share;
#[cfg(test)]
mod share_tests;
pub mod status;
mod write_review;
#[cfg(test)]
mod write_review_tests;

pub use app::{parse_app, App};
pub use app_ids::{parse_app_ids, AppIds};
pub use body::{listing_body, pair_body, ready_body};
pub use bond_code::BondCode;
pub use commerce::{Commerce, BINDING_VALID, COMMERCE_MATCHES};
pub use commerce_parse::parse_commerce;
pub use header::{HDR_LEN, MAGIC, STATUS_LEN, VERSION};
pub use install::{detail as install_detail, Stage};
pub use linux_policy::{linux_policy_body, parse_linux_policy, LinuxPolicy, MARKET_ARG_LEN};
pub use listing::{parse_list, Entry};
pub use ops::*;
pub use readiness::{parse_readiness, Readiness, GATES, READINESS_LEN};
pub use reason::{installed_line, reason, removal_only, Reason};
pub use rebuilt::Rebuilt;
pub use release::{parse_release, Release};
pub use release_anchors::MAX_PROOF_ANCHORS;
pub use release_escrow::{parse_release_escrow, ReleaseEscrow};
pub use reply::{reply_body, ReplyError};
pub use request::request;
pub use reviews::{parse_reviews, parse_reviews_answer, reviews_answer, reviews_body};
pub use share::{parse_share_answer, parse_share_ask, share_answer, share_ask};
pub use status::{status_name, SERVICE};
pub use write_review::{parse_write_review, write_review_body};
