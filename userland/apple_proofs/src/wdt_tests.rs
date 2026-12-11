// NONOS Operating System (AGPL-3.0-or-later)
//! The watchdog of Apple against a model of its registers, in Asahi Linux
//! order: arming zeroes the count, then sets the bite time in 24 MHz ticks,
//! then RESET_EN; a timeout past what 32 bits hold is cut to 178 s;
//! feeding zeroes the count; restart sets RESET_EN, a bite time of 0 and a
//! count of 0, then reads the count back; nothing outside WD1 is touched.

use std::cell::RefCell;

use crate::apple::wdt::*;

#[derive(Default)]
struct Model {
    log: RefCell<Vec<(char, u64, u32)>>,
}

impl WdtRegs for &Model {
    fn read32(&self, offset: u64) -> u32 {
        self.log.borrow_mut().push(('r', offset, 0));
        if offset == WD1_CTRL {
            CTRL_RESET_EN
        } else {
            0
        }
    }
    fn write32(&self, offset: u64, value: u32) {
        assert!(offset < WINDOW_LEN && offset >= 0x10, "outside WD1");
        self.log.borrow_mut().push(('w', offset, value));
    }
}

#[test]
fn arming_feeding_and_disarming_follow_linux() {
    let m = Model::default();
    let w = Wdt::new(&m);
    assert_eq!(w.arm(30), 30);
    assert_eq!(
        *m.log.borrow(),
        [
            ('w', WD1_CUR_TIME, 0),
            ('w', WD1_BITE_TIME, 30 * 24_000_000),
            ('w', WD1_CTRL, CTRL_RESET_EN)
        ]
    );
    assert_eq!(w.arm(1000), 178, "cut to what the bite time holds");
    assert_eq!(w.arm(0), 1, "never a bite time of 0, which would reset now");
    m.log.borrow_mut().clear();
    w.feed();
    w.disarm();
    assert_eq!(*m.log.borrow(), [('w', WD1_CUR_TIME, 0), ('w', WD1_CTRL, 0)]);
    assert!(w.armed());
}

#[test]
fn restart_queues_the_reset_at_once_and_reads_back() {
    let m = Model::default();
    Wdt::new(&m).restart();
    let want = [
        ('w', WD1_CTRL, CTRL_RESET_EN),
        ('w', WD1_BITE_TIME, 0),
        ('w', WD1_CUR_TIME, 0),
        ('r', WD1_CUR_TIME, 0),
    ];
    assert_eq!(*m.log.borrow(), want);
}
