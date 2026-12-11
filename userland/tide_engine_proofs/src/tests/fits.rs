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
//! The pinned fits (the FITS of the tide_engine) are fits the engine can import: a
//! digest that parses, a tier the model set has, and the length a fitted
//! file of the shape of that model has. A row for a model not in SHAPES fails
//! here until its shape is added.

use tide_engine::catalogue::MODELS;
use tide_engine::fits::FITS;
use tide_engine::tide::Fitted;

/// Layers and experts a layer, from the GGUF header of each model.
const SHAPES: [(&str, usize, usize); 1] = [("qwen3-30b-a3b", 48, 128)];

#[test]
fn every_pinned_fit_can_be_imported() {
    for f in FITS {
        assert!(f.digest().is_some(), "{}: the digest is 64 lower-case hex digits", f.tier);
        assert!(MODELS.iter().any(|m| m.tier == f.tier), "{}: not in the model set", f.tier);
        let (_, layers, experts) = SHAPES
            .iter()
            .find(|(t, _, _)| *t == f.tier)
            .unwrap_or_else(|| panic!("{}: no shape here", f.tier));
        assert_eq!(f.bytes as usize, Fitted::file_len(*layers, *experts), "{}", f.tier);
    }
    assert_eq!(Fitted::file_len(48, 128), 814, "the 30B-A3B's fit is 814 bytes");
}
