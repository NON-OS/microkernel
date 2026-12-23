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

//! Keys in kernel setup, from the keyboard or a serial console the firmware
//! reads as one. Letters stand in for the arrows, F10 and Esc on a serial
//! line that does not carry them.

use uefi::prelude::*;
use uefi::proto::console::text::{Input, Key as Firmware, ScanCode};

use super::flow::Key;
use crate::display::tui::setup::Key as Move;

pub(super) fn poll(bs: &BootServices) -> Option<Key> {
    let handle = bs.get_handle_for_protocol::<Input>().ok()?;
    let mut input = bs.open_protocol_exclusive::<Input>(handle).ok()?;
    match input.read_key() {
        Ok(Some(Firmware::Special(code))) => Some(special(code)),
        Ok(Some(Firmware::Printable(ch))) => char::from_u32(u16::from(ch) as u32).map(printable),
        _ => None,
    }
}

fn special(code: ScanCode) -> Key {
    match code {
        ScanCode::UP => Key::Move(Move::Up),
        ScanCode::DOWN => Key::Move(Move::Down),
        ScanCode::LEFT => Key::Move(Move::Left),
        ScanCode::RIGHT => Key::Move(Move::Right),
        ScanCode::PAGE_DOWN => Key::Move(Move::NextSection),
        ScanCode::PAGE_UP => Key::Move(Move::PrevSection),
        ScanCode::FUNCTION_10 => Key::Save,
        ScanCode::ESCAPE => Key::Esc,
        _ => Key::Other,
    }
}

fn printable(ch: char) -> Key {
    match ch.to_ascii_lowercase() {
        '\r' | '\n' => Key::Enter,
        '\t' => Key::Move(Move::NextSection),
        'k' => Key::Move(Move::Up),
        'j' => Key::Move(Move::Down),
        'h' => Key::Move(Move::Left),
        'l' => Key::Move(Move::Right),
        'u' => Key::Undo,
        's' => Key::Save,
        'q' | '\u{1b}' => Key::Esc,
        _ => Key::Other,
    }
}
