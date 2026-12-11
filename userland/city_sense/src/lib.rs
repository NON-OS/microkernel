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
//! What the city senses of the machine it runs on, as NEVL records: the
//! process table compared look by look (capsules starting and ending, the
//! machine load), the attestation registry (each capsule measurement),
//! and the serial log tail (the refusals of the kernel, the box reports). The
//! capsule makes the calls; this reads the bytes they return.

#![no_std]

extern crate alloc;

pub mod attest;
pub mod lines;
pub mod procstat;
mod sense;
pub mod tail;
pub mod watch;

pub use sense::{Found, Sense};
