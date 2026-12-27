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

//! Host proofs for net.core, run on its shipped source through `#[path]`.

// The listener table and its step name `alloc::vec::Vec`, as in net.core.
// The network choice of the person, mapped once (nonos_route_choice).
#[path = "../../route_choice/src/choice.rs"]
pub mod route_choice;

extern crate alloc;

// The wire errnos, magics and ops, which the decode names.
#[path = "../../capsule_net_core/src/protocol/mod.rs"]
pub mod protocol;

// When net.anon calls a route its own, held to the gate (tcp anon_route_wait_tests).
#[path = "../../capsule_net_anon/src/manager/route_wait_rule.rs"]
pub mod anon_route_wait_rule;

// The receive-batch exchange with a NIC driver, and what the probe means.
pub mod device;
// The header decode, the refusal and the reply; not the handlers or loop.
pub mod server;

// One DNS lookup whose caller waits, which the table below holds.
#[path = "../../capsule_net_core/src/server/handlers/dns/waiting.rs"]
pub mod waiting;

// The DNS lookups whose callers wait for an answer given after a poll.
#[path = "../../capsule_net_core/src/server/handlers/dns/pending.rs"]
pub mod dns_pending;

// What a lookup asked of every DNS server comes to.
#[path = "../../capsule_net_core/src/server/handlers/dns/verdict.rs"]
pub mod dns_verdict;

// When autojoin scans, hands a join to the driver, or watches one run.
#[path = "../../capsule_net_core/src/autojoin/machine.rs"]
pub mod autojoin_machine;
// How an autojoin line and its reason reach the serial log.
#[path = "../../capsule_net_core/src/autojoin/said.rs"]
pub mod autojoin_said;
// The Wi-Fi state the bar reads with no lease bound (OP_WIFI).
#[path = "../../capsule_net_core/src/autojoin/wifi_state.rs"]
pub mod wifi_state;

// When to say DHCP has not given the bound interface a lease.
#[path = "../../capsule_net_core/src/iface/lease_wait.rs"]
pub mod lease_wait;

// When to say no network card started.
#[path = "../../capsule_net_core/src/setup/card_wait.rs"]
pub mod card_wait;

// The rule of one discovery pass: where it binds and where the next starts.
#[path = "../../capsule_net_core/src/setup/sweep.rs"]
pub mod sweep;

// What the bound link did since it was last asked.
#[path = "../../capsule_net_core/src/iface/link_watch.rs"]
pub mod link_watch;

// What net.core says when DHCP reports no lease, and the handler that says it.
#[path = "../../capsule_net_core/src/iface/dhcp/deconfigured_line.rs"]
pub mod deconfigured_line;
#[cfg(test)]
mod deconfigured_line_tests;

// How long a TCP connection may go unanswered before it is given up.
#[path = "../../capsule_net_core/src/server/handlers/tcp/connect/liveness.rs"]
pub mod tcp_liveness;

// Whether a driver serves receive batches, and how a batch is read.
pub mod batch;

#[cfg(test)]
mod autojoin_tests;
#[cfg(test)]
mod card_wait_tests;
#[cfg(test)]
mod connect_no_link_tests;
pub mod dhcp;
pub mod dns;
pub mod ip;
#[cfg(test)]
mod lease_wait_tests;
#[cfg(test)]
mod link_watch_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod sweep_tests;
#[cfg(test)]
mod tcp;
pub mod udp;
// the readiness hop of the net.core: the watch table it runs and the engine.
pub mod watch;
