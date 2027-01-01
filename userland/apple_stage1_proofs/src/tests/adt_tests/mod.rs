// NONOS Operating System (AGPL-3.0-or-later)
//! The ADT reader against trees written here, shaped and valued as an M5's
//! (t8142) is: lookups by path, values, `reg` carried through `/arm-io`'s
//! `ranges` to the physical addresses the M5's tree implies, and refusal
//! without a panic of every truncation, of nesting past the limit, and of
//! thousands of corrupted trees.

use crate::adt::*;
use crate::fixture::*;

mod cells;
mod m5_tree;
mod real_tree;
mod refusals;
