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

//! The Qwen step on an install, on a 2 GiB machine: the rule line and a
//! row for each tier that fits. 1 GiB stays with the system, so the three
//! smallest tiers fit and the next, needing 1.2 GB, does not. The fit is
//! set to those rows, not computed: the rule is the fetcher's and is held
//! with it, and this frame holds what the rows look like.

use setup_screen_proofs::keep::INSTALL;
use setup_screen_proofs::server::order::QWEN;

use crate::golden::check;
use crate::steps::frame;

const MODES: [(u32, u32); 2] = [(1920, 1080), (3840, 2160)];

#[test]
fn qwen_lists_the_tiers_that_fit() {
    for (w, h) in MODES {
        let unread = frame(QWEN, w, h, |_| {});
        let fitted = frame(QWEN, w, h, |ctx| {
            ctx.mode_confirmed = INSTALL;
            ctx.qwen.memory = Some(2 << 30);
            ctx.qwen.fit = vec![0, 1, 2];
        });
        assert!(fitted.px != unread.px, "the tier rows draw at {w}x{h}");
        check("setup_11_qwen_fitted", &fitted);
    }
}
