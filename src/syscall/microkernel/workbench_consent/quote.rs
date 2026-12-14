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

//! QUOTE_PUBLISH, operation 16 (ADR 0003), on a development kernel alone:
//! the keyring hands in a receipt of a build, its trailer, the developer
//! key and the caps; the kernel quotes the head of that receipt with a
//! publish key of the TPM if the program is the one this boot admitted.
//! The record, the receipt and the trailer are copied in once each, and
//! every check from 4 on reads the copies alone.

use alloc::vec;

use super::super::errnos::{
    ERRNO_ACCES, ERRNO_AGAIN, ERRNO_FAULT, ERRNO_INVAL, ERRNO_IO, ERRNO_NODEV, ERRNO_NOMEM,
    ERRNO_PERM,
};
use super::publish::read;
use crate::crypto::hash::sha256;
use crate::security::attest_doc::produce_publish;
use crate::security::dev_roots::{fold, release_rule::APP_SLOT};
use crate::security::local_build::admitted::was_admitted;
use crate::security::local_build::publish_rule::{after_copy, before_copy, PublishRefusal};
use crate::security::local_build::rules::{LOCAL_CEILING, NETWORK};

/// app_key, caps, receipt pointer and length, trailer pointer and length.
pub const QUOTE_LEN: usize = 64;

fn refusal(r: PublishRefusal) -> i64 {
    match r {
        PublishRefusal::Size | PublishRefusal::Frame | PublishRefusal::Shape => ERRNO_INVAL,
        PublishRefusal::Ceiling => ERRNO_PERM,
        PublishRefusal::Fold | PublishRefusal::NotAdmitted => ERRNO_ACCES,
    }
}

fn word<const N: usize>(raw: &[u8]) -> [u8; N] {
    let mut out = [0u8; N];
    out.copy_from_slice(&raw[..N]);
    out
}

/// `len` bytes at `ptr`, copied once into kernel memory.
fn copied(ptr: u64, len: usize) -> Result<alloc::vec::Vec<u8>, i64> {
    let mut out = vec![0u8; len];
    if ptr == 0
        || crate::usercopy::validate_user_read(ptr, len).is_err()
        || crate::usercopy::copy_from_user(ptr, &mut out).is_err()
    {
        return Err(ERRNO_FAULT);
    }
    Ok(out)
}

/// Checks 2 to 13; the caller check (1) is made by the call before this.
pub(super) fn quote_publish(asker: u32, rec: u64, out: u64, out_len: u64) -> i64 {
    match crate::process::caps::bits(asker) {
        Some(held) if held & NETWORK == 0 => {}
        _ => return ERRNO_PERM,
    }
    let raw = match read::<QUOTE_LEN>(rec) {
        Ok(r) => r,
        Err(e) => return e,
    };
    let app_key: [u8; 32] = word(&raw[..32]);
    let caps = u64::from_le_bytes(word(&raw[32..40]));
    let (receipt_at, receipt_len) =
        (u64::from_le_bytes(word(&raw[40..48])), u32::from_le_bytes(word(&raw[48..52])));
    let (trailer_at, trailer_len) =
        (u64::from_le_bytes(word(&raw[52..60])), u32::from_le_bytes(word(&raw[60..64])));
    if let Err(r) = before_copy(receipt_len as usize, trailer_len as usize, caps, LOCAL_CEILING) {
        return refusal(r);
    }
    let (receipt, trailer) = match (
        copied(receipt_at, receipt_len as usize),
        copied(trailer_at, trailer_len as usize),
    ) {
        (Ok(r), Ok(t)) => (r, t),
        (Err(e), _) | (_, Err(e)) => return e,
    };
    let folds =
        |digest: &[u8; 32], caps| matches!(fold(digest, caps, &trailer), (Some(APP_SLOT), Some(_)));
    let head = match after_copy(&receipt, sha256(&trailer), caps, folds, was_admitted) {
        Ok(h) => h,
        Err(r) => return refusal(r),
    };
    if !super::super::attest_doc::PACE.lock().take(crate::sys::timer::uptime::uptime_ms()) {
        return ERRNO_AGAIN;
    }
    if !crate::security::tpm::found() {
        return ERRNO_NODEV;
    }
    let Ok(doc) = produce_publish(&head, &app_key) else {
        return ERRNO_IO;
    };
    let encoded = doc.encode();
    if encoded.len() as u64 > out_len {
        return ERRNO_NOMEM;
    }
    if crate::usercopy::write_user_bytes(out, &encoded).is_err() {
        return ERRNO_FAULT;
    }
    encoded.len() as i64
}
