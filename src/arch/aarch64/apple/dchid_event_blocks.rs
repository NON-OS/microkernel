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

//! The blocks of an init event (dchid_event.rs): an interface HID
//! descriptor, the GPIO it needs, and its product name.

use super::dchid_event::cstr;

const GPIO_NAME: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block<'a> {
    Descriptor(&'a [u8]),
    GpioRequest {
        id: u16,
        name: &'a [u8],
    },
    /// The product name, without its NUL; None when it has none.
    Product(Option<&'a [u8]>),
    Terminator,
    Unknown(u16),
}

/// The blocks of an init event: each a le16 type, a le16 length, then that many
/// bytes, up to a terminator or a block that does not fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blocks<'a>(pub(super) &'a [u8]);

impl<'a> Iterator for Blocks<'a> {
    type Item = Block<'a>;

    fn next(&mut self) -> Option<Block<'a>> {
        let h = self.0.get(..4)?;
        let (kind, len) =
            (u16::from_le_bytes([h[0], h[1]]), usize::from(u16::from_le_bytes([h[2], h[3]])));
        let Some(body) = self.0.get(4..4 + len) else {
            self.0 = &[];
            return None;
        };
        self.0 = &self.0[4 + len..];
        Some(match kind {
            0 => Block::Descriptor(body),
            1 => match body.get(..4 + GPIO_NAME) {
                Some(r) => {
                    Block::GpioRequest { id: u16::from_le_bytes([r[2], r[3]]), name: cstr(&r[4..]) }
                }
                None => Block::Unknown(kind),
            },
            2 => {
                self.0 = &[];
                Block::Terminator
            }
            7 => Block::Product(body.split_last().filter(|(&nul, _)| nul == 0).map(|(_, s)| s)),
            k => Block::Unknown(k),
        })
    }
}
