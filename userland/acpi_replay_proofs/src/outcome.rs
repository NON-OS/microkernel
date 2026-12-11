// NONOS Operating System (AGPL-3.0-or-later)
//! The replay of What one table ended in.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The decoder took the table; the words say what it read.
    Taken(String),
    /// The decoder declined it, for the named reason.
    Refused(&'static str),
    /// The decoder panicked: a defect, never an answer.
    Panicked(String),
}

impl Outcome {
    pub fn kind(&self) -> &'static str {
        match self {
            Outcome::Taken(_) => "taken",
            Outcome::Refused(_) => "refused",
            Outcome::Panicked(_) => "panicked",
        }
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outcome::Taken(what) => write!(f, "taken\t{what}"),
            Outcome::Refused(name) => write!(f, "refused\t{name}"),
            Outcome::Panicked(why) => write!(f, "panicked\t{why}"),
        }
    }
}
