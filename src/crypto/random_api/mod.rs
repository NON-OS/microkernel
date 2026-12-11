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

//! The random API: basic byte draws, an entropy size check, hardware
//! mixing, platform counters and wallet entropy generation.

mod basic;
mod entropy_check;
mod hardware_mix;
mod platform;
mod wallet;

pub use basic::{fill_bytes, get_bytes, get_bytes_checked, get_bytes_secure, get_vec_secure};
pub use wallet::generate_wallet_entropy;
