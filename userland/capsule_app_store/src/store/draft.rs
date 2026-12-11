// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A review being written in the Marketplace: stars and one line of words
//! for an app installed here. Nothing leaves the window until Enter, and
//! then only as an ask to the shell, which shows the words before the
//! market signs them.

use alloc::vec::Vec;

use nonos_app_skeleton::{KEY_BACKSPACE, KEY_ENTER, KEY_ESC, KEY_LEFT, KEY_RIGHT};
use nonos_market_proto::write_review_body;

/// The most bytes of words: a review the prompt of the shell and the card
/// show whole.
pub const TEXT_MOST: usize = 280;
pub const STARS_MOST: u8 = 5;
pub const HEADING: &str = "Your review";
pub const NO_STARS: &[u8] = b"No stars yet: left and right pick them";
pub const NOTE: &str = "Enter shows it to post. Posted, it is signed by the review key of this \
                        machine and shared with the City: it is not anonymous.";
pub const KEYS: &[u8] = b"left/right stars    type the words    Enter post    Esc cancel";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Draft {
    pub listing: Vec<u8>,
    /// None until the person picks them: a review never has stars it was
    /// not given.
    pub stars: Option<u8>,
    pub text: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Typed {
    Changed,
    Kept,
    Post,
    Cancel,
}

impl Draft {
    pub fn new(listing: &[u8]) -> Draft {
        Draft { listing: listing.to_vec(), stars: None, text: Vec::new() }
    }

    /// What a key does while the draft is open: it takes every key.
    pub fn key(&mut self, code: u32) -> Typed {
        let changed = match code {
            KEY_ESC => return Typed::Cancel,
            KEY_ENTER => return Typed::Post,
            KEY_LEFT => self.stars_to(self.stars.map_or(1, |s| s.saturating_sub(1).max(1))),
            KEY_RIGHT => self.stars_to(self.stars.map_or(STARS_MOST, |s| (s + 1).min(STARS_MOST))),
            KEY_BACKSPACE => self.text.pop().is_some(),
            c if (0x20..0x7F).contains(&c) && self.text.len() < TEXT_MOST => {
                self.text.extend(u8::try_from(c).ok());
                true
            }
            _ => false,
        };
        if changed {
            Typed::Changed
        } else {
            Typed::Kept
        }
    }

    fn stars_to(&mut self, stars: u8) -> bool {
        let was = self.stars.replace(stars);
        was != Some(stars)
    }

    /// The stars as the draft shows them.
    pub fn stars_line(&self) -> Vec<u8> {
        match self.stars {
            Some(1) => b"1 of 5 stars".to_vec(),
            Some(n) => alloc::format!("{n} of 5 stars").into_bytes(),
            None => NO_STARS.to_vec(),
        }
    }

    /// The ask the shell reads, or None while no stars are picked.
    pub fn body(&self) -> Option<Vec<u8>> {
        write_review_body(&self.listing, self.stars?, &self.text)
    }
}
