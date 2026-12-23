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
//! What another machine checks of a release of an app built with
//! `nonos dev` before it enrols the developer root the release names: the
//! release fields (release.rs), the five checks in order (check.rs), what
//! each refusal is (refused.rs), and the sentence the window shows for it
//! (say.rs). The release of a listing published elsewhere is read from the
//! sealed index that machine wrote (listed.rs).

#![no_std]

extern crate alloc;

mod check;
mod fold;
mod listed;
mod proven;
mod publish;
mod refused;
mod release;
mod say;

pub use check::{check, Checked};
pub use fold::{proves, APP_SLOT, EPOCH};
pub use listed::{listed, Listed};
pub use proven::proven;
pub use publish::{publish_manifest, publishable, Out, Publishable};
pub use refused::Refused;
pub use release::{caps_of, Release, ANCHOR_RECEIPT, ANCHOR_ROOT};
pub use say::{sentence, UNLISTED};
