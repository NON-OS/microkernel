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
//! The Settings card text and the widths it is laid out in: the tokens, the
//! note breaker and the window the capsule asks for, as the capsule has them.

// The settings mount (settings_schema.rs, settings_ui.rs) carries each of
// these; they are named here, not mounted a second time.
pub use crate::settings::manifest;
pub use crate::settings::ui::{field_note_system, metrics, note_wrap};
