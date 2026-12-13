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

//! The window endpoints of the Terminal (spawn.rs), each declared in the
//! signed manifest (see the terminal Capsule.mk).

use crate::kernel_core::process_spawn::capsule_spawn::InstanceEndpoint;

// Extra window endpoints, each declared in the signed manifest (see the
// terminal Capsule.mk). Ordered, so the lowest-numbered free one is taken.
pub(super) const TERMINAL_INSTANCES: &[InstanceEndpoint] = &[
    InstanceEndpoint {
        name: "app.terminal.1",
        port: 4740,
        reply_inbox: "endpoint.app.terminal.1.reply",
        reply_port: 4741,
    },
    InstanceEndpoint {
        name: "app.terminal.2",
        port: 4742,
        reply_inbox: "endpoint.app.terminal.2.reply",
        reply_port: 4743,
    },
    InstanceEndpoint {
        name: "app.terminal.3",
        port: 4744,
        reply_inbox: "endpoint.app.terminal.3.reply",
        reply_port: 4745,
    },
];
