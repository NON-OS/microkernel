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

mod dock_full;
mod dock_reveal;
pub mod dock_rule;
mod dock_work;
mod drawn;
mod dropdown_parts;
pub mod expect;
mod expire_pulses;
mod expire_visibility;
mod first_open;
mod focus_moved;
mod focus_parts;
mod forget;
mod go_step;
mod linux_run;
mod mark_launch;
mod new;
mod part_frame;
mod reach;
mod route;
mod run_window;
mod set_open;
mod types;
mod windows;

#[cfg(feature = "desktop-dock")]
pub use dock_full::set_full_screen;
#[cfg(feature = "desktop-dock")]
pub use dock_reveal::{dock_pointer, reveal_taskbar};
#[cfg(feature = "desktop-dock")]
pub use dock_work::dock_work;
pub use drawn::{dock_owed, settle_drawn};
pub use dropdown_parts::dropdown_parts;
pub use expect::{expect_window, windows_overdue};
#[cfg(feature = "desktop-dock")]
pub use expire_pulses::expire_taskbar_pulses;
#[cfg(feature = "desktop-dock")]
pub use expire_visibility::expire_taskbar_visibility;
pub use first_open::{first_open, FirstOpen};
pub use focus_moved::focus_moved;
#[cfg(feature = "desktop-dock")]
pub use focus_parts::focus_parts;
pub use focus_parts::Area;
pub use forget::forget_dead_windows;
pub use go_step::{go_step, GoStep};
pub use linux_run::{run_named, LINUX_PACKAGE_MAX};
#[cfg(feature = "desktop-dock")]
pub use mark_launch::mark_taskbar_launch;
pub use new::new_taskbar_state;
pub use part_frame::{part_frame, Parts};
pub use reach::{reach_by, Reach};
pub use route::raise_tracked;
pub use run_window::{expect_run_window, run_window_app};
pub use types::{TaskbarState, Uptime, TASKBAR_NO_ACTIVE};
pub use windows::{app_of_window, take_forgotten, track_window_closed, track_window_opened};
