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

//! The type of the wallet at every Text size up to 200%, at each type size the
//! column gives it: every role grows by the chosen factor, each band the
//! frame and its screens lay is its design height at the usual size, and at
//! every size each band holds its line. Its own binary, so setting the text
//! size races no other test.

use nonos_toolkit::ttf::text_scale;
use wallet_proofs::etna::bands::{bar_h, chip_h, field_h, line, pill_h, status_h, tall_h};
use wallet_proofs::etna::current::set;
use wallet_proofs::etna::roles::Role;
use wallet_proofs::etna::tokens::{BAR_H, STATUS_H, TALL};

/// Each band, the role its line is in, and its design height.
fn bands() -> [(u32, Role, u32); 6] {
    [
        (bar_h(), Role::ScreenLabel, BAR_H),
        (status_h(), Role::Status, STATUS_H),
        (tall_h(), Role::Button, TALL),
        (field_h(), Role::RowValue, 44),
        (chip_h(), Role::RowValue, 40),
        (pill_h(), Role::RowValue, 36),
    ]
}

const ROLES: [Role; 9] = [
    Role::ScreenLabel,
    Role::Lead,
    Role::RowName,
    Role::RowValue,
    Role::Fact,
    Role::Button,
    Role::ActionLabel,
    Role::Status,
    Role::Statement,
];

#[test]
fn every_band_is_its_design_height_at_the_usual_size_and_holds_its_line_at_every_size() {
    for width in [560, 900, 1400] {
        set(width);
        text_scale::set_steps(1);
        let usual = ROLES.map(line);
        for (h, _, design) in bands() {
            assert_eq!(h, design, "width {width}: the usual text size moved a band");
        }
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let grown = text_scale::scale() > text_scale::ONE;
            for (k, role) in ROLES.into_iter().enumerate() {
                let l = line(role);
                assert!(!grown || l > usual[k], "width {width} size {steps}: role {k} kept {l}");
            }
            for (h, role, _) in bands() {
                let l = line(role) as u32;
                assert!(l < h, "width {width} size {steps}: a band is {h} for a line of {l}");
            }
        }
        text_scale::set_steps(1);
    }
}
