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
//! What a tunnelled stream shows its caller, from what it holds: the rules
//! The one User-Agent every NONOS tool sends over HTTP: the Linux installer,
//! the model fetch, the directory sync of Nym, the terminal `nox` and the recon
//! probe. Each named itself (`nonos`, `nonos-nym`, `nonos-nox`, ...), so every
//! server and every Tor or Nym exit on the path learned the request came from
//! a NONOS machine, and which tool sent it. They now send what a widely used
//! command-line client sends, all the same, so the header tells a server
//! nothing about this machine or which of its tools asked. The browser sends
//! its own (capsule_browser http/request.rs); nonos_download sends the
//! those of browser. nonos-ci/user_agents.py fails on a request header that names
//! NONOS.
//!
//! What the header cannot hide is listed in docs/security/privacy-guarantees.md
//! section 4: the TLS ClientHello is still NONOS.

#![no_std]

/// curl User-Agent, as curl 8.11.1 sends it.
pub const TOOL: &str = "curl/8.11.1";
