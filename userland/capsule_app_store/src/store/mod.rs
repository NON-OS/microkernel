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

//! The marketplace window: the catalogue the market capsule serves, its three
//! namespaces, and why any one listing can or cannot be installed on this machine.

mod app;
mod asked;
mod asked_label;
mod built_here;
mod channel_held;
mod developer_key;
pub mod draft;
mod enrol_call;
mod event;
mod event_actions;
mod event_click;
mod event_hover;
mod event_keys;
mod event_rows;
mod event_search;
mod event_tab;
mod fetch_status;
mod fill;
mod fill_order;
mod fill_step;
mod gate_by;
mod gate_words;
pub(crate) mod install;
mod install_direct;
mod install_primary;
mod install_remove;
pub mod listing;
mod local_send;
mod local_start;
pub(crate) mod logos_kept;
mod machine;
mod manifest;
pub mod market;
mod meter_call;
mod model_card;
mod model_weights;
mod next_step;
mod order_line;
mod order_watch;
mod orders;
mod payee;
mod poll;
pub mod price;
pub mod progress;
mod progress_text;
mod proof;
mod purchase;
mod purchase_names;
mod purchase_said;
mod reasons;
mod rebuilt;
mod refused;
mod release_send;
mod release_start;
mod review_said;
mod review_send;
mod reviews;
mod route_offer;
pub mod search;
mod source;
pub mod state;
mod state_move;
mod state_ops;
mod state_refresh;
mod state_select;
mod state_window;
mod tab;
mod tier_fit;
mod tone;
mod trust_ask;
mod trust_said;
mod trust_send;
pub mod ui;
mod verdict;
mod vouched;

pub use app::Store;
