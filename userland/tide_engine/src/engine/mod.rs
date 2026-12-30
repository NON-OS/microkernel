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
//! The engine as the ABI describes it: sessions with their caches, one
//! request each at a time, waves that advance every session with work, and
//! a receipt for each finished request. Where the weights come from is a
//! `Runner` business: resident in memory or riding the tide.

pub mod agents;
mod agents_seen;
mod arrive_on;
mod copy;
mod depart;
mod draft;
pub mod events;
mod finish;
mod hibernate;
mod keep;
mod leave;
mod measure;
mod memo;
mod moved;
mod moved_read;
mod owned;
mod prefix;
mod receipts;
mod record;
mod request;
mod riding;
mod runner;
mod sampled;
mod session;
mod sessions;
mod split;
mod state;
pub mod stats;
mod submit;
mod verdict;
mod wave_plan;

pub use hibernate::Vault;
pub use measure::{cache_bytes, layer_bytes, layer_ns, room, wave_bytes};
pub use owned::Held;
pub use prefix::Prefix;
pub use record::{replay, ReplayError};
pub use request::Request;
pub use riding::Riding;
pub use runner::{Resident, Runner, Streamed};
pub use session::{Draft, Session, SessionSpec};
pub use split::{Cross, Split};
pub use state::{Engine, ModelId, WaveRoom, WAVE_LOGITS, WAVE_ROWS};
pub use submit::Submission;
pub use verdict::{first_divergence, Verdict};
pub use wave_plan::WavePlan;
