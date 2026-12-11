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

//! `log_simd_exception`: logs a SIMD floating point fault with the redacted
//! RIP and the MXCSR value.

use crate::interrupts::handlers::exceptions::context::ExceptionContext;
use crate::security::observability::redact::redact_address;

pub(crate) fn log_simd_exception(ctx: &ExceptionContext, mxcsr: u32) {
    crate::log::logger::log_warning!(
        "SIMD FP Exception at {}: MXCSR={:#x}",
        redact_address(ctx.instruction_pointer),
        mxcsr
    );
}
