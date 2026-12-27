// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tools this image carries, as the kernel tells the shell at its spawn:
//! one argv word, `tools=` and the service names joined by commas. The
//! Launchpad shows a tile of `TOOL_APPS` only for a tool named there. A
//! shell started with no such word (an older kernel) shows them all.

use alloc::vec::Vec;

/// The prefix of the word that names the tools.
pub const PREFIX: &[u8] = b"tools=";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ToolsHere {
    /// No word said which tools are here: every tile shows.
    #[default]
    Unsaid,
    /// The service names the kernel said, and only these.
    Named(Vec<Vec<u8>>),
}

impl ToolsHere {
    /// From the bytes of argv, its words split by NUL: the first word with
    /// `PREFIX`; with none, `Unsaid`.
    pub fn from_args(args: &[u8]) -> ToolsHere {
        args.split(|&b| b == 0)
            .find_map(|w| w.strip_prefix(PREFIX))
            .map(|list| {
                ToolsHere::Named(
                    list.split(|&b| b == b',').filter(|n| !n.is_empty()).map(Vec::from).collect(),
                )
            })
            .unwrap_or(ToolsHere::Unsaid)
    }

    /// Whether the tool of `service` is here.
    pub fn has(&self, service: &[u8]) -> bool {
        match self {
            ToolsHere::Unsaid => true,
            ToolsHere::Named(names) => names.iter().any(|n| n.as_slice() == service),
        }
    }
}
