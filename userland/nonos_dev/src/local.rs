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

//! What a build tagged by this machine alone may hold. The kernel tags a
//! local build (MkLocalSign) only for bits inside its LOCAL_CEILING
//! (src/security/local_build/rules_admit.rs), and the tag binds the most the
//! app will ever hold: what it needs and what it may ask for. A manifest
//! asking for more is told which of its own phrases reach past the ceiling,
//! so the person knows those need a developer root instead.

use alloc::vec::Vec;

use crate::manifest::Manifest;
use crate::words::WORDS;

/// The kernel LOCAL_CEILING: running, its memory, system services and its
/// own files. tests/local.rs holds this to the constant of the kernel.
pub const LOCAL_CEILING: u64 = (1 << 0) | (1 << 3) | (1 << 4) | (1 << 6);

/// The bits a local tag for `m` binds: everything the app may ever hold.
pub fn tag_bits(m: &Manifest) -> u64 {
    m.required | m.optional
}

/// The manifest phrases that reach past the ceiling, in table order;
/// empty when a local tag can carry the whole app.
pub fn beyond_local(m: &Manifest) -> Vec<&'static str> {
    let past = tag_bits(m) & !LOCAL_CEILING;
    WORDS.iter().filter(|(_, bits)| bits & past != 0).map(|(w, _)| *w).collect()
}

/// The bits a local tag carries for `m`, or the phrases that keep it from one.
pub fn local_tag(m: &Manifest) -> Result<u64, Vec<&'static str>> {
    let beyond = beyond_local(m);
    if beyond.is_empty() {
        Ok(tag_bits(m))
    } else {
        Err(beyond)
    }
}
