// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

#![no_std]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshError {
    OffLink,
    Other,
}

#[path = "../../../userland/tide_mesh/src/link.rs"]
pub mod link;
