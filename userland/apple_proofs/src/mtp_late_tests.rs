// NONOS Operating System (AGPL-3.0-or-later)
//! What comes late at MTP: a fault of a keyboard that is up is told whatever
//! its DART held before.

use crate::apple::mtp_kept::Kept;
use crate::apple::mtp_state::{Off, Reached};
use crate::arch::aarch64::iommu::dart::regs::ERROR;
use crate::arch::aarch64::iommu::dart::unit::Dart;
use crate::dart_unit_model::{Regs, P3_36};

/// The codes logged, for a code the DART records before each step.
fn logged(steps: &[(u32, Reached)]) -> Vec<u16> {
    let regs = Regs::new(P3_36, 4);
    let dart = Dart::reset(&regs).unwrap();
    let (mut k, mut log) = (Kept::EMPTY, Vec::new());
    for &(code, reached) in steps {
        if code != 0 {
            regs.set(ERROR, 0x8000_0000 | code);
        }
        k.reached(reached);
        if k.wants_fault() {
            let f = dart.fault();
            if k.looked(f.map(|_| Off::NotGiven)) {
                log.push(f.unwrap().code);
            }
        }
    }
    log
}

#[test]
fn a_fault_after_the_keyboard_is_up_is_told() {
    use Reached::{Enabled, Hello, Started};
    assert_eq!(logged(&[(1, Started), (2, Hello), (0, Enabled), (8, Enabled)]), [1, 8]);
    assert_eq!(logged(&[(1, Started), (0, Enabled), (8, Enabled), (4, Enabled)]), [1, 8]);
    assert_eq!(logged(&[(0, Started), (2, Enabled), (8, Enabled), (4, Enabled)]), [2, 8]);
    assert_eq!(logged(&[(0, Started), (0, Enabled), (8, Enabled), (4, Enabled)]), [8]);
}
