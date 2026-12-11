// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The type ramp: one family, Geist, for text and JetBrains Mono for labels,
//! hashes and numbers. Sizes step from the body by a ratio of 1.2, rounded
//! to whole pixels: labels two steps down, captions one, headings one up,
//! the lead two, titles four. Sizes are logical pixels, scaled as the grid
//! scales them.

/// One step of the ramp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Label,
    Caption,
    Body,
    Heading,
    Lead,
    Title,
}

/// The ratio between neighbouring steps, in thousandths.
pub const RATIO_MILLI: u32 = 1200;

/// The body size, in logical pixels.
pub const BODY_PX: u32 = 17;

/// The size of `step`, in logical pixels.
pub const fn px(step: Step) -> u32 {
    match step {
        Step::Label => 12,
        Step::Caption => 14,
        Step::Body => BODY_PX,
        Step::Heading => 20,
        Step::Lead => 24,
        Step::Title => 35,
    }
}

/// Tracking for labels in capitals, in thousandths of an em.
pub const LABEL_TRACKING_MILLI: u32 = 180;

/// The text family and the label family, as the font files name them.
pub const TEXT_FAMILY: &str = "Geist";
pub const LABEL_FAMILY: &str = "JetBrains Mono";
