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

//! The scan planner of the wallet, where its `super::file` is the account
//! file mounted at the crate root.

pub use crate::accounts_file as file;
#[path = "../../../capsule_wallet_nonos/src/wallet/accounts/scan.rs"]
pub mod scan;
#[path = "../../../capsule_wallet_nonos/src/wallet/accounts/scan_read.rs"]
pub mod scan_read;
#[cfg(test)]
mod tests;
