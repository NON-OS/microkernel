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

//! The layout of the surface types that cross the typed user copies, kept
//! beside types.rs: each is `Plain` through `plain!`, which fails the
//! build unless its size is the sum of the field types listed, so it has no
//! padding, and the offset of each field is checked where the C layout puts it,
//! so a field added, moved or retyped in types.rs fails here as written.

use core::mem::offset_of;

use super::types::{InputEvent, SurfaceDescriptor};

crate::plain!(SurfaceDescriptor: u32, u32, u32, u32, u64, u64, u64, u32, u32);
crate::plain!(InputEvent: u16, u16, u32, i32, i32, i32, i32, u64);

const _: () = {
    assert!(offset_of!(SurfaceDescriptor, width) == 0);
    assert!(offset_of!(SurfaceDescriptor, height) == 4);
    assert!(offset_of!(SurfaceDescriptor, stride) == 8);
    assert!(offset_of!(SurfaceDescriptor, format) == 12);
    assert!(offset_of!(SurfaceDescriptor, byte_len) == 16);
    assert!(offset_of!(SurfaceDescriptor, base_va) == 24);
    assert!(offset_of!(SurfaceDescriptor, flags) == 32);
    assert!(offset_of!(SurfaceDescriptor, owner_pid) == 40);
    assert!(offset_of!(SurfaceDescriptor, writable) == 44);
    assert!(core::mem::size_of::<SurfaceDescriptor>() == 48);
};

const _: () = {
    assert!(offset_of!(InputEvent, kind) == 0);
    assert!(offset_of!(InputEvent, flags) == 2);
    assert!(offset_of!(InputEvent, code) == 4);
    assert!(offset_of!(InputEvent, x) == 8);
    assert!(offset_of!(InputEvent, y) == 12);
    assert!(offset_of!(InputEvent, delta_x) == 16);
    assert!(offset_of!(InputEvent, delta_y) == 20);
    assert!(offset_of!(InputEvent, timestamp_ns) == 24);
    assert!(core::mem::size_of::<InputEvent>() == 32);
};
