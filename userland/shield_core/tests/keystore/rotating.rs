//! A stand in for a keystore whose wrapping key was replaced: an old key it
//! still opens with, and a new one it wraps with, as the NONOS machine guard
//! has after its root was bound to the capsule (ledger H-21).

use nox_shield_core::custody::HardwareGuard;
use nox_shield_core::error::CustodyError;

const OLD: u8 = 0xA1;
const NEW: u8 = 0xB2;

/// Wraps under the old key only: the state of a vault stored before.
pub struct OldGuard;
/// Wraps under the new key, opens both, and rewraps what it opened under the old.
pub struct RotatingGuard;
/// Opens only the new key: proves the old wrapping is gone from the file.
pub struct NewOnlyGuard;

fn wrap_with(tag: u8, key: Vec<u8>) -> Vec<u8> {
    let mut out = vec![tag];
    out.extend(key.iter().map(|b| b ^ tag));
    out
}

fn unwrap_with(tag: u8, blob: &[u8]) -> Result<Vec<u8>, CustodyError> {
    match blob.split_first() {
        Some((&t, rest)) if t == tag => Ok(rest.iter().map(|b| b ^ tag).collect()),
        _ => Err(CustodyError::Guard),
    }
}

impl HardwareGuard for OldGuard {
    fn wrap(&self, key: Vec<u8>) -> Result<Vec<u8>, CustodyError> {
        Ok(wrap_with(OLD, key))
    }
    fn unwrap_key(&self, blob: Vec<u8>) -> Result<Vec<u8>, CustodyError> {
        unwrap_with(OLD, &blob)
    }
}

impl HardwareGuard for RotatingGuard {
    fn wrap(&self, key: Vec<u8>) -> Result<Vec<u8>, CustodyError> {
        Ok(wrap_with(NEW, key))
    }
    fn unwrap_key(&self, blob: Vec<u8>) -> Result<Vec<u8>, CustodyError> {
        self.unwrap_rewrap(blob).map(|(key, _)| key)
    }
    fn unwrap_rewrap(&self, blob: Vec<u8>) -> Result<(Vec<u8>, Option<Vec<u8>>), CustodyError> {
        if let Ok(key) = unwrap_with(NEW, &blob) {
            return Ok((key, None));
        }
        let key = unwrap_with(OLD, &blob)?;
        let new = self.wrap(key.clone())?;
        Ok((key, Some(new)))
    }
}

impl HardwareGuard for NewOnlyGuard {
    fn wrap(&self, key: Vec<u8>) -> Result<Vec<u8>, CustodyError> {
        Ok(wrap_with(NEW, key))
    }
    fn unwrap_key(&self, blob: Vec<u8>) -> Result<Vec<u8>, CustodyError> {
        unwrap_with(NEW, &blob)
    }
}
