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

//! A Launchpad launch the installer is still loading is followed on the
//! shell's turns: the app showing up starts it, an installer that answers a
//! probe with no app fails it, and the deadline ends it either way. Probes
//! back off so the shell never holds more than the kernel's eight places in
//! the installer's reply queue.

mod follow;
mod probes;
mod refused;
mod settle;
mod tools_here;
