// NONOS Operating System (AGPL-3.0-or-later)
//! A release of the click the input queue had no room for: it is posted
//! again until it goes, over a gap, a close and a new transport too, so the
//! button never stays down.

use nonos_libc::refuse_posts;

use crate::model::mac::Mac;
use crate::pad_tests::{clicked, finger, lift, press};

fn turns(mac: &mut Mac, n: usize) -> Vec<String> {
    (0..n).flat_map(|_| mac.turn()).collect()
}

type Way = (&'static str, fn(&mut Mac));

/// The ways a click held is let go.
const WAYS: [Way; 3] = [
    ("lifted", |mac| {
        lift(mac);
    }),
    ("a gap", |mac| {
        mac.lose_one();
        mac.hold(0, &[]);
    }),
    ("a close", |mac| mac.close()),
];

#[test]
fn a_release_the_queue_refused_is_posted_once_it_takes_it() {
    for (way, let_go) in WAYS {
        for refused in [1, 3] {
            let mut mac = clicked();
            refuse_posts(refused);
            let_go(&mut mac);
            assert_eq!(turns(&mut mac, 40), ["-button1"], "{way}, refused {refused} times");
        }
    }
}

#[test]
fn a_release_owed_comes_before_the_next_click() {
    let mut mac = clicked();
    refuse_posts(1);
    mac.lose_one();
    mac.hold(0, &[]);
    assert_eq!(mac.turn().len(), 0);
    let seen = [press(&mut mac), press(&mut mac), turns(&mut mac, 20)].concat();
    assert_eq!(seen, ["-button1", "+button1"], "and it is not let go again");
}

#[test]
fn reports_that_wait_together_settle_the_release_owed_in_order() {
    let lifted = [0, 0, 0];
    let again = [0, 0, 1, 1];
    for (buttons, refused, want) in [
        (&again[..], 1, &["-button1", "+button1"][..]),
        // Refused until the new click is down, whose release is its own.
        (&again, 3, &["+button1"]),
        (&lifted, 2, &["-button1"]),
    ] {
        let mut mac = clicked();
        refuse_posts(refused);
        buttons.iter().for_each(|&b| finger(&mut mac, b));
        assert_eq!(turns(&mut mac, 20), want, "{buttons:?} refused {refused} times");
    }
}
