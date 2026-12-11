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

//! The NØNOS palette on dark grounds, from nonos.software/brand: Ink black,
//! Paper text at three strengths, thin rules, and NØNOS Cyan as the one
//! light. Amber and red appear only where a check is missing or a boot is
//! refused, and never alone: a status also carries a shape or a word.

/// The screen behind everything.
pub const GROUND: u32 = 0xFF00_0000;
/// The faint lift at the foot of a screen.
pub const GROUND_FOOT: u32 = 0xFF08_090C;
/// A panel on the ground.
pub const SURFACE: u32 = 0xFF0A_0B0D;
/// A card raised off a panel.
pub const RAISED: u32 = 0xFF10_1215;
/// Paper at 12%: rules and outlines.
pub const RULE: u32 = 0xFF1E_1F21;
/// A row under the pointer or the keyboard.
pub const HILITE: u32 = 0xFF2A_2B2E;
/// Paper: text at full strength.
pub const TEXT: u32 = 0xFFF2_F3F7;
/// Paper at the second strength: body text that is not the point.
pub const TEXT_2: u32 = 0xFFB3_B4B7;
/// Paper at the third strength: labels and captions.
pub const TEXT_3: u32 = 0xFF83_8386;
/// NØNOS Cyan: the one light, for the mark, the selection and success.
pub const CYAN: u32 = 0xFF66_FFFF;
/// Cyan at a fifth, under a selection.
pub const CYAN_SOFT: u32 = 0xFF0C_1E1F;
/// The deep teal the mark glow falls off into.
pub const DEEP_TEAL: u32 = 0xFF2E_5C5C;
/// Amber: a check that is missing but not refused.
pub const WARN: u32 = 0xFFFF_B547;
/// Red: a refusal.
pub const BAD: u32 = 0xFFFF_5A5F;
/// Red at a tenth, under a refusal.
pub const BAD_SOFT: u32 = 0xFF1F_0B0C;

/// The high contrast set: pure white on pure black, with the one light kept.
pub mod high_contrast {
    pub const GROUND: u32 = 0xFF00_0000;
    pub const RULE: u32 = 0xFFFF_FFFF;
    pub const TEXT: u32 = 0xFFFF_FFFF;
    pub const TEXT_2: u32 = 0xFFFF_FFFF;
    pub const TEXT_3: u32 = 0xFFE0_E0E0;
    pub const CYAN: u32 = 0xFF66_FFFF;
    pub const WARN: u32 = 0xFFFF_C870;
    pub const BAD: u32 = 0xFFFF_8A8E;
}

/// Every token by name, for tests and for the spec page.
pub const TOKENS: [(&str, u32); 16] = [
    ("ground", GROUND),
    ("ground-foot", GROUND_FOOT),
    ("surface", SURFACE),
    ("raised", RAISED),
    ("rule", RULE),
    ("hilite", HILITE),
    ("text", TEXT),
    ("text-2", TEXT_2),
    ("text-3", TEXT_3),
    ("cyan", CYAN),
    ("cyan-soft", CYAN_SOFT),
    ("deep-teal", DEEP_TEAL),
    ("warn", WARN),
    ("bad", BAD),
    ("bad-soft", BAD_SOFT),
    ("hc-text-3", high_contrast::TEXT_3),
];
