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

//! The consent strip of the kernel as a VRAM driver shows it, once the claim
//! of the driver took the scanout: how to read the answer of `MkConsentBand`
//! (`answer`) and what the driver does with the rows it keeps (`Strip`).
//! The call itself goes through the libc of the driver.

mod answer;
mod strip;

pub use answer::{answer, Answer, ROWS_MAX};
pub use strip::{Heed, Strip};

#[cfg(test)]
mod tests;
