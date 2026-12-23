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

#[derive(Clone, Copy)]
/// Navigation actions decoded from the boot menu input.
pub enum Nav {
    Up,
    Down,
    First,
    Last,
    /// A digit key: the entry at this index.
    Jump(usize),
    Enter,
    /// A look bit to flip (display/look.rs).
    Look(u8),
    /// Tab: open or close the detail of the selected entry.
    Detail,
    /// K: start the selected entry, with kernel setup before the kernel.
    Setup,
    /// A key that only stops the countdown.
    Stop,
    None,
}
