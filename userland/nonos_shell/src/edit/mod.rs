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

//! The line editor: one editor for every NØNOS shell, the remote nsh
//! session and the local terminal alike. It reads the bytes a terminal
//! sends and writes the bytes a terminal draws, so it runs the same over a
//! sealed nsh session as in a terminal emulator's grid.
//!
//! What it gives the person typing:
//! - a two-line prompt with user, host, directory, attestation, jobs and
//!   the last failure (`prompt`);
//! - Emacs-style editing with word moves, cut and put back, undo and redo,
//!   commands over several lines, and bracketed paste (`keys`);
//! - colouring as the line is typed: known and unknown commands, keywords,
//!   flags, quoted text, variables, operators, redirects, existing paths
//!   (`highlight`);
//! - a suggestion from the history after the cursor (`history`);
//! - Tab completion of commands, arguments, paths and variables, with a
//!   menu (`complete`, `menu`);
//! - Ctrl-R search through the history (`search`);
//! - resizing, detaching and attaching without losing anything (`editor`);
//! - UTF-8 where the terminal shows it, ASCII where it does not, decided by
//!   asking the terminal (`Editor::probe_encoding`).
//!
//! Everything the terminal sends is untrusted input: the decoder bounds
//! every sequence and paste, and the painter never writes a character of
//! the line, the prompt or a completion as a control the terminal would act
//! on.

pub mod buffer;
pub mod catalog;
pub mod complete;
pub mod decode;
mod draw;
pub mod editor;
pub mod highlight;
pub mod history;
pub mod join;
pub mod key;
mod keys;
pub mod kill;
pub mod lex;
mod menu;
pub mod paint;
pub mod prompt;
mod search;
pub mod session_catalog;
pub mod shown;
pub mod style;
pub mod undo;
pub mod width;
pub mod width_table;

pub use catalog::{Catalog, Entry, Kind};
pub use editor::{Caps, Editor, Event};
pub use prompt::{Attest, Prompt};
pub use session_catalog::SessionCatalog;
pub use style::Colour;
