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

//! the wire of capsule_nox_settle: market_proto
//! 20-byte header under "NSTL", every body LE with every length explicit.
//! READ and INTENT name fixed tables, so no caller chooses what settle calls.

#![no_std]
#![deny(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation
)]
extern crate alloc;

mod async_frame;
mod bytes;
mod callers;
mod chain;
mod channel_state;
mod delivered_log;
mod escrow_held;
mod estimate;
mod fetch;
mod frame;
mod gas;
mod head;
mod header;
mod intent;
mod intent_check;
mod kinds;
mod kinds_work;
mod listing;
pub mod market;
mod opened;
mod opened_log;
mod ops;
mod page;
mod pool_views;
mod purchased;
mod quote;
mod read;
mod receipt;
mod registry_current;
mod registry_log;
mod registry_topics;
mod settled;
mod tuples;
mod two_hosts;
mod url;
mod view;
mod views;

pub use callers::*;
pub use delivered_log::{delivered, keep, DeliveredKeys, DELIVERED, DELIVERED_TOPIC, MAX_KEYS};
pub use escrow_held::{escrow_page, HeldEscrow, ESCROW_IDLE_MS, SEALED_MIN};
pub use estimate::{intent_estimate, is_credit_withdrawal};
pub use fetch::*;
pub use frame::{reply, reply_body, request, status_reply, ReplyError};
pub use head::{Head, HEAD_DEPTH, HEAD_LEN};
pub use header::{parse_header, Header, HDR_LEN, MAGIC, STATUS_LEN, VERSION};
pub use intent::{Intent, MAX_CALLDATA};
pub use intent_check::{admitted, approve_spender, claim_ok, kind_of};
pub use kinds::{Kind, KINDS};
pub use listing::{listing_reply, parse_listing_reply};
pub use opened_log::{CHANNEL_OPENED, CHANNEL_OPENED_TOPIC};
pub use ops::*;
pub use page::Page;
pub use pool_views::PoolSource;
pub use purchased::{Purchased, PURCHASED, PURCHASED_LEN, PURCHASED_TOPIC};
pub use receipt::{confirmed, receipt_logs};
pub use registry_current::{current, LISTED_MAX};
pub use registry_log::{withdrawn, Listed, PUBLISHED, PUBLISHED_TOPIC, WITHDRAWN, WITHDRAWN_TOPIC};
pub use tuples::{LISTING_TUPLE, ORDER_TERMS_TUPLE, POSTURE_TUPLE};
pub use tuples::{REGISTRATION_TUPLE, STATEMENT_TUPLE, VOUCHER_TUPLE};
pub use two_hosts::{agreed, two_hosts, TWO_HOSTS};
pub use url::https_target;
pub use view::{view, view_calldata, Arg, View};
pub use views::VIEWS;
pub use {async_frame::*, chain::*, channel_state::*, gas::*, opened::*, quote::*};
pub use {read::*, settled::*};
