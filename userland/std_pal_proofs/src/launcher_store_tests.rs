// NONOS Operating System (AGPL-3.0-or-later)
//! spawn_proof waits for its own image before its checks. A wait that ends
//! without it names what is missing, the image or the file service, and a
//! store that answers still serves the suites, which are read by their own
//! names.

use crate::launcher_store::{enter, wait, Store, DONE, PROGRAMS, START};

const IMAGE: &str = "/capsules/spawn_proof.elf";

/// The wait over a store that holds `files` from its `up`th ask on, ended
/// after `asks` asks for the image: how it ended, what was asked, the pauses.
fn waited(files: &[&str], up: usize, asks: usize) -> (Store, Vec<String>, usize) {
    let (asked, pauses) = (std::cell::RefCell::new(Vec::new()), std::cell::Cell::new(0));
    let there = |path: &str| {
        asked.borrow_mut().push(path.to_string());
        asked.borrow().len() >= up && files.contains(&path)
    };
    let expired = || asked.borrow().len() >= asks;
    let end = wait(IMAGE, there, expired, || pauses.set(pauses.get() + 1));
    (end, asked.into_inner(), pauses.get())
}

#[test]
fn the_image_ends_the_wait_as_soon_as_it_answers() {
    let (end, asked, pauses) = waited(&[PROGRAMS, IMAGE], 3, 480);
    assert_eq!((end, pauses), (Store::Ready, 2));
    assert_eq!(asked, [IMAGE; 3], "only the image is asked for while the wait runs");
    assert_eq!(end.refusal(), None);
    // The last ask before the wait expires still counts.
    assert_eq!(waited(&[PROGRAMS, IMAGE], 5, 5).0, Store::Ready);
}

#[test]
fn a_store_sealed_without_the_image_is_named_and_still_serves_a_suite() {
    let (end, asked, pauses) = waited(&[PROGRAMS, "/capsules/std_tests.elf"], 1, 4);
    assert_eq!((end, pauses), (Store::NoImage, 3));
    assert_eq!(asked.last().map(String::as_str), Some(PROGRAMS), "asked once the wait ended");
    assert!(end.refusal().is_some_and(|why| why.contains("holds no image of this program")));
    assert!(end.serves());
}

#[test]
fn a_file_service_that_never_answers_is_named_and_serves_nothing() {
    let (end, asked, _) = waited(&[], 1, 4);
    assert_eq!(end, Store::NoService);
    assert_eq!(asked.len(), 5, "four asks for the image, one for the store");
    assert_eq!(end.refusal(), Some("the file service never answered"));
    assert!(!end.serves());
    // A store that comes up only after the wait ended is not waited for again.
    assert_eq!(waited(&[PROGRAMS], 6, 4).0, Store::NoService);
}

#[test]
fn each_ending_has_its_own_fixed_line() {
    let lines = [Store::NoImage.refusal(), Store::NoService.refusal()];
    assert!(lines[0] != lines[1] && Store::Ready.serves());
    for line in lines.into_iter().flatten() {
        assert!(line.is_ascii() && !line.contains(['{', '\n']) && !line.contains("  "), "{line}");
    }
}

/// What `enter` said and ran around a wait that ended with `end`, in order,
/// the wait itself named "wait" and the lines after the START line.
fn entered(end: Store) -> Vec<String> {
    let ran = std::cell::RefCell::new(Vec::new());
    let step = |name: &'static str| || ran.borrow_mut().push(name.to_string());
    let say = |line: &str| ran.borrow_mut().push(line.to_string());
    let wait = || {
        ran.borrow_mut().push("wait".to_string());
        end
    };
    enter(say, wait, step("prepare"), step("checks"), step("suites"));
    let ran = ran.into_inner();
    assert_eq!(
        ran[..2],
        [START, "wait"],
        "START is said before the store wait, whatever it ends with"
    );
    ran[2..].to_vec()
}

#[test]
fn a_ready_store_runs_the_checks_then_the_suites() {
    assert_eq!(entered(Store::Ready), ["prepare", "checks", DONE, "suites"]);
}

#[test]
fn a_store_without_the_image_runs_no_check_and_starts_the_suites_from_the_same_state() {
    let ran = entered(Store::NoImage);
    assert_eq!(
        (ran[0].as_str(), &ran[2..]),
        ("prepare", &[DONE.to_string(), "suites".to_string()][..])
    );
    assert_eq!(ran[1].strip_prefix("NONOS spawn proof FAIL store: "), Store::NoImage.refusal());
}

#[test]
fn no_file_service_runs_nothing_and_says_why() {
    let why = "NONOS spawn proof FAIL store: the file service never answered";
    assert_eq!(entered(Store::NoService), [why, DONE]);
    assert_eq!(DONE, "NONOS SPAWN PROOF DONE");
}

#[test]
fn the_start_line_is_one_fixed_line_of_its_own() {
    assert_eq!(START, "NONOS spawn proof START");
    assert!(!START.contains(" PASS ") && !START.contains(" FAIL ") && START != DONE);
}
