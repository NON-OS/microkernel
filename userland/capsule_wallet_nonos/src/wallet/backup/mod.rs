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

//! The encrypted backup of the recovery words (nonos_backup): the person
//! types a password twice, the keyring makes the file on its worker
//! thread, the wallet writes it beside the old backup, reads it back and
//! has the keyring open it once, and only then names it the backup. The
//! screen is painted and answers the whole time; the passwords are wiped
//! on every way out. A saved file can be opened again with the password
//! typed anew (retype), and a wallet restored from one (restore).

pub mod flow;
mod keyring;
pub mod press;
pub mod restore;
pub mod restore_calls;
pub mod restore_press;
mod retype;

pub use flow::{Flow, Step};
pub use keyring::{save, tick};
pub use restore::Restore;
