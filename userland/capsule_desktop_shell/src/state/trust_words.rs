// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the trust prompt says, to trust a key or to stop trusting it, and
//! the toast its answer leaves. The key is
//! named by the id the Marketplace card shows for it, spelt by
//! `nonos_market_proto::key_id`.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_market_proto::key_id::grouped;
use nonos_market_proto::status_name;

pub const TITLE: &str = "Trust this developer key?";
pub const UNTRUST_TITLE: &str = "Stop trusting this developer key?";
pub const RIGHTS: &str =
    "Apps signed by this key run on this machine with the rights they ask for.";
pub const LOSES: &str = "Apps signed by this key are no longer vouched for here, and none \
                         installs until the key is trusted again.";
pub const LABEL: &str = "Developer key";
/// Said when the panel cuts the body, while Trust is held.
pub const CUT: &str = "! key id hidden - do not trust";
pub const NOT_TRUSTED: &[u8] = b"Not trusted";
pub const STILL_TRUSTED: &[u8] = b"Still trusted";

/// The id of `key` as the Marketplace card shows it.
pub fn key_text(key: &[u8; 32]) -> String {
    grouped(blake3::hash(key).as_bytes())
}

/// The title of the prompt.
pub fn title(revoke: bool) -> &'static str {
    if revoke {
        UNTRUST_TITLE
    } else {
        TITLE
    }
}

/// The prompt body: the app name, what the answer means, and the key.
pub fn body(name: &str, key: &[u8; 32], revoke: bool) -> String {
    let means = if revoke { LOSES } else { RIGHTS };
    format!("{name}. {means} {LABEL}: {}", key_text(key))
}

/// The toast when the person declines: the trust of the key is unchanged.
pub fn declined(revoke: bool) -> &'static [u8] {
    if revoke {
        STILL_TRUSTED
    } else {
        NOT_TRUSTED
    }
}

/// EIO from the market: the answer holds this boot, but its write of the
/// keys did not reach the disk.
const HELD_THIS_BOOT: i32 = -5;

/// The toast after an approval: the market took the answer (status 0),
/// took it for this boot only (EIO), refused it with a status, or did not
/// answer (None).
pub fn answered(name: &[u8], revoke: bool, status: Option<i32>) -> Vec<u8> {
    let why = match status {
        Some(0) => {
            let done: &[u8] = if revoke { b"Stopped trusting" } else { b"Trusted" };
            return [done, b" the developer key of ", name].concat();
        }
        Some(HELD_THIS_BOOT) => {
            let (done, after): (&[u8], &[u8]) = if revoke {
                (b"Stopped trusting", b": it is trusted again after a restart")
            } else {
                (b"Trusted", b": it could not be kept on the disk")
            };
            return [done, b" the developer key of ", name, b" for this boot only", after].concat();
        }
        Some(status) => status_name(status).map_or_else(|| format!("{status}"), String::from),
        None => String::from("no reply"),
    };
    let what = if revoke { "did not take back the key" } else { "did not take the key" };
    format!("The market {what} ({why})").into_bytes()
}
