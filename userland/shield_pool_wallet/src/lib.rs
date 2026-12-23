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

//! The wallet of the depth 26 shielded pool. A [`Session`] holds the keys
//! the recovery words open and the pool as those keys see it; [`Session::sync`]
//! reads the logs of the pool through a [`Chain`], the one way to ask a
//! node, which the caller supplies. Nothing here opens a connection or
//! writes a file, and a reply that is not what was asked for stops the read
//! with the session as it was after the last whole page.

mod chain;
mod deposit;
mod held;
mod operation;
mod owed;
mod pages;
mod received;
mod session;
mod spend;
mod stake;
mod stop;
mod sync;
mod unit;

pub use chain::Chain;
pub use deposit::{deposit, Call, Deposit};
pub use held::Held;
pub use owed::{claim, owed, Payee};
pub use received::{Received, RECEIVED_MAX};
pub use session::Session;
pub use shielded_pool_core::account::Gas;
pub use shielded_pool_core::pool::Pool;
pub use shielded_pool_core::transfer::{prove, Built, Proved, Stage};
pub use stake::stake;
pub use stop::Stop;
pub use sync::Synced;
pub use unit::unit;
