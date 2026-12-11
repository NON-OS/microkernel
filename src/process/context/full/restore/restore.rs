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

//! `Context::restore`: validates the context (fatal on failure), sanitizes
//! RFLAGS, marks the restore and jumps into `context_restore_asm`.

use super::super::definition::Context;
use super::super::restore_asm::context_restore_asm;

impl Context {
    pub fn restore(&self) -> ! {
        if let Err(e) = self.validate() {
            crate::sys::serial::println(b"[FATAL] Context restore failed");
            crate::sys::serial::println(e.as_bytes());
            crate::boot::panic::fatal()
        }
        let mut safe_ctx = *self;
        safe_ctx.rflags = Self::sanitize_rflags(safe_ctx.rflags);
        super::super::save::set_restored_flag();
        context_restore_asm(&safe_ctx as *const Context)
    }
}
