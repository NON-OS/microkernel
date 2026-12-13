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

//! The nodes the pool is read from, over the anonymous network NONOS has
//! chosen: the read hosts of the chain, each asked in turn until one
//! answers with more than an error. What a host answers is held to the pool by the session, so a
//! host is trusted for nothing but to answer.

use std::path::Path;

use nox_shield_core::evm::network::Network;
use nox_shield_core::net::rpc::ask_over_tor;
use nox_shield_core::net::tor::Tor;
use shield_pool_wallet::Chain;

/// The read hosts of the chain with this id, or none for a chain the
/// pool is not read on.
pub(super) fn hosts(chain_id: u64) -> Option<&'static [&'static str]> {
    [Network::Mainnet, Network::Sepolia]
        .iter()
        .map(|n| n.chain())
        .find(|c| c.chain_id == chain_id)
        .map(|c| c.rpcs)
}

pub(super) struct Node {
    tor: Tor,
    hosts: &'static [&'static str],
    /// The host that answered last: asked first the next time.
    at: usize,
}

impl Node {
    pub(super) fn of(chain_id: u64) -> Result<Node, String> {
        let hosts = hosts(chain_id).ok_or("The pool is read on Ethereum mainnet or Sepolia.")?;
        let tor = Tor::start(Path::new("")).map_err(|e| e.to_string())?;
        Ok(Node { tor, hosts, at: 0 })
    }
}

/// A reply that is only a JSON-RPC error. A host may refuse what another
/// serves, such as a log range wider than its plan allows, so the next host
/// is asked; when every host refuses, the first refusal is the answer.
pub(super) fn refused(reply: &[u8]) -> bool {
    let has = |key: &[u8]| reply.windows(key.len()).any(|w| w == key);
    has(b"\"error\"") && !has(b"\"result\"")
}

impl Chain for Node {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let body =
            core::str::from_utf8(body).map_err(|_| String::from("the request is not text"))?;
        let (mut last, mut refusal) = (String::from("no host to ask"), None);
        for turn in 0..self.hosts.len() {
            let at = self.at.wrapping_add(turn) % self.hosts.len().max(1);
            let Some(host) = self.hosts.get(at) else { continue };
            match ask_over_tor(&self.tor, host, body) {
                Ok(reply) if refused(&reply) => refusal = refusal.or(Some(reply)),
                Ok(reply) => {
                    self.at = at;
                    return Ok(reply);
                }
                Err(e) => last = format!("{host}: {e}"),
            }
        }
        refusal.ok_or(last)
    }
}

#[cfg(test)]
#[path = "pool_node_test.rs"]
mod tests;
