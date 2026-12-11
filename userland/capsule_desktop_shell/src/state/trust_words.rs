// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the trust prompt says, and the toast its answer leaves. The key is
//! named by the id the Marketplace card shows for it, spelt by
//! `nonos_market_proto::key_id`.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_market_proto::key_id::grouped;
use nonos_market_proto::status_name;

pub const TITLE: &str = "Trust this developer key?";
pub const RIGHTS: &str =
    "Apps signed by this key run on this machine with the rights they ask for.";
pub const LABEL: &str = "Developer key";
/// Said when the panel cuts the body, while Trust is held.
pub const CUT: &str = "! key id hidden - do not trust";
pub const NOT_TRUSTED: &[u8] = b"Not trusted";

/// The id of `key` as the Marketplace card shows it.
pub fn key_text(key: &[u8; 32]) -> String {
    grouped(blake3::hash(key).as_bytes())
}

/// The prompt body: the app name, what trusting the key means, and the key.
pub fn body(name: &str, key: &[u8; 32]) -> String {
    format!("{name}. {RIGHTS} {LABEL}: {}", key_text(key))
}

/// The toast after a Trust: the market took the key (status 0), refused it
/// with a status, or did not answer (None).
pub fn answered(name: &[u8], status: Option<i32>) -> Vec<u8> {
    let why = match status {
        Some(0) => {
            let mut line = b"Trusted the developer key of ".to_vec();
            line.extend_from_slice(name);
            return line;
        }
        Some(status) => status_name(status).map_or_else(|| format!("{status}"), String::from),
        None => String::from("no reply"),
    };
    format!("The market did not take the key ({why})").into_bytes()
}
