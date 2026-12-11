// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the shell answered when asked to raise the review prompt, in words.

use super::trust_said::{E_BUSY, E_INVAL, E_PERM};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Post {
    /// The shell answered with this status.
    Said(i32),
    /// No shell holds its service, or it did not answer in time.
    Silent,
    /// Enter before stars were picked, so nothing was sent.
    NoStars,
    /// `w` on an app not installed here: only an install can be reviewed.
    NotInstalled,
}

pub fn said(post: Post) -> &'static [u8] {
    match post {
        Post::Said(0) => b"read your review on the screen and click Post to sign and share it",
        Post::Said(E_BUSY) => b"another prompt is open: answer it, then press Enter",
        Post::Said(E_PERM) => b"the system did not ask: only the Marketplace may ask it",
        Post::Said(E_INVAL) => b"the system did not ask: it refused these words or stars",
        Post::Said(_) => b"the system did not ask: the desktop refused the request",
        Post::Silent => b"the system did not ask: the desktop did not answer",
        Post::NoStars => b"pick the stars first: left and right",
        Post::NotInstalled => b"install it first: a review is of an app installed here",
    }
}
