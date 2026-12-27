// NONOS Operating System (AGPL-3.0-or-later)
//! The IM4P of the trackpad firmware, as macOS 26.6 keeps it on the M5: a DER
//! sequence of the strings `IM4P`, its type and a description, then the bytes
//! as they are, and nothing behind them. AsahiLinux/asahi-installer at
//! 0259acb983e7 (asahi_firmware/img4.py, img4p_extract) knows a packed form
//! too, with a part behind the bytes: that, or any other, is refused.

use super::Why;

/// The type of a multi-touch image (multitouch.py, do_machine).
const MULTITOUCH: &[u8] = b"mtfw";
const SEQUENCE: u8 = 0x30;
const IA5_STRING: u8 = 0x16;
const OCTET_STRING: u8 = 0x04;

const DER: Why = "the trackpad image is not in the form this installer reads";

/// The value of the element of `tag` that starts `der`, and what follows it.
fn element(der: &[u8], tag: u8) -> Result<(&[u8], &[u8]), Why> {
    let (&[t, first], rest) = der.split_first_chunk::<2>().ok_or(DER)?;
    if t != tag {
        return Err(DER);
    }
    let (len, rest) = match usize::from(first) {
        n @ 0..=0x7f => (n, rest),
        n @ 0x81..=0x84 => {
            let (digits, rest) = rest.split_at_checked(n - 0x80).ok_or(DER)?;
            let len = digits.iter().fold(0usize, |l, &d| l << 8 | usize::from(d));
            // DER writes a length in the fewest bytes there are.
            if digits[0] == 0 || len < 0x80 {
                return Err(DER);
            }
            (len, rest)
        }
        _ => return Err(DER),
    };
    rest.split_at_checked(len).ok_or(DER)
}

/// The bytes the image holds.
pub fn parse(der: &[u8]) -> Result<&[u8], Why> {
    let (all, after) = element(der, SEQUENCE)?;
    let (magic, rest) = element(all, IA5_STRING)?;
    let (kind, rest) = element(rest, IA5_STRING)?;
    let (_description, rest) = element(rest, IA5_STRING)?;
    let (bytes, rest) = element(rest, OCTET_STRING)?;
    if !after.is_empty() || magic != b"IM4P" {
        return Err(DER);
    }
    if kind != MULTITOUCH {
        return Err("the image the build manifest names is not of a trackpad");
    }
    if !rest.is_empty() {
        return Err("the trackpad image is packed, or has a part this installer does not know");
    }
    Ok(bytes)
}
