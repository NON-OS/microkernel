// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Why a bundle and its parts were refused together. Any one refusal
//! refuses the bundle with all its parts.

use core::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeetError {
    /// The bundle names this many parts, not as many as were given.
    Parts(u32),
    /// The part at this place in the list is not one the bundle names by
    /// that name and root, or repeats one before it.
    Unnamed(u32),
    /// The part at this place in the list names a part of its own.
    Nested(u32),
    /// The part at this place in the list holds a path the bundle or a part
    /// before it also holds, and the two are not both directories.
    Meet(u32),
}

impl fmt::Display for MeetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MeetError::Parts(n) => write!(f, "bundle: names {n} parts"),
            MeetError::Unnamed(i) => write!(f, "bundle: part {i}: not named"),
            MeetError::Nested(i) => write!(f, "bundle: part {i}: names a part"),
            MeetError::Meet(i) => write!(f, "bundle: part {i}: meets a path"),
        }
    }
}
