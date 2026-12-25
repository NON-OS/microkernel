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

//! The capability core of the target object model, included by path: one
//! pure `step` over the processes' tables, checked here on the rules the
//! object model states and `Formal.Cap` proves of the specification.

#[cfg(test)]
mod abi_errors_tests;
#[cfg(test)]
mod badge_load_tests;
#[cfg(test)]
mod bounds_tests;
#[cfg(test)]
mod caller_edge_tests;
#[cfg(test)]
mod close_load_tests;
#[path = "../../../../src/capabilities/core/mod.rs"]
pub mod core_rule;
#[cfg(test)]
mod cost_200_tests;
#[cfg(test)]
mod deadline_tests;
#[cfg(test)]
mod death_leak_tests;
#[cfg(test)]
mod death_load_tests;
#[cfg(test)]
mod errno_reach_tests;
#[cfg(test)]
mod exit_cycle_tests;
#[cfg(test)]
mod exit_load_tests;
#[cfg(test)]
mod fail_each_tests;
#[cfg(test)]
mod foreign_handle_tests;
#[cfg(test)]
mod full_table_load_tests;
#[cfg(test)]
mod handle_close_load_tests;
#[cfg(test)]
mod handle_drop_load_tests;
#[cfg(test)]
mod handle_words_tests;
#[cfg(test)]
mod index_inv;
#[cfg(test)]
mod invariants;
#[cfg(test)]
mod ipc_edge_tests;
#[cfg(test)]
mod ipc_load_tests;
#[cfg(test)]
mod ipc_model_tests;
#[cfg(test)]
mod ipc_order_tests;
#[cfg(test)]
mod ipc_stale_tests;
#[cfg(test)]
mod ipc_tests;
#[cfg(test)]
mod ipc_world;
#[cfg(test)]
mod leak_cycle_tests;
#[cfg(test)]
mod life_tests;
#[cfg(test)]
mod link_edge_tests;
#[cfg(test)]
mod load_turns;
#[cfg(test)]
mod look_tests;
#[cfg(test)]
mod low_memory_tests;
#[cfg(test)]
mod low_memory_walk_tests;
#[cfg(test)]
mod make_steps_tests;
#[cfg(test)]
mod make_tests;
#[cfg(test)]
mod mask_tests;
#[cfg(test)]
mod member_tests;
#[cfg(test)]
mod msg_wire_tests;
#[cfg(test)]
mod nomem_app_tests;
#[cfg(test)]
mod notice_stir_tests;
#[cfg(test)]
mod notice_tests;
#[cfg(test)]
mod notify_load_tests;
#[cfg(test)]
mod notify_tests;
#[cfg(test)]
mod objects_edge_tests;
#[cfg(test)]
mod own_only_tests;
#[cfg(test)]
mod pool_full_tests;
#[cfg(test)]
mod pressure_load_tests;
#[cfg(test)]
mod queue_inv;
#[cfg(test)]
mod quota_reuse_tests;
#[cfg(test)]
mod quota_tests;
#[cfg(test)]
mod race_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod rendezvous_end_tests;
#[cfg(test)]
mod rendezvous_gone_tests;
#[cfg(test)]
mod rendezvous_tests;
#[cfg(test)]
mod rendezvous_world;
#[cfg(test)]
mod reparent_index_tests;
#[cfg(test)]
mod reuse_race_tests;
#[cfg(test)]
mod reuse_walk_tests;
#[cfg(test)]
mod revoke_call_load_tests;
#[cfg(test)]
mod revoke_index_tests;
#[cfg(test)]
mod revoke_load_tests;
#[cfg(test)]
mod revoke_loop_tests;
#[cfg(test)]
mod revoke_race_tests;
#[cfg(test)]
mod revoke_reach_tests;
#[cfg(test)]
mod rights_chain_tests;
#[cfg(test)]
mod rights_table_tests;
#[cfg(test)]
mod room_tests;
#[cfg(test)]
mod sized_tests;
#[cfg(test)]
mod slot_edge_tests;
#[cfg(test)]
mod sources_close_load_tests;
#[cfg(test)]
mod spawn_cycle_tests;
#[cfg(test)]
mod spawn_refused_tests;
#[cfg(test)]
mod spawn_rights_tests;
#[cfg(test)]
mod spawn_table_tests;
#[cfg(test)]
mod sweep_tests;
#[cfg(test)]
mod table_model_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod thread_tests;
#[cfg(test)]
mod timed_load_tests;
#[cfg(test)]
mod transfer_call_tests;
#[cfg(test)]
mod transfer_load_tests;
#[cfg(test)]
mod transfer_race_tests;
#[cfg(test)]
mod transfer_tests;
#[cfg(test)]
mod wait_close_load_tests;
#[cfg(test)]
mod wait_inv;
#[cfg(test)]
mod wait_load_tests;
#[cfg(test)]
mod waiter_room_load_tests;
#[cfg(test)]
mod walk_ops;
#[cfg(test)]
mod walk_tests;
#[cfg(test)]
mod walk_world;
#[cfg(test)]
mod wire_calls_tests;
