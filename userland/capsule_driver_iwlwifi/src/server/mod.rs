// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! Serving requests: the control port, the radio and its join, the link
//! and net.core, the status view, and the loop that runs them.

mod control;
mod join_serve;
mod join_wire;
mod link_serve;
mod net_core;
mod radio;
mod runner;
mod view;

pub use radio::Uptime;
pub use runner::run;
