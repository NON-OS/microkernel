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

/*
 * A receive or a notification wait that cannot write its result out (a
 * buffer unmapped while it slept) keeps it for the next call of the thread
 * through the same slot, instead of losing a message whose sender was
 * already released or bits already cleared. The shelf of the kernel, mounted.
 */

#[allow(dead_code)]
#[path = "../../../../src/capabilities/undelivered/shelf.rs"]
pub mod shelf;
#[cfg(test)]
mod tests;
