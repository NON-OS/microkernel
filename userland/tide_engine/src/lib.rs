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
//! Tide: the local inference engine. Models are GGUF files read in place;
//! a wave applies each layer to every waiting session before the next layer
//! is needed, so one read of the weights advances them all.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]

extern crate alloc;

pub mod adapt;
pub mod catalogue;
pub mod fits;
pub mod engine;
pub mod forward;
pub mod gguf;
pub mod kernels;
pub mod kv;
pub mod model;
pub mod pool;
pub mod quant;
pub mod sample;
pub mod service;
pub mod tide;
pub mod tiers;

pub use tide_abi::CpuClass;
