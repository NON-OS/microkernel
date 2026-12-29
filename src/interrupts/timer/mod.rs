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

//! The timer layer: the tick counter and clock, tick hooks, the on-screen
//! heartbeat, and the entry points for timer and wake interrupts.

pub(crate) mod clock;
pub mod heartbeat;
#[cfg(feature = "nonos-dev-attest")]
pub(crate) mod held_off;
#[cfg(feature = "nonos-dev-attest")]
pub mod held_off_rule;
pub mod hooks;
mod stall;
pub mod stall_rule;
pub mod state;
pub mod tick;

pub use hooks::{clear_tick_hook, init, set_tick_hook, TickHook};
pub use state::{get_ticks as tick_count, reset_ticks, TICK_COUNT};
pub use tick::{on_timer_fire, on_timer_interrupt, on_wake_interrupt, tick, wake_due};
