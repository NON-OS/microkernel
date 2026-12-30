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
//! The tests of the engine, one module a subject: kernels on every class,
//! batches, attention, the forward pass, waves, agents and the formats.
mod adapt;
mod adapt_night;
mod adapt_waves;
mod agents;
mod agents_record;
mod ahead;
mod ahead_host;
mod attend_classes;
mod attention_rows;
mod attention_tasks;
mod batch;
mod cache;
mod classes;
mod classes_offered;
mod config;
mod copy;
mod deepseek;
mod deepseek3;
mod deepseek3_absorb;
mod deepseek3_query;
mod deepseek3_split;
mod direct;
mod draft_context;
mod engine;
mod engine_waves;
mod exp_bound;
mod f16;
mod fits;
mod fitted;
mod fitted_file;
pub(crate) mod forward;
mod forward_batch;
mod fused_fma;
mod fused_fma_ref;
mod gate;
mod gate_records;
mod gguf;
mod gguf_edges;
mod heap_refusal;
mod held;
pub(crate) mod hibernate;
mod hibernate_damage;
mod interactive;
mod jury;
mod kv;
mod kv_fork;
mod kv_formats;
mod kv_reserve;
mod kv_widths;
mod machines;
mod memo;
mod mesh_measure;
mod mesh_move;
mod mesh_split;
mod models;
mod moe;
mod moe_one;
mod moved;
mod moved_asleep;
mod moved_prefix;
mod owned;
mod predicted;
mod prefix;
mod prefix_held;
mod prefix_keep;
mod prune;
mod prune_top;
mod q4k_halves;
mod quant_golden;
mod quant_iq4_nl;
mod quant_k;
mod quant_low;
mod quant_q5;
mod quant_q5_more;
mod quant_q5_rows;
mod quant_q8;
mod quantize_classes;
mod read_buffers;
mod recent;
mod recent_fuzz;
mod recent_policy;
mod records;
mod records_service;
mod rope;
mod sampler;
mod sampler_spec;
mod self_draft;
mod service;
mod service_move;
mod service_move_asleep;
mod service_move_prefix;
mod service_owner;
mod service_refusals;
mod service_restart;
mod service_text;
mod service_wire;
mod speculative;
mod split;
mod split_load;
mod split_refusals;
mod stats;
mod thousand_agents;
mod tide;
mod tiers;
mod tiers_refused;
mod tiles;
mod tiles_by_act;
mod tiles_many;
mod tiles_narrow;
mod wave_room;
mod wave_slots;
mod yarn;
