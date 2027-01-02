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

//! A person's own SMP server. `/server smp://<key>@<host>[:port]` on the
//! compose line is checked for its shape here, then tested by the core
//! (`/smp test`); only a server that passed is set as the person's own
//! (`/smp`), and each step is answered in the header. What the core says of
//! a failed test is held as every string from outside is.

use alloc::format;
use alloc::string::String;

use super::state::Model;
use crate::proto::cmd::Cmd;

/// The longest server address the line takes, in bytes.
pub const SERVER_MAX: usize = 512;

/// Said after a failed test of a server whose host is a Tor onion service,
/// which no network but Tor reaches.
pub const ONION_ONLY_TOR: &str = "; a .onion server is reached over Tor only: if the network in \
     Settings is Nym, choose Tor there, then type /server again";

pub const NOT_A_SERVER: &str =
    "that is not an SMP server: it reads smp://<key>@<host>, with an optional :port";

/// Where the person's server stands, once they typed one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Server {
    /// Asked the core to test it.
    Testing(String),
    /// It passed, and the core was asked to set it.
    Setting(String),
}

/// The host part of a server address of the right shape: `smp://`, a key of
/// URL-safe base64, `@`, then hosts of letters, digits, `.` and `-` split by
/// `,`, and an optional port. None for anything else.
pub fn smp_host(s: &str) -> Option<&str> {
    if s.len() > SERVER_MAX {
        return None;
    }
    let (key, rest) = s.strip_prefix("smp://")?.split_once('@')?;
    let key_ok = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '=');
    let (hosts, port) = match rest.rsplit_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (rest, None),
    };
    let host_ok = |h: &str| {
        !h.is_empty()
            && h.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
            && !h.starts_with(['.', '-'])
    };
    let port_ok =
        port.is_none_or(|p| (1..=5).contains(&p.len()) && p.parse::<u16>().is_ok_and(|n| n > 0));
    let fine =
        !key.is_empty() && key.chars().all(key_ok) && hosts.split(',').all(host_ok) && port_ok;
    fine.then_some(hosts)
}

fn testing(host: &str) -> String {
    format!("testing the server at {host}")
}

impl Model {
    /// `/server <address>`: tested by the core when it reads as one.
    pub(super) fn ask_server(&mut self, address: &str) {
        let Some(host) = smp_host(address) else {
            self.notice = String::from(NOT_A_SERVER);
            return;
        };
        self.notice = testing(host);
        self.server = Some(Server::Testing(String::from(address)));
        self.outbox.push(Cmd::TestServer(String::from(address)));
    }

    /// The test asked for once more of a core whose channel was lost under
    /// it or under the setting after it; None when no server waited.
    pub(super) fn server_again(&mut self) -> Option<Cmd> {
        let (Server::Testing(a) | Server::Setting(a)) = self.server.take()?;
        self.server = Some(Server::Testing(a.clone()));
        Some(Cmd::TestServer(a))
    }

    /// The words of a server whose test has no answer yet.
    pub(super) fn server_waits(&self) -> Option<String> {
        let Some(Server::Testing(a)) = &self.server else { return None };
        smp_host(a).map(testing)
    }

    /// The core tested the server: `why` is empty when it passed.
    pub(super) fn server_tested(&mut self, passed: bool, why: &str) {
        if !matches!(self.server, Some(Server::Testing(_))) {
            return;
        }
        let Some(Server::Testing(address)) = self.server.take() else { return };
        let host = smp_host(&address).unwrap_or("");
        if !passed {
            let onion = host.split(',').any(|h| h.to_ascii_lowercase().ends_with(".onion"));
            let tor = if onion { ONION_ONLY_TOR } else { "" };
            self.notice = format!(
                "the server at {host} did not answer the test ({why}): check its address, or keep the servers you had{tor}"
            );
            return;
        }
        self.notice = format!("the server at {host} passed; making it yours");
        self.outbox.push(Cmd::SetServer(address.clone()));
        self.server = Some(Server::Setting(address));
    }

    /// The core took a command; true when it was setting the server.
    pub(super) fn server_set(&mut self) -> bool {
        let Some(Server::Setting(address)) = &self.server else { return false };
        self.notice = format!("new chats use your server at {}", smp_host(address).unwrap_or(""));
        self.server = None;
        self.say_step(super::dev_line::Step::ServerSet);
        true
    }

    /// The core refused a command; true when it was about the server.
    pub(super) fn server_refused(&mut self, why: &str) -> bool {
        let Some(s) = self.server.take() else { return false };
        let (Server::Testing(a) | Server::Setting(a)) = &s;
        self.notice = format!(
            "the server at {} was not set ({why}): check its address and type /server again",
            smp_host(a).unwrap_or("")
        );
        true
    }
}
