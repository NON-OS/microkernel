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
//! The order a window comes up in, and which steps its first frame waits
//! for. Pure, so a host proof drives it with a model clock; boot.rs gives
//! it the calls.
//!
//! The first frame waits only for what it is drawn with: the window opened
//! and its scene in the compositor, then the paint and the present. The
//! raise and the input subscription come after it: each waited on a peer
//! with retries (setup/patience.rs) before anything was shown, and the
//! subscription was asked twice, so a silent input router alone held the
//! first frame for some forty seconds. A window not yet raised is already
//! on top, as the window manager opens it; one not yet subscribed takes no
//! keys for that moment, and the frame loop asks again if it failed. What
//! the app reads for itself (its stored values, its library, its folder)
//! comes last of all, and the window is painted again with it.

/// The steps of bringing a window up, each with the calls it needs.
pub trait Steps {
    /// Fit the window to the display, or keep the manifest's size.
    fn fit(&mut self);
    /// Open the window and put its scene in; why not, when it could not.
    fn open(&mut self) -> Result<(), &'static str>;
    /// Follow the desktop's theme, so the first frame wears it.
    fn theme(&mut self);
    /// Paint and present the first frame; whether it went up.
    fn first_frame(&mut self) -> bool;
    /// Say the first frame went up.
    fn shown(&mut self, primed: bool);
    /// Raise the window again, now its layer is in.
    fn raise(&mut self);
    /// Subscribe to input; whether it took.
    fn subscribe(&mut self) -> bool;
    /// The app's own work the frame was not drawn with, then a paint with
    /// what it brought (App::after_first_frame).
    fn settle(&mut self);
}

/// What came up: the first frame, and the input subscription.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Up {
    pub primed: bool,
    pub input_ready: bool,
}

/// Bring the window up; why not, when it could not be opened.
pub fn bring_up(steps: &mut impl Steps) -> Result<Up, &'static str> {
    steps.fit();
    steps.open()?;
    steps.theme();
    let primed = steps.first_frame();
    steps.shown(primed);
    steps.raise();
    let input_ready = steps.subscribe();
    steps.settle();
    Ok(Up { primed, input_ready })
}
