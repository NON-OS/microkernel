// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Why a release table of toolchain starts was refused. Any one refusal
//! refuses the whole table, and the kernel build fails on it.

use core::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartsError {
    /// A length that is not the header and the rows it counts.
    Length(u64),
    Magic,
    Version(u32),
    /// More rows than a table holds.
    Count(u32),
    /// Nonzero bytes where the row at this index keeps zeros.
    Reserved(u32),
    /// The program name of the row at this index breaks the name rule.
    Program(u32),
    /// The bundle name of the row at this index breaks the bundle rule.
    Bundle(u32),
    /// The row at this index is not after the one before it.
    Order(u32),
    /// The image of the row at this index starts off a page boundary.
    Offset(u32),
    /// The image of the row at this index is empty or past the most a
    /// start stages.
    Size(u32),
    /// The offset and length of the row at this index overflow.
    Overflow(u32),
}

impl fmt::Display for StartsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartsError::Length(n) => write!(f, "starts: length {n}"),
            StartsError::Magic => f.write_str("starts: magic"),
            StartsError::Version(v) => write!(f, "starts: version {v}"),
            StartsError::Count(n) => write!(f, "starts: row count {n}"),
            StartsError::Reserved(i) => write!(f, "starts: row {i}: reserved bytes"),
            StartsError::Program(i) => write!(f, "starts: row {i}: program name"),
            StartsError::Bundle(i) => write!(f, "starts: row {i}: bundle name"),
            StartsError::Order(i) => write!(f, "starts: row {i}: order"),
            StartsError::Offset(i) => write!(f, "starts: row {i}: offset"),
            StartsError::Size(i) => write!(f, "starts: row {i}: image length"),
            StartsError::Overflow(i) => write!(f, "starts: row {i}: range overflows"),
        }
    }
}
