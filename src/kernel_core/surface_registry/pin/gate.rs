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

//! `GATE`: the lock that orders surface attaches against pinning,
//! unmapping and freeing their frames.

use spin::Mutex;

/*
 * Orders attaching a surface against pinning, unmapping and freeing its
 * frames. An attach holds it from the slot check until its mapping is
 * recorded, so every other holder of the gate either sees that record or
 * has already emptied the slot, which makes the attach fail.
 */
pub static GATE: Mutex<()> = Mutex::new(());
