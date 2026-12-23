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

//! The terms of the system and of what it carries from others.

use alloc::format;
use alloc::string::String;
use alloc::vec;

use super::Kind::{Text, Value};
use super::{row, words, Group, Sheet};
use crate::about::data::third_party::{Component, COMPONENTS};
use crate::about::data::{license, product};

pub fn licenses() -> Sheet {
    let own = vec![
        row("License", words(license::SPDX), Value),
        row("Copyright", words(product::COPYRIGHT), Text),
        row("On the web", words(license::URL), Text),
    ];
    let other = |c: &Component| {
        row(words(c.name), format!("{}, {}", words(c.role), words(c.license)), Text)
    };
    let groups = vec![
        Group { caption: "", rows: own },
        Group { caption: "From others", rows: COMPONENTS.iter().map(other).collect() },
    ];
    let note = String::from(words(license::NAME));
    Sheet { title: "Licenses", note, groups, text: license::TEXT }
}
