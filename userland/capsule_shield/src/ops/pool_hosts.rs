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

//! Every read of the pool asked of two hosts: the first that answers, in
//! turn from the one that answered last, then another than that one. The
//! two answers are held to each other (pool_agree), so one lying host
//! cannot set what is read, shown or signed alone. A check that one host
//! could skip, by making the others fail, is no check: when no second host
//! answers, the read stops.

use super::pool_agree::agreed;
use super::pool_node::refused;

pub(super) const ALONE: &str = "Only one node answered, so its answer could not be checked \
                                against another. Nothing was read or made; try again in a minute.";

/// Posts one body to the host named, over the chosen network.
pub(super) type Post<'a> = dyn FnMut(&str) -> Result<Vec<u8>, String> + 'a;

/// The first host that answers with more than an error, from `at` on;
/// `at` is left at it. When every host refuses, the first refusal.
fn first(hosts: &[&str], at: &mut usize, post: &mut Post<'_>) -> Result<Vec<u8>, String> {
    let (mut last, mut refusal) = (String::from("no host to ask"), None);
    for turn in 0..hosts.len() {
        let i = at.wrapping_add(turn) % hosts.len().max(1);
        let Some(host) = hosts.get(i) else { continue };
        match post(host) {
            Ok(reply) if refused(&reply) => refusal = refusal.or(Some(reply)),
            Ok(reply) => {
                *at = i;
                return Ok(reply);
            }
            Err(e) => last = format!("{host}: {e}"),
        }
    }
    refusal.ok_or(last)
}

/// The answer of another host than the one at `at`, or ALONE.
fn second(hosts: &[&str], at: usize, post: &mut Post<'_>) -> Result<Vec<u8>, String> {
    for turn in 1..hosts.len() {
        let i = at.wrapping_add(turn) % hosts.len();
        let Some(host) = hosts.get(i) else { continue };
        if let Ok(reply) = post(host) {
            if !refused(&reply) {
                return Ok(reply);
            }
        }
    }
    Err(String::from(ALONE))
}

/// The answer to `body`, held to a second host. A refusal from every host
/// carries nothing to hold and is answered as it came.
pub(super) fn checked(
    hosts: &[&str],
    at: &mut usize,
    body: &[u8],
    post: &mut Post<'_>,
) -> Result<Vec<u8>, String> {
    let reply = first(hosts, at, post)?;
    if refused(&reply) {
        return Ok(reply);
    }
    let other = second(hosts, *at, post)?;
    agreed(body, reply, &other)
}

#[cfg(test)]
#[path = "pool_hosts_test.rs"]
mod tests;
