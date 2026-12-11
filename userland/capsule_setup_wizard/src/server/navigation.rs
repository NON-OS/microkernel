//! Review edits, lock history and transitions between setup screens.

use super::super::order::{review_target, DONE, LOCAL_SOFTWARE, LOCK, MODE, NETWORK, REVIEW};
use super::Outcome;

/// Tracks a review edit and whether the desktop lock choice has been made.
#[derive(Default)]
pub struct Navigation {
    editing: bool,
    lock_seen: bool,
    after_mode: bool,
    software_seen: bool,
}

impl Navigation {
    /// Whether this screen was opened to edit a review answer.
    pub fn editing(&self) -> bool {
        self.editing && !self.after_mode
    }

    /// Whether an empty lock screen can give way to the mode choice.
    pub fn can_defer_lock(&self) -> bool {
        !self.editing && !self.lock_seen && !self.after_mode
    }

    /// Whether a late disk answer may still populate the software choice.
    pub fn may_restore_software(&self) -> bool {
        !self.software_seen
    }

    /// Apply a screen result, preserving the install lock skip and review return.
    pub fn apply(&mut self, step: u8, outcome: Outcome, installing: bool) -> u8 {
        let next = self.next(step, outcome, installing);
        self.software_seen |= step == LOCAL_SOFTWARE || next == LOCAL_SOFTWARE;
        next
    }

    fn next(&mut self, step: u8, outcome: Outcome, installing: bool) -> u8 {
        if matches!(outcome, Outcome::DeferLock) {
            return if step == LOCK && self.can_defer_lock() { MODE } else { step };
        }
        if let Outcome::Edit(key) = outcome {
            if step == REVIEW {
                if let Some(target) = review_target(key) {
                    self.editing = true;
                    return target;
                }
            }
            return step;
        }
        let forward = matches!(outcome, Outcome::Advance);
        if matches!(outcome, Outcome::Stay) {
            return step;
        }
        if step == LOCK && forward {
            self.lock_seen = true;
        }
        if step == LOCK && self.after_mode {
            self.after_mode = false;
            if !forward {
                return MODE;
            }
            if !self.editing {
                return NETWORK;
            }
        }
        if step == MODE && (forward || self.editing) {
            if installing {
                self.lock_seen = false;
            } else if !self.lock_seen {
                self.after_mode = true;
                return LOCK;
            }
        }
        if self.editing {
            self.editing = false;
            return REVIEW;
        }
        let next = if forward { step.saturating_add(1).min(DONE) } else { step.saturating_sub(1) };
        if next == LOCK && installing {
            if forward {
                MODE
            } else {
                LOCK.saturating_sub(1)
            }
        } else {
            next
        }
    }
}
