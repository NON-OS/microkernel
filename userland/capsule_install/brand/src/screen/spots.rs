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

//! Where a frame can be pressed, noted as it is drawn: the rows of a list
//! and the keys along the bottom. A press means the key a keyboard would
//! have sent, so a pointer reaches nothing the keys do not.

use alloc::vec::Vec;
use core::cell::RefCell;

/// What a press on a spot stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// The row this many below the selected one, above it when negative.
    Row(i32),
    /// This key.
    Key(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub press: Press,
}

/// The spots of the frame last drawn.
#[derive(Default)]
pub struct Spots(RefCell<Vec<Spot>>);

impl Spots {
    pub fn clear(&self) {
        self.0.borrow_mut().clear();
    }

    pub fn add(&self, spot: Spot) {
        self.0.borrow_mut().push(spot);
    }

    pub fn all(&self) -> Vec<Spot> {
        self.0.borrow().clone()
    }

    /// What a press at (`x`, `y`) stands for, the last drawn on top.
    pub fn at(&self, x: i32, y: i32) -> Option<Press> {
        let (x, y) = (u32::try_from(x).ok()?, u32::try_from(y).ok()?);
        let on = |s: &&Spot| (s.x..s.x + s.w).contains(&x) && (s.y..s.y + s.h).contains(&y);
        self.0.borrow().iter().rev().find(on).map(|s| s.press)
    }
}

/// The key a name on the line of keys stands for; none for one that names
/// several, as the arrows do. Of two that do the same, the first.
pub fn key_named(name: &str) -> Option<u32> {
    let first = name.split(" or ").next().unwrap_or(name);
    match first {
        "Enter" => Some(0x0D),
        "Esc" => Some(0x1B),
        "Tab" => Some(0x09),
        "Space" => Some(0x20),
        "Backspace" => Some(0x08),
        one if one.len() == 1 => one.bytes().next().map(|b| u32::from(b.to_ascii_lowercase())),
        _ => None,
    }
}
