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

//! `Default` for the apps' state types this crate exports, each the type
//! own `new()`. In a capsule these are the private types of a binary; mounted in
//! a library they are public API, where a `new()` with no `Default` beside it
//! is a lint. Implemented here, not in the capsules, so no shipped binary
//! changes for the sake of a host crate.

use crate::about::state::State as AboutState;
use crate::audio_ui::hover::Hover as AudioHover;
use crate::fm::hover::Hover as FmHover;
use crate::gui_demo::app::GuiDemo;
use crate::ui::hover::Hover as VideoHover;
use crate::viewer::gallery::state::GalleryState;
use crate::viewer::hover::Hover as ViewerHover;

macro_rules! default_is_new {
    ($($t:ty),* $(,)?) => {$(
        impl Default for $t {
            fn default() -> Self {
                Self::new()
            }
        }
    )*};
}

default_is_new!(AboutState, AudioHover, FmHover, GuiDemo, VideoHover, GalleryState, ViewerHover);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_default_is_the_types_own_new() {
        let same = |a: String, b: String| assert_eq!(a, b);
        same(format!("{:?}", AudioHover::default()), format!("{:?}", AudioHover::new()));
        same(format!("{:?}", FmHover::default()), format!("{:?}", FmHover::new()));
        same(format!("{:?}", VideoHover::default()), format!("{:?}", VideoHover::new()));
        same(format!("{:?}", ViewerHover::default()), format!("{:?}", ViewerHover::new()));
        let (d, n) = (GuiDemo::default(), GuiDemo::new());
        assert_eq!((d.clicks, d.on, d.remember), (n.clicks, n.on, n.remember));
        assert!(d.last.is_none() && n.last.is_none());
        assert!(GalleryState::default().entries.is_empty());
        let (d, n) = (AboutState::default(), AboutState::new());
        assert_eq!((d.scroll, d.fb_w, d.fb_h, d.view_h), (n.scroll, n.fb_w, n.fb_h, n.view_h));
    }
}
