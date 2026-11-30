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
//! The repository config file.
//!
//! The remotes a clone records and a push reads back (lenient, parse.rs),
//! and git's own syntax read and written strictly (strict.rs) for values such
//! as the identity a commit is made under. The lenient walk ignores lines it
//! does not recognise rather than reject a file git wrote; the strict reader
//! refuses exactly what git refuses.

mod identity;
mod parse;
mod read;
mod remote;
mod strict;
mod write;

pub use identity::{clean as clean_ident, identity, Identity, IdentityError};
pub use read::remote_url;
pub use remote::set_remote;
pub use strict::{
    entries as config_entries, get as config_get, quote as config_quote, set as config_set,
    ConfigError, Entry as ConfigEntry, SetError as ConfigSetError,
};
