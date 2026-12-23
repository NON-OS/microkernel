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

//! One disk as a row of the list: what it calls itself and its size, and
//! under it the bus, the serial and what it holds now. A row that is not a
//! target says why in place of what it holds, and is dim.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_blk_client::Disk;
use nonos_brand::screen::rows::Row;

use super::reason::renamed;
use crate::install::format::bytes;
use crate::install::ui::disk::{name, place};
use crate::install::ui::latin::latin;

/// The text of one row, in the bytes a row takes.
pub struct Said {
    name: Vec<u8>,
    size: Vec<u8>,
    help: Vec<u8>,
    shut: bool,
}

impl Said {
    pub fn row(&self) -> Row<'_> {
        let Said { name, size, help, shut } = self;
        Row { name, value: size, help, shut: *shut, ..Row::default() }
    }
}

pub fn said(d: &Disk) -> Said {
    let size = if d.bytes() > 0 { bytes(d.bytes()) } else { String::new() };
    let help = match &d.fault {
        None => format!("{}. Now: {}.", place(d), renamed(d.contents.text())),
        Some(why) if d.bytes() > 0 => format!("{}. Not offered: {}.", place(d), renamed(why)),
        Some(why) => renamed(why),
    };
    let shut = d.device.is_none();
    Said { name: latin(&name(d)), size: latin(&size), help: latin(&help), shut }
}
