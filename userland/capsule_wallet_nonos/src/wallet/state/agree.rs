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

//! Whether a figure on screen was read from two nodes that agree. The
//! reads agreed by two hosts (B3) set `public` and `pool` when both hosts
//! gave the same answer, and `split` with each host and its answer when
//! they did not; until then every figure read is one node's, and the
//! screens say so in words beside it.

use alloc::string::String;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seen {
    NotRead,
    /// One node answered; no second has confirmed it.
    OneNode,
    /// Two nodes gave the same answer.
    Agreed,
    /// Two nodes gave different answers.
    Split,
}

/// Two hosts that answered differently, and what each said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    /// What was asked, as the screen names it: "the pool", "the balance".
    pub what: &'static str,
    pub hosts: [(&'static str, String); 2],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Agree {
    /// The public account's balances came from two agreeing hosts.
    pub public: bool,
    /// The pool's notes and tree came from two agreeing hosts.
    pub pool: bool,
    pub split: Option<Split>,
}

/// How a figure that is `ready` stands, given what the hosts agreed.
pub fn seen(ready: bool, agreed: bool, split: bool) -> Seen {
    match (split, ready, agreed) {
        (true, _, _) => Seen::Split,
        (false, false, _) => Seen::NotRead,
        (false, true, true) => Seen::Agreed,
        (false, true, false) => Seen::OneNode,
    }
}

/// The sentence a screen sets beside a figure that stands as `s`.
pub fn words(s: Seen) -> &'static str {
    match s {
        Seen::NotRead => "Nothing has been read from a node yet.",
        Seen::OneNode => "Read from one node. A second node has not confirmed it yet.",
        Seen::Agreed => "Two nodes agree.",
        Seen::Split => "Nothing can be sent until the nodes agree.",
    }
}
