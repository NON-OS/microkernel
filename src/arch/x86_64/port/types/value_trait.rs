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

pub trait PortValue: Copy + Default {
    /// # Safety
    /// `port` is one the caller may drive: the access has no effect on memory, or on a device
    /// another driver owns, that the kernel relies on.
    unsafe fn read_from_port(port: u16) -> Self;
    /// # Safety
    /// `port` is one the caller may drive: the access has no effect on memory, or on a device
    /// another driver owns, that the kernel relies on.
    unsafe fn write_to_port(port: u16, value: Self);
    /// # Safety
    /// `port` is one the caller may drive: the access has no effect on memory, or on a device
    /// another driver owns, that the kernel relies on.
    unsafe fn read_string_from_port(port: u16, buffer: &mut [Self]);
    /// # Safety
    /// `port` is one the caller may drive: the access has no effect on memory, or on a device
    /// another driver owns, that the kernel relies on.
    unsafe fn write_string_to_port(port: u16, buffer: &[Self]);
    fn size() -> usize;
}
