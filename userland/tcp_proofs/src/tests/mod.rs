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

//! The proofs, one file per behaviour.

mod ack_range;
mod broadcast;
mod cc;
mod close_wait;
mod closing_states;
mod connect_open;
mod drill;
mod entry_reasm;
mod established_acks;
mod fin_order;
mod half_open;
mod half_open_window;
mod handler_reads;
mod handlers;
mod handshake;
mod hostile;
mod ip_client;
mod iss_mss;
mod karn;
mod linger;
mod lossy_link;
mod lossy_receive;
mod mss;
mod orphans;
mod overlap;
mod parse_tcb;
mod partial_ack;
mod passive_edges;
mod passive_open;
mod persist;
mod persist_rules;
mod readdress;
mod reasm_room;
mod recv_bound;
mod refusal;
mod rst;
mod rst_window;
mod rtt;
mod rx_intake;
mod seq_window;
mod server_scans;
mod syn_profile;
mod table_rules;
mod tick_send;
mod timers_retx;
mod window_update;
mod wscale;
