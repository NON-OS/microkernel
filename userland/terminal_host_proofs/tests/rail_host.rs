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
//
// Host-side harness for the rail's telemetry decoders and the figures it
// shows from them.
//
// The list geometry, its hit-test and the scrolled column now draw through the
// toolkit, which this crate does not link; they are proven in
// `terminal_line_proofs` (rail_*_tests.rs). The formatters are covered by
// `rail_fmt_host.rs`.

#[path = "rail_host/disk.rs"]
mod disk;
#[path = "rail_host/memory.rs"]
mod memory;
#[path = "rail_host/mounts.rs"]
mod mounts;
#[path = "rail_host/mounts_paint.rs"]
mod mounts_paint;
#[path = "rail_host/net.rs"]
mod net;
#[path = "rail_host/support.rs"]
mod support;
#[path = "rail_host/unsupported.rs"]
mod unsupported;

use mounts::{rail, term};
use mounts_paint::paint;
