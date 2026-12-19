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

//! Asking the person: one widening at a time, held here in full, shown on
//! the consent strip with a code from the generator of the kernel, and
//! approved only by that code typed back on a keyboard the kernel trusts.
//!
//! The asker names the change once, when it asks. What the strip shows is
//! the own wording of the kernel for what it holds, and what is applied is
//! what it holds, to the workbench as it stood when asked, so the asker
//! cannot show one change and apply another. The code is never written
//! anywhere but the strip: not to serial, the log tail, or any process but
//! the driver holding the screen once a GPU driver has taken it
//! (driver_band.rs).
//!
//! Only the keyboard drivers the kernel spawns type the answer, each known
//! by the `driver.` endpoint its spawn site declares (baked_names.rs), and
//! resolved to its process when the code is shown. While a code is shown
//! their key presses belong to the kernel, and the key events of every other
//! poster are dropped (rule::answer::route), so the digits reach no capsule
//! and no other poster can submit or decline. The scripted injector of the
//! kernel is not a keyboard, and its keys are dropped with the rest.
//!
//! An ask is void after a minute unanswered, when the person declines, when
//! the answer is wrong, when the asker withdraws it, when a GPU driver takes
//! the screen, and when an approval is not applied within ten seconds. Each
//! of those makes the next ask wait, doubling from a second to five minutes,
//! so a shell cannot ask again and again until the person gives in; an
//! approval applied clears the wait.

mod apply;
mod asking;
mod describe;
mod driver_band;
mod enrol;
pub mod enrol_words;
mod keys;
mod lifecycle;
mod publish;
mod record;
mod screen;
mod state;
mod take;
mod widening;

pub use apply::{apply, apply_publish, withdraw};
pub use asking::ask;
pub(crate) use driver_band::{hand, Band};
pub use enrol::apply_enrol;
pub use keys::takes;
pub use publish::{app_named, MAX_APP};
pub use screen::after_present;
pub(crate) use screen::{band, screen_taken, strip_top};
pub use state::STANDS_MS;
pub use widening::{AskError, Widening};
