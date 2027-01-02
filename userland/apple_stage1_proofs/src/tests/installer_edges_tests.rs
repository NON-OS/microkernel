// NONOS Operating System (AGPL-3.0-or-later)
//! The installer at the last size it takes and the first it does not, and a
//! list that is wrong in one place beside a right one.

use crate::firmware_made::*;
use crate::installer_firmware::build_manifest::trackpad_image;
use crate::installer_firmware::plist::{Plist, MAX_VALUES};
use crate::installer_firmware::trackpad::{file, MAX_FILE};

const INTERFACE: &str = "<dict><key>bInterfaceNumber</key><integer>1</integer></dict>";

fn list(interfaces: &str, data: &str) -> String {
    format!(
        "<dict><key>C1FD1,4</key><array><dict><key>Type</key><string>Config</string><key>Config\
         </key><dict><key>Interface Config</key><array>{interfaces}</array></dict></dict><dict>\
         <key>Type</key><string>x</string><key>v</key><array>{data}</array></dict></array></dict>"
    )
}

#[test]
fn a_path_of_512_bytes_is_the_longest() {
    let taken = |n: usize| {
        let path = format!("{}.im4p", "a".repeat(n - 5));
        let all = [identity("j813ap", "0x8142", "25G72", Some((&path, FIRMWARE)))];
        trackpad_image(&Plist::parse(&build_manifest(&all)).unwrap()).is_ok()
    };
    assert!(taken(512) && !taken(513));
}

#[test]
fn a_name_has_32_letters_and_a_tag_one_of_them() {
    let id = |n: usize| format!("<true ID=\"{}\"/>", "a".repeat(n));
    assert!(Plist::parse(&id(32)).is_ok() && Plist::parse(&id(33)).is_err());
    assert!(Plist::parse("<true ID=\"1\" ID=\"2\"/>").is_err());
}

#[test]
fn a_list_has_no_more_values_than_its_limit() {
    let values = |n: usize| format!("<array>{}</array>", "<true/>".repeat(n - 1));
    assert!(Plist::parse(&values(MAX_VALUES)).is_ok());
    assert!(Plist::parse(&values(MAX_VALUES + 1)).is_err());
}

#[test]
fn an_interface_that_is_no_dict_is_refused_beside_one_that_is() {
    assert!(file(list(INTERFACE, "").as_bytes()).is_ok());
    assert!(file(list(&format!("{INTERFACE}<true/>"), "").as_bytes()).is_err());
}

#[test]
fn the_file_is_as_long_as_the_kernel_takes_and_not_a_byte_longer() {
    let kept = format!("<data ID=\"1\">{}</data>", "AAAA".repeat(21_845));
    let most = kept + &"<data IDREF=\"1\"/>".repeat(14);
    let with = |more: &str| file(list(INTERFACE, &(most.clone() + more)).as_bytes());
    // Data of `n` bytes: three before them, from a multiple of four.
    let data = |n: usize| format!("<data>{}</data>", "AAAA".repeat(n / 3));
    let start = with(&data(3)).unwrap().len() - 3;
    let left = MAX_FILE - start;
    let (third, rest) = (left / 3 * 3, left % 3);
    let ones = |n: usize| "<true/>".repeat(n);
    assert_eq!(with(&(data(third) + &ones(rest))).unwrap().len(), MAX_FILE);
    assert!(with(&(data(third) + &ones(rest + 1))).is_err());
}
