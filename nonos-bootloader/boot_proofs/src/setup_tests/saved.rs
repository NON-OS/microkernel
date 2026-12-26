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

//! The saved record: damaged, cut short, changed, put back or moved, it is
//! refused, and refusing is all that ever goes wrong.

use sha2::{Digest, Sha256};

use super::Bytes;
use crate::handoff::types::setup::{Choices, CHOICES, DEFAULTS, LIMITS, NETWORK, POLICY};
use crate::setup::saved::*;

/// A machine whose TPM seals under `key` and counts.
#[derive(Clone)]
struct Tpm {
    present: bool,
    answers: bool,
    key: u8,
    count: u64,
    stuck: bool,
    /// Whether the mark of a save is set, and whether it can be.
    marked: bool,
    marks: bool,
}

const GOOD: Tpm = Tpm {
    present: true,
    answers: true,
    key: 1,
    count: 41,
    stuck: false,
    marked: false,
    marks: true,
};
const NONE: Tpm = Tpm {
    present: false,
    answers: false,
    key: 0,
    count: 0,
    stuck: false,
    marked: false,
    marks: true,
};

impl Keeper for Tpm {
    fn has_tpm(&self) -> bool {
        self.present
    }
    fn seal(&mut self, data: &[u8; SEALED_LEN]) -> Option<[u8; 32]> {
        assert_eq!(&data[..DOMAIN.len()], DOMAIN);
        let mut h = Sha256::new();
        h.update([self.key]);
        h.update(data);
        self.answers.then(|| h.finalize().into())
    }
    fn counter(&mut self) -> Option<u64> {
        self.answers.then_some(self.count)
    }
    fn begin(&mut self) -> Option<u64> {
        self.counter()
    }
    fn next(&mut self) -> Option<u64> {
        self.count += (self.answers && !self.stuck) as u64;
        self.counter()
    }
    fn marked(&mut self) -> bool {
        self.marked
    }
    fn mark(&mut self) {
        self.marked |= self.marks;
    }
}

/// The choices of a person who saved in setup, with DMA protection on.
fn by_hand(choices: &Choices) -> Settings {
    Settings { choices: *choices, dma: false, by_menu: false }
}

/// The record a whole save leaves.
fn record(k: &mut Tpm, c: &Choices) -> [u8; LEN] {
    record_of(k, &by_hand(c))
}

fn record_of(k: &mut Tpm, settings: &Settings) -> [u8; LEN] {
    let mut kept = None;
    let saved = save(k, settings, |r| {
        kept = Some(*r);
        true
    });
    assert_eq!(saved, Ok(k.present));
    kept.expect("written")
}

fn hardened() -> Choices {
    let mut c = DEFAULTS;
    c.set(POLICY, 1);
    c
}

fn wired() -> Choices {
    let mut c = DEFAULTS;
    c.set(NETWORK, 1);
    c
}

fn refused(k: &Tpm, raw: &[u8]) -> Refused {
    match load(&mut k.clone(), Some(raw)) {
        Loaded::Refused { why, .. } => why,
        other => panic!("taken: {other:?}"),
    }
}

#[test]
fn any_choices_come_back_as_saved() {
    let mut b = Bytes(5);
    for start in [GOOD, NONE] {
        let mut k = start;
        for _ in 0..500 {
            let c = Choices::new(core::array::from_fn(|i: usize| b.next() % LIMITS[i])).unwrap();
            let settings = Settings {
                choices: c,
                dma: b.next().is_multiple_of(2),
                by_menu: b.next().is_multiple_of(2),
            };
            let raw = record_of(&mut k, &settings);
            let sealed = k.present;
            assert_eq!(load(&mut k, Some(&raw)), Loaded::Kept { settings, sealed });
        }
    }
    assert_eq!(load(&mut GOOD.clone(), None), Loaded::None);
    assert_eq!(CHOICES, 16);
}

#[test]
fn one_changed_bit_anywhere_is_refused() {
    for k in [GOOD, NONE] {
        let mut k = k;
        let raw = record(&mut k, &wired());
        for at in 0..LEN {
            for bit in 0..8 {
                let mut bad = raw;
                bad[at] ^= 1 << bit;
                refused(&k, &bad);
            }
        }
    }
}

#[test]
fn cut_short_or_grown_is_refused() {
    let mut k = GOOD;
    let raw = record(&mut k, &wired());
    for n in 0..LEN {
        assert_eq!(refused(&k, &raw[..n]), Refused::Shape, "{n} bytes");
    }
    let mut long = raw.to_vec();
    long.push(0);
    assert_eq!(refused(&k, &long), Refused::Shape);
}

#[test]
fn an_older_save_put_back_is_refused() {
    let mut k = GOOD;
    let old = record(&mut k, &wired());
    let new = record(&mut k, &DEFAULTS);
    assert_eq!(refused(&k, &old), Refused::Older);
    assert!(load(&mut k, Some(&new)).choices().is_some());
    k.count -= 2;
    assert_eq!(refused(&k, &new), Refused::Older, "a counter behind the record");
}

#[test]
fn a_record_of_another_machine_or_boot_policy_is_refused() {
    let raw = record(&mut GOOD.clone(), &wired());
    assert_eq!(refused(&Tpm { key: 2, count: 42, ..GOOD }, &raw), Refused::Changed);
}

#[test]
fn a_record_without_a_seal_does_not_stand_in_for_one() {
    let plain = record(&mut NONE.clone(), &wired());
    assert_eq!(refused(&GOOD, &plain), Refused::NotSealed);
    let mut k = GOOD;
    let sealed = record(&mut k, &wired());
    assert_eq!(refused(&NONE, &sealed), Refused::NoTpm);
    assert_eq!(refused(&Tpm { answers: false, ..k }, &sealed), Refused::NoTpm);
}

#[test]
fn a_tpm_that_does_not_answer_writes_nothing() {
    let mut k = Tpm { answers: false, ..GOOD };
    assert_eq!(save(&mut k, &by_hand(&wired()), |_| panic!("written")), Err(Unsaved::Seal));
}

/// A save cut at every point, then the next boot: the settings before it or
/// the settings of it, never the defaults, and never the older ones after.
#[test]
fn the_screen_says_beforehand_what_a_save_comes_to() {
    let silent = Tpm { answers: false, ..GOOD };
    let saves = |k: &Tpm| save(&mut k.clone(), &by_hand(&wired()), |_| true);
    for (k, keeping, saved) in [
        (GOOD, Keeping::Sealed, Ok(true)),
        (NONE, Keeping::Unsealed, Ok(false)),
        (silent, Keeping::ThisStart, Err(Unsaved::Seal)),
    ] {
        let mut asked = k.clone();
        assert_eq!(Keeping::of(&mut asked), keeping);
        assert_eq!(asked.count, k.count, "asking counts no save");
        assert_eq!(saves(&k), saved);
    }
    let all = [Keeping::Sealed, Keeping::Unsealed, Keeping::ThisStart];
    let said = |f: fn(Keeping) -> &'static [u8]| all.map(|k| String::from_utf8_lossy(f(k)));
    let (note, review) = (said(Keeping::note), said(Keeping::review));
    assert_eq!(note[0], "Saves stay on this machine");
    assert!(note[1].starts_with("No TPM") && review[1].contains("not sealed"));
    assert!(note[2].contains("this start only") && review[2].contains("this start only"));
    /* Nothing is saved yet: the foot says what a save would do. */
    assert!(note.iter().all(|n| !n.contains("Saved")), "{note:?}");
}

#[test]
fn power_lost_during_a_save_leaves_one_whole_choice() {
    let mut k = GOOD;
    let old = record(&mut k, &DEFAULTS);

    /* Cut before the write, or a write the firmware dropped. */
    let mut cut = k.clone();
    assert_eq!(save(&mut cut, &by_hand(&wired()), |_| false), Err(Unsaved::Write));
    assert_eq!(cut.count, k.count, "the counter waits for the write");
    assert_eq!(load(&mut cut, Some(&old)).choices(), Some(DEFAULTS));

    /* Cut between the write and the counter. */
    let mut new = None;
    let mut cut = Tpm { stuck: true, ..k.clone() };
    let write = |r: &[u8; LEN]| {
        new = Some(*r);
        true
    };
    assert_eq!(save(&mut cut, &by_hand(&wired()), write), Err(Unsaved::Count));
    let new = new.expect("written");
    let mut boot = k.clone();
    for _ in 0..3 {
        assert_eq!(load(&mut boot, Some(&new)).choices(), Some(wired()));
        assert_eq!(boot.count, k.count + 1, "one step, taken once");
    }
    assert_eq!(refused(&boot, &old), Refused::Older);
}

#[test]
fn a_record_two_steps_ahead_is_refused() {
    let mut k = GOOD;
    record(&mut k, &DEFAULTS);
    let ahead = record(&mut k, &wired());
    for behind in 2..5 {
        assert_eq!(refused(&Tpm { count: k.count - behind, ..GOOD }, &ahead), Refused::Older);
    }
    let mut last = Tpm { count: u64::MAX, ..GOOD };
    assert_eq!(
        save(&mut last, &by_hand(&wired()), |_| true),
        Err(Unsaved::Seal),
        "no number is left"
    );
}

/// Whatever is wrong with a record that asks for Hardened, the boot stays
/// Hardened; one that does not ask, or cannot be read, asks for nothing.
#[test]
fn refused_settings_only_ever_raise_the_policy() {
    let mut k = GOOD;
    let strict = record(&mut k, &hardened());
    let open = record(&mut k, &wired());
    record(&mut k, &DEFAULTS);
    for at in (0..20).chain(BODY..LEN) {
        for (raw, asks) in [(strict, true), (open, false)] {
            let mut bad = raw;
            bad[at] ^= 0x40;
            let l = load(&mut k.clone(), Some(&bad));
            assert_eq!((l.choices(), l.hardened()), (None, asks), "byte {at}");
        }
    }
    let l = load(&mut k.clone(), Some(&strict));
    assert_eq!(l, Loaded::Refused { why: Refused::Older, hardened: true });
    assert!(!Loaded::None.hardened());
    for n in 0..BODY {
        assert!(!load(&mut k.clone(), Some(&strict[..n])).hardened(), "{n} bytes");
    }
    let l = Loaded::refused(Refused::Shape, &strict);
    assert!(l.hardened() && l.choices().is_none(), "read before it was judged");
}

#[test]
fn the_loader_holds_an_unattended_boot_to_what_was_asked() {
    let early = include_str!("../../../src/setup/early.rs");
    assert!(early.contains("mode == SecurityMode::Standard && loaded().hardened() && !asked()"));
    assert!(early.contains("RAISED.store(raised, Ordering::Relaxed);"));
    let choose = include_str!("../../../src/setup/choose.rs");
    assert!(choose.contains("super::start::opening(loaded, EMULATION_CONSENT)"));
    assert!(choose.contains("SecurityMode::Hardened if !loaded().hardened() => Entry::Hardened"));
    for why in [Refused::Shape, Refused::Changed, Refused::Older, Refused::NoTpm] {
        let words = why.words_hardened();
        assert!(words.starts_with(b"Refused: ") && words.ends_with(b"Hardened until you decide"));
    }
}

#[test]
fn a_version_from_the_future_is_named_as_one() {
    let mut k = NONE;
    let mut raw = record(&mut k, &wired());
    raw[4] = 2;
    assert_eq!(refused(&k, &raw), Refused::Version);
}

#[test]
fn a_whole_record_around_a_bad_value_is_refused() {
    let mut raw = record(&mut NONE.clone(), &wired());
    raw[20 + 8 + NETWORK] = 3;
    let mut m = DOMAIN.to_vec();
    m.extend_from_slice(&raw[..BODY]);
    raw[BODY..].copy_from_slice(blake3::hash(&m).as_bytes());
    assert_eq!(refused(&NONE, &raw), Refused::Value);
}

/// The DMA consent, who saved it and the byte left at zero, each with one
/// value too many under a tag that holds.
#[test]
fn a_whole_record_around_a_bad_flag_is_refused() {
    for (at, bad) in [(9, 2), (9, 0xFF), (10, 2), (11, 1)] {
        let mut raw = record(&mut NONE.clone(), &wired());
        raw[at] = bad;
        let mut m = DOMAIN.to_vec();
        m.extend_from_slice(&raw[..BODY]);
        raw[BODY..].copy_from_slice(blake3::hash(&m).as_bytes());
        assert_eq!(refused(&NONE, &raw), Refused::Shape, "byte {at}");
    }
}

/// The body of the fuzz target, over bytes made here.
#[test]
fn any_bytes_are_refused_or_say_what_they_said() {
    let mut b = Bytes(99);
    let whole = record(&mut NONE.clone(), &wired());
    for _ in 0..100_000 {
        let mut raw = whole.to_vec();
        for _ in 0..b.next() % 6 {
            raw[b.next() as usize % LEN] = b.next();
        }
        raw.truncate(LEN - (b.next() as usize % 8) / 7 * (b.next() as usize % LEN));
        if let Loaded::Kept { sealed, .. } = load(&mut NONE.clone(), Some(&raw)) {
            assert!(!sealed && raw == whole);
        }
    }
}

/// The consent is under the tag like the rest, and a record the boot menu
/// wrote to keep it does not count as a visit to setup.
#[test]
fn the_dma_consent_is_kept_under_the_seal() {
    for start in [GOOD, NONE] {
        let mut k = start;
        let menu = Settings { choices: DEFAULTS, dma: true, by_menu: true };
        let raw = record_of(&mut k, &menu);
        let l = load(&mut k, Some(&raw));
        assert!(l.dma() && !l.decided());
        let raw = record(&mut k, &wired());
        let l = load(&mut k, Some(&raw));
        assert!(!l.dma() && l.decided());
        for (at, v) in [(9, 1), (10, 1), (11, 1), (9, 2)] {
            let mut bad = raw;
            bad[at] = v;
            let l = load(&mut k.clone(), Some(&bad));
            assert!(!l.dma() && !l.decided() && l.choices().is_none(), "byte {at}");
        }
    }
    assert!(!Loaded::None.dma() && !Loaded::refused(Refused::Shape, &[]).dma());
}

#[test]
fn a_deleted_record_is_not_a_first_boot() {
    let mut k = GOOD;
    assert_eq!(load(&mut k, None), Loaded::None, "nothing was ever saved");
    let raw = record(&mut k, &wired());
    let l = load(&mut k, None);
    assert_eq!(l, Loaded::Refused { why: Refused::Missing, hardened: false });
    assert_eq!(Refused::Missing.words(), b"The saved settings are missing");
    assert!(load(&mut k, Some(&raw)).choices().is_some(), "and back, they are taken");

    /* Saved by a loader that set no mark: the next boot sets it. */
    let mut older = Tpm { marked: false, ..k.clone() };
    load(&mut older, Some(&raw));
    assert!(older.marked);

    /* A TPM that keeps no mark still saves, and cannot tell. */
    let mut full = Tpm { marks: false, ..GOOD };
    record(&mut full, &wired());
    assert_eq!(load(&mut full, None), Loaded::None);
    let mut bare = NONE;
    record(&mut bare, &wired());
    assert_eq!((bare.marked, load(&mut bare, None)), (false, Loaded::None));
}

#[test]
fn none_yet_is_said_only_where_a_deleted_record_would_be_noticed() {
    let choose = include_str!("../../../src/setup/choose.rs");
    let yet = "Loaded::None if super::store::notices(st.boot_services()) => word(b\"None yet\"),";
    let at = choose.find(yet).expect("None yet");
    assert!(choose[at..].contains("Loaded::None => word(b\"None found\"),"));
    let store = include_str!("../../../src/setup/store.rs");
    let store = store.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(store.contains("Status::NOT_FOUND => { return saved::load(&mut Machine(bs), None) }"));
}
