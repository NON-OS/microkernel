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

mod answer;
mod bond_gate;
pub(crate) mod caller;
mod dispatch;
mod eip1559;
pub(crate) mod ethaddr;
mod field32;
mod handlers;
pub(crate) mod hd;
pub(crate) mod history_key;
mod key_gate;
mod new_wallet;
mod new_words;
mod reap;
mod registry;
mod rlp;
mod runner;
mod secp;
pub(crate) mod take_backup;
mod typed;
mod vault_gate;
mod wallet_rail;
mod wipe;
pub(crate) mod words_addresses;
pub(crate) mod words_own;
mod zeroize;

pub(crate) use caller::resolve_caller;
#[cfg(feature = "dev-publish")]
pub(crate) use registry::owner_of;
pub use runner::run;
