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

//! A holder's grant window and quota: the kernel's own va_window.rs,
//! by path, and quota.rs where dma_wipe's records.rs finds it.

#[cfg(test)]
mod quota_tests;
#[path = "../../../../src/hardware/broker/confine/run_insert.rs"]
pub(crate) mod run_insert;
#[path = "../../../../src/hardware/broker/confine/run_split.rs"]
pub(crate) mod run_split;
#[cfg(test)]
mod tests;
/// The path the run insert is reached by from va_window.rs in the kernel.
mod confine {
    pub(crate) use super::run_insert;
    pub(crate) use super::run_split;
}
#[path = "../../../../src/hardware/broker/va_window.rs"]
pub mod va_window;
