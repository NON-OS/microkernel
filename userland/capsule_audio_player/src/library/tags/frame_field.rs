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
//! Which field of [`Tags`](super::super::Tags) an ID3v2 frame fills, by its
//! id: the 4-letter ids of 2.3 and 2.4 and the 3-letter ids of 2.2.

pub(super) enum Field {
    Title,
    Artist,
    Album,
    AlbumArtist,
    Track,
    Year,
    Picture,
}

pub(super) fn field(id: &[u8]) -> Option<Field> {
    Some(match id {
        b"TIT2" | b"TT2" => Field::Title,
        b"TPE1" | b"TP1" => Field::Artist,
        b"TALB" | b"TAL" => Field::Album,
        b"TPE2" | b"TP2" => Field::AlbumArtist,
        b"TRCK" | b"TRK" => Field::Track,
        b"TYER" | b"TDRC" | b"TYE" => Field::Year,
        b"APIC" | b"PIC" => Field::Picture,
        _ => return None,
    })
}
