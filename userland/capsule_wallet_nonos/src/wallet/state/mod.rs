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

mod account_set;
pub mod agree;
mod broadcast;
mod chain_reads;
mod custody;
mod default_net;
mod empty_rail;
mod filter_rails;
mod focus;
mod forget_live;
mod frame;
mod hydrate;
mod key_screens;
mod live_view;
mod net_view;
mod network;
mod new;
mod rail;
mod rail_allowed;
mod record_tx;
mod restore;
pub(crate) use restore::reopen;
mod restore_opened;
mod restore_words;
mod send_form;
pub mod shield_log;
pub mod shield_ui;
mod shield_ui_consts;
mod shield_ui_parts;
mod shield_ui_pool;
mod shield_ui_spend;
mod shield_ui_types;
pub mod side;
mod side_lit;
mod signed_tx;
mod stake_form;
mod swap_form;
mod types;
mod vault_state;
mod views;

pub use default_net::default_net;
pub use hydrate::hydrate;
pub use live_view::needs_live_data;
pub use network::{forget_live, switch_network, switch_to};
pub use new::new_state;
pub use record_tx::record_tx;
pub use types::{
    Rail, State, MAX_RAILS, SEND_FIELD_AMOUNT, SEND_FIELD_TO, VIEW_ACCOUNTS, VIEW_ACTIVITY,
    VIEW_BACKUP, VIEW_EXPORT, VIEW_HOME, VIEW_IMPORT, VIEW_METER, VIEW_NOX, VIEW_PUBLISHER,
    VIEW_PURCHASE, VIEW_RECEIVE, VIEW_RECOVER, VIEW_RESTORE, VIEW_SEND, VIEW_SETTINGS, VIEW_SHIELD,
    VIEW_SWAP, WORDS_HELD, WORDS_NONE, WORDS_UNREAD,
};
