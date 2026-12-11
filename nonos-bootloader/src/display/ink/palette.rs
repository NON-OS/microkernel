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

//! The NØNOS palette for dark grounds, by the names the loader screens use.
//! Every value is a token of the brand crate (nonos-brand-spec), the one source
//! setup, the installer and the desktop draw from too.

pub use nonos_brand_spec::palette::{
    BAD, BAD_SOFT, CYAN, DEEP_TEAL, GROUND, GROUND_FOOT, HILITE, RAISED, SURFACE, TEXT, TEXT_2,
    TEXT_3, WARN,
};

/// Paper at 12%: rules and outlines.
pub const BORDER: u32 = nonos_brand_spec::palette::RULE;
pub const ACCENT: u32 = CYAN;
/// Cyan at a fifth, for fills under a selection.
pub const ACCENT_SOFT: u32 = nonos_brand_spec::palette::CYAN_SOFT;
pub const OK: u32 = CYAN;
