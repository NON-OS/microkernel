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

//! The softmac station a Wi-Fi driver runs on: scanning, joining,
//! roaming, the session, the control port, and its counts.

pub mod assoc;
pub mod control;
pub mod engine;
mod env;
pub mod join;
pub mod radio;
pub mod roam;
pub mod scanner;
pub mod session;
pub mod stats;
pub use assoc::{beacon_interval, Association};
pub use engine::SoftStation;
pub use radio::{ChipKey, Crypto, Env, Radio, RxInfo};
pub use stats::LinkStats;
