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

//! The menu bar's battery label, and the lines a tooltip or a screen reader
//! says for its battery and network icons, the time left among them, apart from the syscall so the
//! rules are proven on the host (desktop_proofs).

mod label;
mod reading;
mod spoken;
mod steady_charge;
mod time;
mod tip;

#[cfg(test)]
pub use label::label;
pub use label::{bar_label, LABEL_MAX};
pub use reading::{Ac, Battery, TimeLeft};
pub use spoken::{battery_low, battery_spoken, net_spoken, SPOKEN_MAX};
#[cfg(test)]
pub use spoken::{LOW_PERCENT, NET_NO_INTERNET, NET_OFFLINE, NET_ONLINE};
pub use steady_charge::Steady;
#[cfg(test)]
pub use steady_charge::{CONFIRM_MS, JUMP, MS_PER_POINT};
#[cfg(test)]
pub use time::{rounded, DAY};
pub use tip::{tip, BarIcon};
