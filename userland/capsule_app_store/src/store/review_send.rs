// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `w` opens a review of the app selected, and Enter in it asks the shell
//! to show it for a click on Post. The market signs only what the shell
//! hands it, so this window never holds the review key.

use super::asked::Asked;
use super::draft::{Draft, Typed};
use super::fill_order::await_post;
use super::fill_step::now_ms;
use super::progress::Progress;
use super::review_said::{draft_refused, Post};
use super::state::State;
use super::trust_ask::OP_ASK_REVIEW;
use super::trust_send::ask_shell;

impl State {
    /// `w`: a draft for the app selected when it is installed here.
    pub fn open_draft(&mut self) -> Option<Asked> {
        let l = self.current()?;
        let kept = self.room == crate::need::Room::Disk;
        if let Some(no) = draft_refused(l.progress == Progress::Installed, kept) {
            return Some(Asked::Review(no));
        }
        self.draft = Some(Draft::new(&l.id));
        None
    }

    /// A key while a draft is open, or None when none is: whether the
    /// window changed.
    pub fn draft_key(&mut self, code: u32) -> Option<bool> {
        Some(match self.draft.as_mut()?.key(code) {
            Typed::Changed => true,
            Typed::Kept => false,
            Typed::Cancel => {
                self.draft = None;
                true
            }
            Typed::Post => {
                self.asked = Some(Asked::Review(self.post_draft()));
                true
            }
        })
    }

    /// Ask the shell to raise the prompt. Once it is up the draft is done:
    /// the reviews are read again until they show it.
    fn post_draft(&mut self) -> Post {
        let Some(body) = self.draft.as_ref().and_then(Draft::body) else {
            return Post::NoStars;
        };
        let post = ask_shell(OP_ASK_REVIEW, &body).map_or(Post::Silent, Post::Said);
        if post == Post::Said(0) {
            let Some(draft) = self.draft.take() else { return post };
            let stars = draft.stars.unwrap_or(0);
            let listing = self.listings.iter_mut().find(|l| l.id == draft.listing);
            if let Some(l) = listing {
                await_post(&mut l.known, stars, draft.text, now_ms());
            }
        }
        post
    }
}
