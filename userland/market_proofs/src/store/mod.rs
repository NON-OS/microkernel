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

//! The pure parts of the marketplace window, mounted where the capsule keeps
//! them: the search, a listing and what is known of it, the order the
//! market is asked in, and install progress.

pub mod market {
    pub use nonos_market_proto::{logo::Logo, App as Detail, Readiness, Release};
}

#[path = "../../../capsule_app_store/src/store/search.rs"]
pub mod search;

#[path = "../../../capsule_app_store/src/store/listing.rs"]
pub mod listing;
#[path = "../../../capsule_app_store/src/store/source.rs"]
pub mod source;
/* The logos a refresh keeps. */
#[path = "../../../capsule_app_store/src/store/logos_kept.rs"]
pub mod logos_kept;
/* The developer key id the card of an app built here shows. */
#[cfg(test)]
#[path = "../../../capsule_app_store/src/store/developer_key.rs"]
pub mod developer_key;
/* The build record the card of an app built and vouched for here shows. */
#[cfg(test)]
#[path = "../../../capsule_app_store/src/store/built_here.rs"]
pub mod built_here;

/* The reviews a card shows, each read and checked again. */
#[path = "../../../capsule_app_store/src/store/reviews.rs"]
pub mod reviews;

#[path = "../../../capsule_app_store/src/store/price.rs"]
pub mod price;

/* The payee a paid listing pays, as the consent of the wallet will name it. */
#[path = "../../../capsule_app_store/src/store/payee.rs"]
pub mod payee;

#[path = "../../../capsule_app_store/src/store/verdict.rs"]
pub mod verdict;

#[path = "../../../capsule_app_store/src/store/reasons.rs"]
pub mod reasons;
/* Each install gate in words, as its row in the detail pane says it. */
#[path = "../../../capsule_app_store/src/store/gate_words.rs"]
pub mod gate_words;
/* Who passed the catalogue gates: the operator, this machine or the chain. */
#[path = "../../../capsule_app_store/src/store/gate_by.rs"]
pub mod gate_by;
/* Whether the release shown names this machine as its validator. */
#[path = "../../../capsule_app_store/src/store/vouched.rs"]
pub mod vouched;
/* Which listings Enter starts through the Terminal, and its answers. */
#[path = "../../../capsule_app_store/src/store/local_start.rs"]
pub mod local_start;
#[path = "../../../capsule_app_store/src/store/release_start.rs"]
pub mod release_start;
/* Which listings Enter asks the shell to trust, the body, and its answers. */
#[path = "../../../capsule_app_store/src/store/trust_ask.rs"]
pub mod trust_ask;
#[path = "../../../capsule_app_store/src/store/trust_said.rs"]
pub mod trust_said;
/* A review written here: the keys of the draft, and what the shell said. */
#[path = "../../../capsule_app_store/src/store/draft.rs"]
pub mod draft;
#[path = "../../../capsule_app_store/src/store/review_said.rs"]
pub mod review_said;

/* What the store says after asking, and which listings the wallet buys. */
#[path = "../../../capsule_app_store/src/store/asked.rs"]
pub mod asked;
#[path = "../../../capsule_app_store/src/store/asked_label.rs"]
pub mod asked_label;
#[path = "../../../capsule_app_store/src/store/channel_held.rs"]
pub mod channel_held;
#[path = "../../../capsule_app_store/src/store/order_line.rs"]
pub mod order_line;
#[path = "../../../capsule_app_store/src/store/purchase_names.rs"]
pub mod purchase_names;
#[path = "../../../capsule_app_store/src/store/purchase_said.rs"]
pub mod purchase_said;

#[path = "../../../capsule_app_store/src/store/tab.rs"]
pub mod tab;

#[path = "../../../capsule_app_store/src/store/progress.rs"]
pub mod progress;

#[path = "../../../capsule_app_store/src/store/fill_order.rs"]
pub mod fill_order;
#[path = "../../../capsule_app_store/src/store/next_step.rs"]
pub mod next_step;
#[path = "../../../capsule_app_store/src/store/rebuilt.rs"]
pub mod rebuilt;

/* What the status line says when the system refuses a request outright. */
#[path = "../../../capsule_app_store/src/store/refused.rs"]
pub mod refused;

/* What the catalogue pane says when the market brought nothing back. */
#[path = "../../../capsule_app_store/src/store/market/failure.rs"]
pub mod failure;

/* Where the pointer is and what a click there acts on, over a stand-in for
 * the state of the window. */
pub mod state;
pub mod ui;
