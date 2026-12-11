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

//! The NS16550 driver: `Ns16550`, configuration, receive, transmit, the
//! interrupt drain and the console `init_uart`/`putc`/`getc` calls.

mod api;
mod config;
mod constants;
mod device;
mod interrupt;
mod rx;
mod tx;

pub use api::{getc, init_uart, putc, puts};
pub use device::Ns16550;
pub use interrupt::handle_uart_interrupt;
