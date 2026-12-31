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

//! Why a read of the pool stopped.

use shield_pool_chain::Refused;

/// Why a read stopped. The session keeps every page read before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// The node did not answer; the text says why.
    Chain(String),
    /// The node answered something that is not the reply asked for.
    Reply,
    /// The node refused the request with an error of its own.
    Refused,
    /// A log of the pool address is not one the pool emits.
    Log(Refused),
    /// The logs are not the history of the pool: one is missing, repeated
    /// or out of order, or a record does not give the root it names.
    History,
    /// The recovery words or the pool keys were refused.
    Keys,
    /// The amount is zero, not whole units, or more than the pool takes.
    Amount,
    /// The pool does not take this token: it has no readable `decimals()`,
    /// or they are past 36.
    Asset,
    /// The notes in the tree do not cover the amount and what it costs.
    Funds,
    /// The text is not a private address of the pool.
    Address,
    /// The transfer could not be built on the pool as it was read.
    Build,
}

impl core::fmt::Display for Stop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Stop::Chain(why) => write!(f, "The node did not answer: {why}"),
            Stop::Reply => f.write_str("The node answered something else than what was asked."),
            Stop::Refused => {
                f.write_str("No node would serve what was asked. Try again in a few minutes.")
            }
            Stop::Log(_) => f.write_str("The node returned a log the pool does not emit."),
            Stop::History => f.write_str("The node returned a history that is not the pool."),
            Stop::Keys => f.write_str("These are not recovery words."),
            Stop::Amount => f.write_str("The pool does not take this amount."),
            Stop::Asset => f.write_str("The pool does not take this token."),
            Stop::Funds => f.write_str("The notes in the tree do not cover this."),
            Stop::Address => f.write_str("This is not a private address of the pool."),
            Stop::Build => f.write_str("The transfer could not be built; read the pool again."),
        }
    }
}
