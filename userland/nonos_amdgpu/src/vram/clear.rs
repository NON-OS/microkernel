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

/// The clear could not be confirmed: the engine faulted or timed out, or
/// the aperture write did not land.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClearFault;

/// Writes zero over a VRAM range. On the card this is a fill through the
/// copy engine or the VRAM aperture; it returns only once the zeros are
/// visible to the next reader, or reports that they may not be.
pub trait Clear {
    fn clear(&mut self, offset: u64, size: u64) -> Result<(), ClearFault>;
}
