// NONOS Operating System (AGPL-3.0-or-later)
//! The IM4P of the trackpad from any bytes, and from any bytes and tail put
//! in the form: nothing panics; and bytes taken lie inside the image and are
//! never followed by a part not read.

#![no_main]

use apple_stage1_proofs::firmware_made::im4p;
use apple_stage1_proofs::installer_firmware::im4p::parse;
use libfuzzer_sys::fuzz_target;

fn check(der: &[u8]) {
    let Ok(bytes) = parse(der) else { return };
    let (all, bytes) = (der.as_ptr_range(), bytes.as_ptr_range());
    assert!(all.start < bytes.start && bytes.end <= all.end);
    let mut more = der.to_vec();
    more.push(0);
    assert!(parse(&more).is_err());
}

fuzz_target!(|data: &[u8]| {
    check(data);
    let Some((&n, rest)) = data.split_first() else { return };
    let (tail, bytes) = rest.split_at(usize::from(n).min(rest.len()));
    let made = im4p("mtfw", bytes, tail);
    check(&made);
    if tail.is_empty() {
        assert_eq!(parse(&made).unwrap(), bytes);
    }
});
