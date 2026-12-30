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
//! The room the live log keeps ahead of it. A buffer that doubles when full
//! takes the heap up by all it holds in one step, a step the longer the City
//! stays open; the live log grows by ROOM at a time instead, before a look
//! or a written act could run it out, so the heap of an open City only ever
//! rises by what it recorded, a step of ROOM at most.

use nonos_eventlog::LogWriter;

/// The step the live log grows by.
pub const ROOM: usize = 32 << 10;

/// Grows `log` by ROOM when less than half of that is left in it.
pub fn keep_room(log: &mut LogWriter) {
    if log.spare() < ROOM / 2 {
        log.reserve(ROOM);
    }
}
