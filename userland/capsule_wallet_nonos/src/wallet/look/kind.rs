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

//! Each kind of text the design sets: face, size and line in logical
//! pixels, tracking in ems, and its usual colour.

use super::face::Face;
use super::ink::{DIM, SOFT, SUB, TEXT, UNIT};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The wordmark at the head of the left column.
    Mark,
    /// The two halves of the switch between the wallets.
    Switch,
    Nav,
    NavOn,
    Foot,
    FootOn,
    /// The welcome's line, the largest words of the wallet.
    Statement,
    Title,
    Sub,
    /// The words above a balance.
    Over,
    Big,
    Unit,
    Amount,
    Button,
    Label,
    Body,
    Row,
    RowMono,
    Field,
    Hint,
    HintKey,
}

/// Face, size, line, tracking in ems, colour.
pub struct Spec(pub Face, pub f32, pub f32, pub f32, pub u32);

pub fn spec(kind: Kind) -> Spec {
    use Face::{Medium, Mono, Sans, Semi};
    match kind {
        Kind::Mark => Spec(Mono, 17.0, 24.0, 0.34, TEXT),
        Kind::Switch => Spec(Semi, 15.0, 22.0, 0.0, TEXT),
        Kind::Nav => Spec(Sans, 18.0, 46.0, 0.0, DIM),
        Kind::NavOn => Spec(Semi, 18.0, 46.0, 0.0, TEXT),
        Kind::Foot => Spec(Sans, 14.0, 23.0, 0.0, DIM),
        Kind::FootOn => Spec(Medium, 14.0, 23.0, 0.0, TEXT),
        Kind::Statement => Spec(Semi, 64.0, 66.0, -0.045, TEXT),
        Kind::Title => Spec(Semi, 38.0, 44.0, -0.02, TEXT),
        Kind::Sub => Spec(Sans, 17.0, 25.0, 0.0, SUB),
        Kind::Over => Spec(Sans, 18.0, 26.0, 0.0, SOFT),
        Kind::Big => Spec(Semi, 84.0, 88.0, -0.045, TEXT),
        Kind::Unit => Spec(Medium, 44.0, 88.0, -0.02, UNIT),
        Kind::Amount => Spec(Semi, 54.0, 60.0, -0.04, TEXT),
        Kind::Button => Spec(Semi, 17.0, 24.0, 0.0, TEXT),
        Kind::Label => Spec(Semi, 17.0, 26.0, 0.0, TEXT),
        Kind::Body => Spec(Sans, 17.0, 26.0, 0.0, SOFT),
        Kind::Row => Spec(Sans, 16.0, 24.0, 0.0, DIM),
        Kind::RowMono => Spec(Mono, 15.0, 24.0, 0.0, TEXT),
        Kind::Field => Spec(Mono, 18.0, 26.0, 0.0, TEXT),
        Kind::Hint => Spec(Sans, 15.0, 22.0, 0.0, DIM),
        Kind::HintKey => Spec(Semi, 15.0, 22.0, 0.0, TEXT),
    }
}
