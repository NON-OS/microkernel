// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One bounded page of the ended epochs of a fee ledger.

use alloc::vec::Vec;
use nonos_settle_proto::PoolSource;

#[path = "pool_page_io.rs"]
mod pool_page_io;

const PAGE_EPOCHS: u64 = 8;
const WORK: u8 = 1;
const CREATOR: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Epoch,
    Share { epoch: u64, pool: u8 },
    Done,
}

/// One positive share, in NOX atomic units.
pub(crate) struct Share {
    pub(crate) epoch: u64,
    pub(crate) creator: bool,
    pub(crate) amount: [u8; 32],
}

/// A page scoped to its contract, network and account.
pub(crate) struct PoolPage {
    source: PoolSource,
    chain: u64,
    account: [u8; 20],
    step: Step,
    /// The inclusive lower bound of the current page.
    pub(crate) lower: u64,
    /// The exclusive upper bound, once the epoch read holds.
    pub(crate) upper: Option<u64>,
    pub(crate) shares: Vec<Share>,
    pub(crate) refused: bool,
}

impl PoolPage {
    /// Start at the epoch returned by the ledger. Refuse the zero address.
    pub(crate) fn new(source: PoolSource, chain: u64, account: [u8; 20]) -> Option<Self> {
        if account == [0; 20] {
            return None;
        }
        Some(Self {
            source,
            chain,
            account,
            step: Step::Epoch,
            lower: 0,
            upper: None,
            shares: Vec::new(),
            refused: false,
        })
    }

    /// The cached page may only be used on its original network and account.
    pub(crate) fn matches(&self, chain: u64, account: [u8; 20]) -> bool {
        self.chain == chain && self.account == account
    }

    /// Whether all reads for this page have completed.
    pub(crate) fn done(&self) -> bool {
        self.step == Step::Done
    }

    /// Start the older page, or refresh from the current epoch after the last.
    pub(crate) fn advance(&mut self) {
        if self.refused {
            self.refused = false;
        } else if self.done() {
            if self.lower == 0 {
                self.upper = None;
                self.shares.clear();
                self.step = Step::Epoch;
            } else {
                self.window(self.lower);
            }
        }
    }

    fn window(&mut self, upper: u64) {
        self.shares.clear();
        self.upper = Some(upper);
        self.lower = upper.saturating_sub(PAGE_EPOCHS);
        self.step =
            upper.checked_sub(1).map_or(Step::Done, |epoch| Step::Share { epoch, pool: WORK });
    }

    fn record(&mut self, epoch: u64, pool: u8, amount: [u8; 32]) {
        if amount != [0; 32] {
            self.shares.push(Share { epoch, creator: pool == CREATOR, amount });
        }
        self.step = if pool == WORK {
            Step::Share { epoch, pool: CREATOR }
        } else if epoch > self.lower {
            Step::Share { epoch: epoch.saturating_sub(1), pool: WORK }
        } else {
            Step::Done
        };
    }
}
