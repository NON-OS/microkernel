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
//! The one-id body that close_model, cancel, hibernate, resume,
//! close_session and receipt take, and that open_session and submit return.

use crate::{Body, Reader, WireError, Writer};

/// A model handle, session id or request id; never 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle {
    pub id: u64,
}

impl Body for Handle {
    const SIZE: usize = 8;

    fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u64(self.id)
    }

    fn get(r: &mut Reader) -> Result<Self, WireError> {
        match r.u64()? {
            0 => Err(WireError::BadValue),
            id => Ok(Handle { id }),
        }
    }
}
