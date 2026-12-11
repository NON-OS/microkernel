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

//! What a package record names a file by. A piece of a larger file after
//! the first is named by its path, a `..` component and its number, which
//! no member may name (name.rs): so the first piece holds the path against
//! every other file, and each later piece is held once, by the package
//! that placed it, and taken out with it. A piece is placed only from an
//! image that declares pieces (nonos_app_image VERSION_PIECES): any other
//! package carrying the record is refused, never placed as a file.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_linux_pack::Piece;

pub fn recorded(at: &[u8], piece: Option<Piece>) -> Vec<u8> {
    match piece.filter(|p| p.number > 0) {
        Some(p) => alloc::format!("{}/../{}", String::from_utf8_lossy(at), p.number).into_bytes(),
        None => at.to_vec(),
    }
}

/// Whether the piece record of a file fails its package: one where none are declared.
pub fn undeclared(piece: Option<Piece>, declared: bool) -> bool {
    piece.is_some() && !declared
}
