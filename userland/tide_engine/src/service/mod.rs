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
//! engine.tide as bytes in and bytes out: a request frame decoded, the
//! call made on the engine of the model it names, the reply encoded. The
//! service owns no transport, files or threads; the program that hosts it
//! (the engine capsule, or a test) brings models, runners and a vault
//! through `Host`, and runs the waves between messages.

mod dispatch;
mod finished;
mod host;
mod jury;
mod models;
mod moving;
mod night;
mod requests;
mod sessions;
mod sources;
mod table;
mod text;
mod waves;

pub use host::Host;
pub use table::Service;

/// The caller the host of the engine speaks as when it drives its own service
/// (a gate at start): 0, which no IPC sender is, so no client names its
/// sessions. It is the service itself, never an exited process, and its
/// sessions are never reaped, whatever the host says of pid 0.
pub const OWN: u32 = 0;
