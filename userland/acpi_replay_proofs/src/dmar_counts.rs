// NONOS Operating System (AGPL-3.0-or-later)
//! What the DMAR replay counts as the walk hands it each structure.

use crate::kernel::dmar_andd::{parse_andd, ANDD_TYPE};
use crate::kernel::dmar_parse::parse_drhd;
use crate::kernel::dmar_rmrr::{parse_rmrr, RMRR_TYPE};
use crate::kernel::dmar_scope::UnitScope;
use crate::kernel::dmar_walk::Each;

const DRHD_TYPE: u16 = 0;

/// The DMAR structures by kind: units taken and declined, RMRRs and ANDDs read.
#[derive(Default)]
pub struct DmarCounts {
    pub units: usize,
    pub declined: usize,
    pub rmrr: usize,
    pub andd: usize,
}

impl Each for DmarCounts {
    fn each(&mut self, kind: u16, bytes: &[u8]) {
        match kind {
            DRHD_TYPE => {
                let mut scope: UnitScope = UnitScope::EMPTY;
                if parse_drhd(bytes, &mut scope) {
                    self.units += 1;
                } else {
                    self.declined += 1;
                }
            }
            RMRR_TYPE => self.rmrr += usize::from(parse_rmrr(bytes).is_some()),
            ANDD_TYPE => self.andd += usize::from(parse_andd(bytes).is_some()),
            _ => {}
        }
    }
}
