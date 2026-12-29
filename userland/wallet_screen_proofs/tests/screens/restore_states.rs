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
//! Restoring from a backup file: the files, one picked, its password, the
//! wallet it holds named before anything is stored, and what is said when
//! a wallet is here already. The keyring's answers are handed to it here.

use nonos_app_skeleton::{KEY_BACKSPACE, KEY_ENTER, KEY_ESC};
use nonos_backup::format::Refused;
use nonos_backup::job::{Done, Offer};
use nonos_backup::seal::PARAMS;
use wallet_screen_proofs::wallet::backup::restore::{date, standing, At, Standing};
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::state::{State, VIEW_HOME, VIEW_RESTORE, VIEW_SETTINGS};
use wallet_screen_proofs::wallet::vault::backup_files::named;

use crate::side_keys::{click, key, presses};
use crate::side_states::{opened, welcome};

const PASSWORD: &str = "Caf\u{e9} am Fluss 12";
const OFFER: Offer = Offer { address: [0x3c; 20], day: 20_811, tagged: true };

/// The backup every case picks, sealed once: its salt and parameters are
/// fixed, so each seal gives these bytes.
fn file() -> Vec<u8> {
    static SEALED: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let words = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
        abandon abandon about";
    let mut fast = PARAMS;
    fast.t = 3;
    let mark = (&[0x3c; 4], 20_811);
    let seal = || {
        nonos_backup::seal(words.as_bytes(), PASSWORD.as_bytes(), &[7; 32], mark, fast, &mut || {})
            .unwrap()
    };
    SEALED.get_or_init(seal).clone()
}

/// On a machine with no wallet: two files to pick from.
pub fn pick() -> State {
    let mut s = welcome();
    s.vault.restore_tried = true;
    s.view = VIEW_RESTORE;
    s.restore.files =
        vec!["/data/wallet-backup.nbak".into(), "/data/old/wallet-of-the-shop.nbak".into()];
    s
}

pub fn none() -> State {
    let mut s = pick();
    s.restore.files.clear();
    s
}

pub fn password() -> State {
    let mut s = pick();
    s.restore.picked(1, Ok(file()));
    PASSWORD.chars().for_each(|c| s.restore.typed(c));
    s
}

/// The password was wrong, or the file is damaged: one answer.
pub fn wrong() -> State {
    let mut s = password();
    s.restore.at = At::Opening;
    s.restore.answered(Done::Refused(Refused::Locked));
    s
}

fn offered(mut s: State) -> State {
    s.restore.at = At::Opening;
    s.restore.answered(Done::Offer(OFFER));
    s
}

pub fn confirm() -> State {
    offered(password())
}

/// A stored wallet this boot could not open is left as it is.
pub fn beside() -> State {
    let mut s = confirm();
    s.vault.present = true;
    s
}

/// Another wallet is open here.
pub fn another() -> State {
    let mut s = opened(VIEW_RESTORE);
    s.restore.files = vec!["/data/wallet-backup.nbak".into()];
    s.restore.picked(0, Ok(file()));
    offered(s)
}

pub fn restore_flow() {
    let mut s = welcome();
    s.vault.restore_tried = true;
    assert!(presses(&s).contains(&Press::Footer(3)), "offered on the first screen");
    click(&mut s, Press::Footer(3));
    assert_eq!(s.view, VIEW_RESTORE);
    assert!(s.restore.said.is_some(), "the store does not answer here, and it is said");

    /* What is no backup is refused before a password is asked for. */
    let mut s = pick();
    for (bad, word) in [
        (Ok(b"PK\x03\x04".to_vec()), "not a wallet backup"),
        (Ok(file()[..150].to_vec()), "damaged"),
        (Ok([&file()[..], &[0; 9]].concat()), "damaged"),
        (Err("too long"), "too long"),
    ] {
        s.restore.picked(0, bad);
        assert!(s.restore.at == At::Pick && s.restore.said.unwrap().contains(word), "{word}");
    }

    /* Letters past ASCII are typed; arrows and function keys are not. */
    let mut s = password();
    assert_eq!(s.restore.password, PASSWORD);
    let at = s.restore.password.as_ptr();
    key(&mut s, 0x1201);
    key(&mut s, 0x1106);
    key(&mut s, 0xE9);
    key(&mut s, KEY_BACKSPACE);
    assert_eq!((s.restore.password.as_str(), s.restore.password.as_ptr()), (PASSWORD, at));

    /* A refusal keeps the file and not the password, and another try is
     * open at once, however many there were. */
    let mut s = wrong();
    for _ in 0..50 {
        assert!(s.restore.at == At::Password && s.restore.password.is_empty());
        let said = s.restore.said.unwrap();
        assert!(said.contains("password is wrong") && said.contains("file is damaged"));
        PASSWORD.chars().for_each(|c| s.restore.typed(c));
        assert!(presses(&s).contains(&Press::Footer(0)));
        s.restore.at = At::Opening;
        s.restore.answered(Done::Refused(Refused::Locked));
    }

    /* Shown and not stored; no to it, and nothing of it stays. */
    let mut s = confirm();
    assert!(s.restore.password.is_empty() && s.vault.wallet_id == 0 && !s.acct.address_ready);
    assert!(presses(&s).contains(&Press::Footer(0)));
    /* The keyring does not answer here: nothing is taken up, and it can be
     * asked again. */
    click(&mut s, Press::Footer(0));
    assert!(s.vault.wallet_id == 0 && !s.acct.address_ready && s.restore.said.is_some());
    assert_eq!(s.restore.at, At::Confirm(OFFER));
    click(&mut s, Press::Footer(1));
    assert!(s.restore.at == At::Pick && s.restore.file.is_empty());

    /* Never over an open wallet; the same one is said, not stored twice. */
    let mut s = another();
    assert!(!presses(&s).contains(&Press::Footer(0)));
    /* The call behind the button refuses it too. */
    let before = (s.vault.wallet_id, s.acct.address);
    wallet_screen_proofs::wallet::backup::restore_calls::take(&mut s);
    assert_eq!((s.vault.wallet_id, s.acct.address, s.view), (before.0, before.1, VIEW_RESTORE));
    assert!(s.restore.said.is_none(), "the keyring was not asked");
    s.acct.address = OFFER.address;
    assert!(!presses(&s).contains(&Press::Footer(0)));

    /* A wallet in memory beside a stored one writes no account list: the
     * one on the disk is the stored wallet's. No disk answers here, so a
     * list that is written is refused. */
    let mut s = beside();
    assert!(wallet_screen_proofs::wallet::accounts::save(&s));
    s.vault.saved = true;
    assert!(!wallet_screen_proofs::wallet::accounts::save(&s));

    /* Locked or left while it is opened: what comes back is put away. */
    let mut s = password();
    s.restore.at = At::Opening;
    wallet_screen_proofs::wallet::event::lock(&mut s);
    assert_eq!((s.restore.at, s.restore.password.as_str()), (At::Dropped, ""));
    assert!(s.restore.answered(Done::Offer(OFFER)), "the keyring is told to forget it");
    assert_eq!(s.restore.at, At::Pick);
    let mut s = pick();
    key(&mut s, KEY_ESC);
    assert_eq!(s.view, VIEW_HOME);
    let mut s = opened(VIEW_RESTORE);
    key(&mut s, KEY_ESC);
    assert_eq!(s.view, VIEW_SETTINGS);
    let mut s = password();
    s.restore.password.clear();
    key(&mut s, KEY_ENTER);
    assert!(s.restore.at == At::Password && s.restore.said.is_some());
}

pub fn restore_rules() {
    let (me, open) = ([1; 20], [[2; 20], [3; 20]]);
    for (read, waited, present) in (0..8).map(|b| (b & 1 != 0, b & 2 != 0, b & 4 != 0)) {
        let facts = (read, waited, present);
        assert_eq!(standing(&[3; 20], &open, facts), Standing::Same);
        assert_eq!(standing(&me, &open, facts), Standing::Another);
        let to = standing(&me, &[], facts);
        assert_eq!(to == Standing::Free, read && !present, "kept only where nothing is stored");
        assert_eq!(to == Standing::Unread, !read && !waited);
    }
    for (day, said) in [
        (1, "2 January 1970"),
        (11_016, "29 February 2000"),
        (11_017, "1 March 2000"),
        (20_811, "24 December 2026"),
        (20_818, "31 December 2026"),
        (20_819, "1 January 2027"),
        (47_541, "1 March 2100"),
    ] {
        assert_eq!(date(day), said);
    }
    assert!(date(0).contains("not known") && !date(u32::MAX).is_empty());
    let listing = |names: &[&str]| -> Vec<u8> {
        names.iter().flat_map(|n| [&[n.len() as u8][..], n.as_bytes()].concat()).collect()
    };
    let mut b =
        listing(&["/data/z.nbak", "/data/a.txt", "/data/wallet-backup.nbak", "/data/b.nbak"]);
    assert_eq!(named(&b), ["/data/wallet-backup.nbak", "/data/b.nbak", "/data/z.nbak"]);
    b.extend_from_slice(&[200, b'x']);
    assert_eq!(named(&b).len(), 3, "a listing cut short");
}
