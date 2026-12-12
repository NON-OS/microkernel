// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words of the review prompt and of the toast after it: what gets
//! signed, said whole, and why the market did not post it, said plainly.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_market_proto::status::{E_INVAL, E_IO, E_MSGSIZE, E_NODATA, E_PERM, E_ROFS, E_STALE};

pub const TITLE: &str = "Post this review?";
pub const SIGNED: &str = "It is signed by the review key of this machine and shared with the City.";
/// Said when the panel cuts the body, while Post is held.
pub const CUT: &str = "! review cut - shorten it to post";
pub const NOT_POSTED: &[u8] = b"Review not posted";

/// The prompt body: the app, the stars, the words in quotes, and what
/// posting means.
pub fn body(listing: &str, stars: u8, text: &str) -> String {
    format!("{listing}: {stars} of 5 stars. \"{text}\" {SIGNED}")
}

/// Why the market did not post a review, for a status it answered.
pub fn why(status: i32) -> String {
    let said = match status {
        E_NODATA => "the app is not installed here, or names no release",
        E_STALE => "the clock, the review key or the reviews of this machine are not ready",
        E_IO => "the disk of this machine did not keep it",
        E_ROFS => "this boot keeps nothing, so no review key is kept here",
        E_INVAL => "the market refused the words or the stars",
        E_MSGSIZE => "this machine keeps reviews of 128 apps already",
        E_PERM => "the market takes reviews only from this desktop",
        _ => return format!("status {status}"),
    };
    String::from(said)
}

/// The toast after a Post: the market posted it (status 0), refused it
/// with a status, or did not answer (None).
pub fn answered(listing: &[u8], status: Option<i32>) -> Vec<u8> {
    let why = match status {
        Some(0) => {
            let mut line = b"Posted the review of ".to_vec();
            line.extend_from_slice(listing);
            return line;
        }
        Some(status) => why(status),
        None => String::from("the market did not answer"),
    };
    format!("Review not posted: {why}").into_bytes()
}

/// The serial line a gate reads back after a Post or a Cancel: the words the
/// toast shows, so a run that cannot see the toast still has the answer.
pub fn said(toast: &[u8]) -> Vec<u8> {
    [b"[SHELL] ".as_slice(), toast, b"\n"].concat()
}
