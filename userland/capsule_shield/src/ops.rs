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

//! Each call the wallet makes, on the phones' wallet object.

use shield_wire::Values;

mod account;
mod args;
mod folder;
mod follow;
mod followed;
mod fresh_seen;
mod held;
mod lock;
mod open;
mod open_finish;
mod open_from;
mod pool_address;
mod pool_agree;
mod pool_anchor;
mod pool_args;
mod pool_calls;
mod pool_deposit;
#[cfg(test)]
mod pool_fake_test;
#[cfg(test)]
mod pool_hostile_test;
mod pool_hosts;
mod pool_node;
mod pool_open;
mod pool_owed;
mod pool_pin;
mod pool_received;
mod pool_session;
mod pool_spend;
mod pool_state;
mod pool_sync;
mod pool_units;
#[cfg(test)]
mod pool_world_test;
mod prove;
mod public;
mod publish;
mod quote;
mod remember;
mod review;
mod seen;
mod signed;
mod spend;
mod state;
mod state_history;
mod sync;

pub use args::coin;
pub use follow::follow;
pub use fresh_seen::fresh_address;
pub(crate) use fresh_seen::seen_ahead;
pub(crate) use held::wallet;
pub use lock::lock;
pub use open_from::{open_key, open_words};
pub use pool_address::pool_address;
pub use pool_calls::pool_call;
pub use pool_deposit::pool_deposit;
pub use pool_open::pool_open;
pub use pool_owed::{pool_claim, pool_owed};
pub use pool_received::pool_received;
#[cfg(test)]
pub(crate) use pool_session::GATE;
pub use pool_spend::pool_spend;
pub use pool_state::pool_state;
pub use pool_sync::pool_sync;
pub use prove::{cancel, progress};
pub use public::{confirm, take_back};
pub use quote::quote;
pub use remember::remember;
pub use review::{review_self_settle, review_shield};
pub use signed::signed;
pub use spend::{send, withdraw};
pub use state::state;
pub use sync::sync;

pub type Answer = Result<Values, String>;

fn refuse<T>(why: impl core::fmt::Display) -> Result<T, String> {
    Err(why.to_string())
}
