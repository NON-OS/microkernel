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
//! What a drafter learns from: the finished answers of the target model on
//! this machine, each the end of its context and the tokens the target
//! made after it. An engine with a draft keeps them as its requests end,
//! up to TOKENS in all, the oldest going first; they never leave the
//! engine, and the night job (`night`) learns from them.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// Context tokens kept before an answer: enough for the state of the drafter at
/// each answer token to be the state it drafts from in the wave.
pub const CONTEXT: usize = 256;
/// The tokens all lessons may hold together.
pub const TOKENS: usize = 1 << 18;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lesson {
    pub context: Vec<u32>,
    pub answer: Vec<u32>,
}

#[derive(Default)]
pub struct Lessons {
    kept: VecDeque<Lesson>,
    tokens: usize,
}

impl Lessons {
    /// Keeps the answer that ends `whole` (its last `answer` tokens), with
    /// up to CONTEXT tokens before it. An empty answer teaches nothing.
    pub fn keep(&mut self, whole: &[u32], answer: usize) {
        let Some(start) = whole.len().checked_sub(answer).filter(|_| answer > 0) else { return };
        let context = whole[start.saturating_sub(CONTEXT)..start].to_vec();
        let lesson = Lesson { context, answer: whole[start..].to_vec() };
        let n = lesson.context.len() + lesson.answer.len();
        if n > TOKENS {
            return;
        }
        while self.tokens + n > TOKENS {
            let Some(gone) = self.kept.pop_front() else { break };
            self.tokens -= gone.context.len() + gone.answer.len();
        }
        self.tokens += n;
        self.kept.push_back(lesson);
    }

    /// Every lesson kept, oldest first, and none left.
    pub fn take(&mut self) -> Vec<Lesson> {
        self.tokens = 0;
        self.kept.drain(..).collect()
    }

    pub fn len(&self) -> usize {
        self.kept.len()
    }

    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }
}
