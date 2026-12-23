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

//! More accounts from one phrase. Account 0 is the one the phrase was made
//! or restored with; the keyring derives account i (m/44'/60'/0'/0/i) from
//! the words it keeps beside it, so the same words open the same accounts
//! here, on a phone and in any Ethereum wallet. The open account is the one
//! every screen, signature and shield request uses.

mod account;
mod add;
pub mod file;
pub mod key_status;
mod open;
mod restore;
pub mod scan;
pub mod scan_read;
pub mod scan_run;
pub mod scan_said;
mod settle_account;
mod words;

pub use account::{ensure_root, reset_root, root_id, Account};
pub use add::{add, Added};
pub use open::{forget_signed, listed, save, save_mark, signed, signing, switch};
pub use restore::{restore, resume};
pub use scan_run::{begin as begin_scan, job as scan_job, press as press_scan, Scan};
pub use settle_account::{ensure_settle, sends_here, settle, settle_that_sent, signer};
pub use words::words;
