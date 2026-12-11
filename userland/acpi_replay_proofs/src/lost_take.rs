// NONOS Operating System (AGPL-3.0-or-later)
//! The replay host as it first was, kept only to measure what it cost: every
//! answer is NoHardware but the FACS Global Lock word, which came back as
//! the new value, so each take of the lock looked lost and every Lock field
//! waited out the time budget. tests/lock_word.rs and examples/budget_census.rs
//! load DSDTs under it and under NoHardware, so the two figures stand side by
//! side. Nothing in the replay itself uses it.

use nonos_aml::exec::{Host, RegionAccess};
use nonos_aml::object::Object;

use crate::aml::NoHardware;

/// The replay host as it was: every answer the same but the lock word,
/// which came back as `new`, so each take looked lost.
pub struct LostTake(pub NoHardware);

impl Host for LostTake {
    fn sleep(&mut self, ms: u64) {
        self.0.sleep(ms)
    }
    fn stall(&mut self, us: u64) {
        self.0.stall(us)
    }
    fn timer(&mut self) -> u64 {
        self.0.timer()
    }
    fn debug(&mut self, v: &Object) {
        self.0.debug(v)
    }
    fn fatal(&mut self, k: u8, c: u32, a: u64) {
        self.0.fatal(k, c, a)
    }
    fn region_read(&mut self, a: &RegionAccess<'_>) -> Option<u64> {
        self.0.region_read(a)
    }
    fn region_write(&mut self, a: &RegionAccess<'_>, v: u64) -> bool {
        self.0.region_write(a, v)
    }
    fn transaction(&mut self, a: &RegionAccess<'_>, c: [u8; 3], w: Option<&[u8]>, d: &mut Vec<u8>) -> bool {
        self.0.transaction(a, c, w, d)
    }
    fn gpio(&mut self, c: &[u8], p: u32, n: u32, w: Option<u64>) -> Option<u64> {
        self.0.gpio(c, p, n, w)
    }
    fn table(&mut self, s: &[u8], o: &[u8], t: &[u8]) -> Option<Vec<u8>> {
        self.0.table(s, o, t)
    }
    fn admit_table(&mut self, b: &[u8]) -> bool {
        self.0.admit_table(b)
    }
    fn lock_word(&mut self, _: u32, new: u32) -> Option<u32> {
        Some(new)
    }
    fn lock_released(&mut self) {
        self.0.lock_released()
    }
}
