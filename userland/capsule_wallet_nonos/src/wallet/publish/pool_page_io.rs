// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Translate the active page step to a settlement read and back.

use alloc::{vec, vec::Vec};
use nonos_settle_proto::{parse_read_reply, Read};

use super::super::pool_words::{address_word, epoch_word, word};
use super::{PoolPage, Step};

impl PoolPage {
    /// The next bounded read, with no transaction calldata or signing step.
    pub(crate) fn next(&self) -> Option<Read> {
        if self.refused {
            return None;
        }
        let (epoch_view, share_view) = self.source.views();
        let (view, args) = match self.step {
            Step::Epoch => (epoch_view, Vec::new()),
            Step::Share { epoch, pool } => {
                (share_view, vec![word(u64::from(pool)), word(epoch), address_word(self.account)])
            }
            Step::Done => return None,
        };
        Some(Read { chain_id: self.chain, view, args })
    }

    /// Accept exactly one ABI word. Keep the failed read pending for retry.
    pub(crate) fn accept(&mut self, reply: &[u8]) {
        let words = parse_read_reply(reply);
        let Some([value]) = words.as_deref() else {
            self.refused = true;
            return;
        };
        match self.step {
            Step::Epoch => match epoch_word(value) {
                Some(epoch) => self.window(epoch),
                None => self.refused = true,
            },
            Step::Share { epoch, pool } => self.record(epoch, pool, *value),
            Step::Done => self.refused = true,
        }
    }
}
