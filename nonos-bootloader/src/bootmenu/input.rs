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

use uefi::prelude::*;
use uefi::proto::console::text::{Input, Key, ScanCode};

use super::nav::Nav;
use crate::display::look;

pub(super) fn poll(bs: &BootServices) -> Nav {
    let Ok(handle) = bs.get_handle_for_protocol::<Input>() else {
        return Nav::None;
    };
    let Ok(mut input) = bs.open_protocol_exclusive::<Input>(handle) else {
        return Nav::None;
    };
    match input.read_key() {
        Ok(Some(Key::Special(code))) => special(code),
        Ok(Some(Key::Printable(ch))) => printable(u16::from(ch)),
        _ => Nav::None,
    }
}

fn special(code: ScanCode) -> Nav {
    match code {
        ScanCode::UP => Nav::Up,
        ScanCode::DOWN => Nav::Down,
        ScanCode::HOME | ScanCode::PAGE_UP => Nav::First,
        ScanCode::END | ScanCode::PAGE_DOWN => Nav::Last,
        _ => Nav::Stop,
    }
}

fn printable(ch: u16) -> Nav {
    match char::from_u32(ch as u32) {
        Some('\r') | Some('\n') => Nav::Enter,
        Some('\t') => Nav::Detail,
        Some('w') | Some('W') | Some('k') | Some('K') => Nav::Up,
        Some('s') | Some('S') | Some('j') | Some('J') => Nav::Down,
        Some(d @ '1'..='9') => Nav::Jump(d as usize - '1' as usize),
        Some('t') | Some('T') => Nav::Look(look::LARGE),
        Some('c') | Some('C') => Nav::Look(look::CONTRAST),
        Some('m') | Some('M') => Nav::Look(look::STILL),
        Some(_) => Nav::Stop,
        None => Nav::None,
    }
}
